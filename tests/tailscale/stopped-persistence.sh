#!/usr/bin/env bash
# Independent lifecycle gate, sourced only inside the isolated fixture.
stopped_persistence_gate() {
  local before after ready
  local -a as_user=(setpriv --reuid=nobody --regid=nogroup --clear-groups --)
  local adapter=/usr/local/bin/adapter-tests
  read_stopped_fixture_id() {
    /usr/bin/tailscale status --json --peers=false 2>/dev/null |
      grep -m1 -oE '"ID":[[:space:]]*"TESTCTRL[0-9a-f]+"'
  }
  before="$(read_stopped_fixture_id)"
  [[ -n "$before" && -s "$state_a" ]] || failure stopped-persistence-state
  # Synthetic operator provisioning happens only in the disposable fixture.
  /usr/bin/tailscale set --operator=nobody >/tmp/operator.log 2>&1 || failure stopped-persistence-operator
  "${as_user[@]}" "$adapter" --ignored --exact service_disconnect --nocapture || failure stopped-persistence-disconnect
  kill "$a"
  wait "$a" || true
  start_a
  "${as_user[@]}" "$adapter" --ignored --exact stopped_after_restart --nocapture || failure stopped-persistence-restart
  # Explicit consent is simulated by the typed adapter call, not by up/login.
  "${as_user[@]}" "$adapter" --ignored --exact service_reconnect --nocapture || failure stopped-persistence-reconnect
  ready=false
  for _ in $(seq 1 60); do
    if "${as_user[@]}" "$adapter" --ignored --exact enrolled_inventory >/tmp/stopped-result.log 2>&1; then
      ready=true
      break
    fi
    sleep 0.25
  done
  [[ "$ready" == true ]] || failure stopped-persistence-inventory
  after="$(read_stopped_fixture_id)"
  [[ "$before" == "$after" ]] || failure stopped-persistence-identity
  echo "Explicit reconnect after stopped restart restored original identity and peer: PASS"
}
