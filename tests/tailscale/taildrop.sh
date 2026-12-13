#!/usr/bin/env bash
# Test-only synthetic files and two daemon sockets in network-none fixture.
taildrop_targets_gate() {
  [[ "$EASY_FIXTURE_MODE" == taildrop-targets ]] || return 1
  local ready=false
  for _ in $(seq 1 80); do
    if /usr/local/bin/taildrop-tests --ignored --exact actual_taildrop_candidate --nocapture >/tmp/taildrop-candidate.log 2>&1; then
      ready=true
      break
    fi
    sleep .25
  done
  if [[ "$ready" != true ]]; then
    # The test assertion includes only fixed fixture names and typed errors.
    cat /tmp/taildrop-candidate.log >&2
    /usr/bin/tailscale version --daemon --json | grep -oE '"majorMinorPatch"[[:space:]]*:[[:space:]]*"[^"]+"' >&2 || true
    /usr/bin/tailscale status --json | grep -oE '"TaildropTarget"[[:space:]]*:[[:space:]]*[0-9]+' | sort | uniq -c >&2 || true
    return 1
  fi
  cat /tmp/taildrop-candidate.log
}

taildrop_transfer_gate() {
  [[ "$EASY_FIXTURE_MODE" == taildrop-transfer && "$(id -u)" == 0 ]] || return 1
  # Configure only the two disposable daemons in the existing network-none
  # fixture. The product must never change the operator or elevate itself.
  /usr/bin/tailscale set --operator=nobody >/tmp/taildrop-operator-a.log 2>&1 || return 1
  /usr/bin/tailscale --socket=/tmp/b.sock set --operator=nobody >/tmp/taildrop-operator-b.log 2>&1 || return 1
  setpriv --reuid=nobody --regid=nogroup --clear-groups -- \
    bash -ec 'source /usr/local/bin/taildrop.sh; taildrop_transfer_unprivileged'
}

taildrop_transfer_unprivileged() {
  [[ "$EASY_FIXTURE_MODE" == taildrop-transfer && "$(id -u)" != 0 ]] || return 1
  echo 'Official CLI send/receive as unprivileged fixture operator'
  local target="" dir
  # The official target list is obtained from the actual daemon. No
  # arbitrary host, network, user-selected data or production command.
  target="$(/usr/bin/tailscale file cp --targets | awk 'NR==1 {print $1} END {if (NR!=1) exit 1}')" || return 1
  [[ "$target" =~ ^100\.[0-9]+\.[0-9]+\.[0-9]+$ ]] || return 1
  dir="$(mktemp -d)" || return 1
  mkdir "$dir/source" "$dir/inbox" || return 1
  printf 'synthetic-taildrop-payload\n' >"$dir/source/fixture.txt"
  printf 'existing-file-must-survive\n' >"$dir/inbox/fixture.txt"
  cp "$dir/inbox/fixture.txt" "$dir/original.txt" || return 1
  timeout 40s /usr/bin/tailscale file cp "$dir/source/fixture.txt" "$target:" >"$dir/send.log" 2>&1 || return 1
  echo 'Official Taildrop send accepted: PASS'
  # Skip is intentionally nonzero on a conflict; verify the existing
  # file is unchanged and then retrieve the still-queued payload by rename.
  local skip_rc=0
  timeout 15s /usr/bin/tailscale --socket=/tmp/b.sock file get --conflict=skip "$dir/inbox" >"$dir/skip.log" 2>&1 || skip_rc=$?
  [[ "$skip_rc" == 1 ]] || { echo 'Expected CLI conflict failure' >&2; return 1; }
  cmp "$dir/original.txt" "$dir/inbox/fixture.txt" || return 1
  echo 'Taildrop skip preserves existing destination: PASS'
  timeout 15s /usr/bin/tailscale --socket=/tmp/b.sock file get --conflict=rename "$dir/inbox" >"$dir/get.log" 2>&1 || return 1
  cmp "$dir/original.txt" "$dir/inbox/fixture.txt" || return 1
  local -a received=()
  mapfile -d '' -t received < <(find "$dir/inbox" -maxdepth 1 -type f ! -name fixture.txt -print0)
  [[ "${#received[@]}" == 1 ]] || return 1
  cmp "$dir/source/fixture.txt" "${received[0]}" || return 1
  echo 'Taildrop rename collision, exact received bytes and original unchanged: PASS'
  rm -rf "$dir"
  echo 'Unprivileged official Taildrop roundtrip: PASS'
}
