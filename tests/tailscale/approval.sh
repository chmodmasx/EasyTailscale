#!/usr/bin/env bash
# Sourced only inside the isolated official-daemon fixture.
approval_gate() {
  local -a unpriv=(setpriv --reuid=nobody --regid=nogroup --clear-groups)
  "${unpriv[@]}" /usr/local/bin/adapter-tests --ignored --exact initial_no_pending_challenge --nocapture || failure approval-before-consent
  "${unpriv[@]}" /usr/local/bin/adapter-tests --ignored --exact initial_enable_request --nocapture || failure approval-initial-enable
  "${unpriv[@]}" /usr/local/bin/adapter-tests --ignored --exact approval_observes_pending --nocapture || failure approval-pending
  touch /tmp/easy-fixture-approval/authenticate
  "${unpriv[@]}" /usr/local/bin/adapter-tests --ignored --exact approval_observes_admin_required --nocapture || failure approval-admin-required
  touch /tmp/easy-fixture-approval/approve
  "${unpriv[@]}" /usr/local/bin/adapter-tests --ignored --exact approval_observes_running --nocapture || failure approval-running
  echo "Real daemon authorization and administrative approval sequence: PASS"
}
