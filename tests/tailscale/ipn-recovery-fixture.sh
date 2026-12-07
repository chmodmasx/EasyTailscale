#!/usr/bin/env bash
# Root side of the disposable recovery scenario. Only the supervisor stops
# or starts its own daemon. The GUI runs as nobody throughout.
ipn_recovery_fixture() {
  local -a unpriv=(setpriv --reuid=nobody --regid=nogroup --clear-groups --)
  local log=/tmp/ipn-recovery-gate.log
  local before after gui_pid ready
  install -d -m 0755 /tmp/ipn-recovery-supervisor
  # Track the current daemon PID, including after restart.
  trap 'kill "$a" "$b" "$control" 2>/dev/null || true; wait "$a" "$b" "$control" 2>/dev/null || true' EXIT
  /usr/bin/tailscale set --operator=nobody >/tmp/ipn-gui-operator.log 2>&1 || failure recovery-operator
  before="$(/usr/bin/tailscale status --json --peers=false | jq -er '.Self.ID | select(type == "string" and startswith("TESTCTRL"))')" || failure recovery-identity-before
  test -s "$state_a" || failure recovery-state-file
  "${unpriv[@]}" mkdir -p /tmp/desktop-home
  "${unpriv[@]}" env HOME=/tmp/desktop-home bash /usr/local/bin/capture-normal.sh /evidence/07-ipn-recovery.png ipn-recovery >"$log" 2>&1 &
  gui_pid=$!

  await_recovery_marker() {
    local marker="$1"
    for _ in $(seq 1 180); do
      if grep -Fxq "IPN_RECOVERY: $marker" "$log"; then
        echo "IPN_RECOVERY: $marker"
        return 0
      fi
      if grep -q '^GUI_ACTION_FAIL:' "$log" || ! kill -0 "$gui_pid" 2>/dev/null; then
        grep -E '^GUI_ACTION_FAIL: [a-z0-9-]+$' "$log" || true
        return 1
      fi
      sleep 0.25
    done
    # Fixed categories only, never raw daemon or desktop logs.
    grep -E '^IPN_RECOVERY: [a-z0-9-]+$|^GUI_ACTION_FAIL: [a-z0-9-]+$' "$log" || true
    for marker in watch-ready watch-ended status-unavailable event-read safety-read; do
      printf 'IPN_RECOVERY diagnostic %s: %s\n' "$marker" "$(grep -Fxc "IPN_DESKTOP: $marker" /tmp/desktop.log 2>/dev/null || true)"
    done
    return 1
  }

  await_recovery_marker ready-to-stop || failure recovery-ready
  kill "$a" || failure recovery-stop-daemon
  wait "$a" || true
  [[ ! -e "/proc/$a" ]] || failure recovery-daemon-still-present
  install -m 0644 /dev/null /tmp/ipn-recovery-supervisor/stopped
  # Do not bring the daemon back until the running GUI has observed loss
  # and at least one fallback safety read. No fixed sleep masquerades as proof.
  await_recovery_marker unavailable-and-fallback || failure recovery-offline
  start_a
  ready=false
  for _ in $(seq 1 100); do
    if "${unpriv[@]}" /usr/local/bin/adapter-tests --ignored --exact enrolled_inventory >/tmp/ipn-recovery-inventory.log 2>&1; then
      ready=true
      break
    fi
    sleep 0.25
  done
  test "$ready" = true || failure recovery-inventory
  after="$(/usr/bin/tailscale status --json --peers=false | jq -er '.Self.ID | select(type == "string" and startswith("TESTCTRL"))')" || failure recovery-identity-after
  test "$before" = "$after" || failure recovery-identity-changed
  echo "IPN_RECOVERY: same persisted synthetic identity and peer inventory, no new up"
  install -m 0644 /dev/null /tmp/ipn-recovery-supervisor/verified
  await_recovery_marker new-observer-running || failure recovery-new-watch
  # The unprivileged GUI verifies post-restart events and normal close.
  wait "$gui_pid" || { grep -E '^GUI_ACTION_FAIL: [a-z0-9-]+$' "$log" || true; failure recovery-gui; }
  grep -Fx "IPN GUI: external Stopped rendered after event read, no safety poll" "$log"
  grep -Fx "IPN GUI: external Running rendered after event read, no safety poll" "$log"
  grep -Fx "IPN GUI: graceful close reaped original observer" "$log"
  echo "IPN_RECOVERY: full native desktop recovery PASS"
}
