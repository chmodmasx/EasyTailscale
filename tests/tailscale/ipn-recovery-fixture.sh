#!/usr/bin/env bash
# Root side of the disposable recovery scenario. Only the supervisor stops
# or starts its own daemon. The GUI runs as nobody throughout.
recovery_gui_pid=""
recovery_gui_signal() {
  local signal="$1"
  # Root can signal the child before setpriv changes UID; afterwards use
  # the same UID instead of adding CAP_KILL to the container.
  kill -s "$signal" "$recovery_gui_pid" 2>/dev/null ||
    setpriv --reuid=nobody --regid=nogroup --clear-groups -- \
      /bin/bash -c 'kill -s "$1" "$2"' recovery-kill "$signal" "$recovery_gui_pid" 2>/dev/null
}
recovery_gui_alive() {
  [[ -n "$recovery_gui_pid" ]] &&
    jobs -p | grep -Fxq "$recovery_gui_pid" && recovery_gui_signal 0
}
stop_recovery_gui() {
  [[ -n "$recovery_gui_pid" ]] || return 0
  if recovery_gui_alive; then
    recovery_gui_signal TERM || true
    for _ in $(seq 1 50); do
      recovery_gui_alive || break
      sleep 0.1
    done
    if recovery_gui_alive; then
      recovery_gui_signal KILL || return 1
    fi
  fi
  wait "$recovery_gui_pid" 2>/dev/null || true
  recovery_gui_pid=""
}
cleanup_recovery_fixture() {
  local result=$?
  trap - EXIT
  stop_recovery_gui || result=1
  # Track the current daemon PID, including after restart.
  kill "$a" "$b" "$control" 2>/dev/null || true
  wait "$a" "$b" "$control" 2>/dev/null || true
  exit "$result"
}
ipn_recovery_fixture() {
  local -a unpriv=(setpriv --reuid=nobody --regid=nogroup --clear-groups --)
  local log=/tmp/ipn-recovery-gate.log
  local before after ready mode="${1:-ipn-recovery}" output
  local suffix="" marker_dir=/tmp/ipn-recovery-supervisor
  case "$mode" in
    ipn-recovery) output=/evidence/07-ipn-recovery.png ;;
    ipn-startup) output=/evidence/08-ipn-startup.png ;;
    ipn-repeat) output=/evidence/09-ipn-repeat.png ;;
    *) failure recovery-invalid-mode ;;
  esac
  if [[ "$mode" == ipn-repeat ]]; then
    for cycle in 1 2 3; do install -d -m 0755 "/tmp/ipn-recovery-supervisor-$cycle"; done
  else
    install -d -m 0755 "$marker_dir"
  fi
  trap cleanup_recovery_fixture EXIT
  /usr/bin/tailscale set --operator=nobody >/tmp/ipn-gui-operator.log 2>&1 || failure recovery-operator
  before="$(timeout 5s /usr/bin/tailscale status --json --peers=false | jq -er '.Self.ID | select(type == "string" and startswith("TESTCTRL"))')" || failure recovery-identity-before
  test -s "$state_a" || failure recovery-state-file
  "${unpriv[@]}" mkdir -p /tmp/desktop-home
  recovery_stop_daemon() {
    kill "$a" || failure recovery-stop-daemon
    wait "$a" || true
    [[ ! -e "/proc/$a" ]] || failure recovery-daemon-still-present
    install -m 0644 /dev/null "$marker_dir/stopped"
  }
  if [[ "$mode" == ipn-startup ]]; then
    recovery_stop_daemon
    echo "IPN_RECOVERY: daemon-reaped-before-gui-launch"
  fi
  "${unpriv[@]}" env HOME=/tmp/desktop-home bash /usr/local/bin/capture-normal.sh "$output" "$mode" >"$log" 2>&1 &
  recovery_gui_pid=$!

  recovery_diagnostics() {
    local marker count
    # Fixed categories only, never raw daemon or desktop logs.
    grep -E '^IPN_RECOVERY: [a-z0-9-]+$|^GUI_ACTION_FAIL: [a-z0-9-]+$' "$log" || true
    for marker in watch-ready watch-ended status-unavailable event-read safety-read safety-unavailable safety-completed; do
      count="$(grep -Fxc "IPN_DESKTOP: $marker" /tmp/desktop.log 2>/dev/null || true)"
      printf 'IPN_RECOVERY diagnostic %s: %s\n' "$marker" "${count:-0}"
    done
  }
  await_recovery_marker() {
    local marker="$1" attempts="${2:-180}"
    for _ in $(seq 1 "$attempts"); do
      if grep -Fxq "IPN_RECOVERY: $marker" "$log"; then
        echo "IPN_RECOVERY: $marker"
        return 0
      fi
      if grep -q '^GUI_ACTION_FAIL:' "$log"; then
        echo 'IPN_RECOVERY supervisor: gui-action-failed'
        recovery_diagnostics
        return 1
      fi
      if ! recovery_gui_alive; then
        echo 'IPN_RECOVERY supervisor: gui-not-alive'
        recovery_diagnostics
        return 1
      fi
      sleep 0.25
    done
    echo 'IPN_RECOVERY supervisor: marker-timeout'
    recovery_diagnostics
    return 1
  }

  recovery_cycle() {
    if [[ "$mode" != ipn-startup ]]; then
      await_recovery_marker "ready-to-stop$suffix" || failure recovery-ready
      recovery_stop_daemon
    fi
    # Startup includes mapping and warm-up in addition to the offline read.
    # Require the same completed fallback and actual frame before restart.
    local offline_attempts=180
    if [[ "$mode" == ipn-startup ]]; then offline_attempts=260; fi
    await_recovery_marker "unavailable-and-fallback$suffix" "$offline_attempts" || failure recovery-offline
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
    after="$(timeout 5s /usr/bin/tailscale status --json --peers=false | jq -er '.Self.ID | select(type == "string" and startswith("TESTCTRL"))')" || failure recovery-identity-after
    test "$before" = "$after" || failure recovery-identity-changed
    echo "IPN_RECOVERY: same persisted synthetic identity and peer inventory, no new up"
    install -m 0644 /dev/null "$marker_dir/verified"
    await_recovery_marker "new-observer-running$suffix" || failure recovery-new-watch
  }
  if [[ "$mode" == ipn-repeat ]]; then
    for cycle in 1 2 3; do
      suffix="-$cycle"
      marker_dir="/tmp/ipn-recovery-supervisor$suffix"
      recovery_cycle
      echo "IPN_RECOVERY: cycle-$cycle-complete"
    done
  else
    recovery_cycle
  fi
  # The unprivileged GUI verifies post-restart events and normal close.
  wait "$recovery_gui_pid" || { recovery_diagnostics; failure recovery-gui; }
  recovery_gui_pid=""
  grep -Fx "IPN GUI: external Stopped rendered after event read, no safety poll" "$log"
  grep -Fx "IPN GUI: external Running rendered after event read, no safety poll" "$log"
  grep -Fx "IPN GUI: graceful close reaped original observer" "$log"
  if [[ "$mode" == ipn-startup ]]; then
    echo "IPN_RECOVERY: native desktop startup without daemon PASS"
  elif [[ "$mode" == ipn-repeat ]]; then
    echo "IPN_RECOVERY: three native desktop recovery cycles PASS"
  else
    echo "IPN_RECOVERY: full native desktop recovery PASS"
  fi
}
