#!/usr/bin/env bash
# Sourced only by the existing network-isolated official-daemon fixture.
ipn_watch_gate() {
  local -a unpriv=(setpriv --reuid=nobody --regid=nogroup --clear-groups)
  local watch_log=/tmp/ipn-watch.log
  local watch_pid
  # No operator permission is granted to the observer.
  "${unpriv[@]}" /usr/local/bin/adapter-tests --ignored --exact local_intent_denied --nocapture || failure ipn-readonly-precondition
  if [[ "$EASY_FIXTURE_MODE" == ipn-rust ]]; then
    "${unpriv[@]}" /usr/local/bin/adapter-tests --ignored --exact rust_ipn_observes_external_changes --nocapture >"$watch_log" 2>&1 &
  else
    "${unpriv[@]}" /usr/local/bin/testcontrol ipn-watch >"$watch_log" 2>&1 &
  fi
  watch_pid=$!

  await_ipn_marker() {
    local marker="$1"
    local i
    for i in $(seq 1 100); do
      if grep -Fxq "IPN_GATE: $marker" "$watch_log"; then
        echo "IPN_GATE: $marker"
        return 0
      fi
      if grep -Eq '^IPN_GATE: (subscribe-failed|stream-failed|missing-initial-state|unexpected-state|disconnect-timeout|incomplete-state-sequence|unexpected-stream-end)$' "$watch_log"; then
        break
      fi
      sleep 0.2
    done
    grep -E '^IPN_GATE: (subscribe-failed|stream-failed|missing-initial-state|unexpected-state|disconnect-timeout|incomplete-state-sequence|unexpected-stream-end)$' "$watch_log" || true
    return 1
  }

  await_ipn_marker initial-running || failure ipn-initial
  # These explicit operations belong to the root fixture, not the observer.
  timeout 20s /usr/bin/tailscale down >/tmp/ipn-down.log 2>&1 || failure ipn-stop
  await_ipn_marker observed-stopped || failure ipn-stopped-event
  # Bare up preserves existing configured preferences and identity.
  timeout 20s /usr/bin/tailscale up >/tmp/ipn-up.log 2>&1 || failure ipn-reconnect
  await_ipn_marker observed-running || failure ipn-running-event
  "${unpriv[@]}" /usr/local/bin/adapter-tests --ignored --exact enrolled_inventory --nocapture || failure ipn-inventory
  kill "$a" || failure ipn-daemon-stop
  wait "$a" || true
  await_ipn_marker stream-closed || failure ipn-stream-close
  wait "$watch_pid" || failure ipn-watcher-exit
  echo "Unprivileged IPN subscription: initial state, external transitions and daemon shutdown PASS"
}
