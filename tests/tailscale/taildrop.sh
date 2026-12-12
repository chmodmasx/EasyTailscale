#!/usr/bin/env bash
# Test-only synthetic files and two daemon sockets in network-none fixture.
taildrop_gate() {
  [[ "$EASY_FIXTURE_MODE" == taildrop ]]
  local ready=false target="" dir
  for _ in $(seq 1 80); do
    if /usr/local/bin/taildrop-tests --ignored --exact actual_taildrop_candidate --nocapture >/tmp/taildrop-candidate.log 2>&1; then
      ready=true
      break
    fi
    sleep .25
  done
  [[ "$ready" == true ]] || return 1
  cat /tmp/taildrop-candidate.log
  # The official target list is obtained from the actual daemon. No
  # arbitrary host, network, user-selected data or production command.
  target="$(/usr/bin/tailscale file cp --targets | awk 'NR==1 {print $1} END {if (NR!=1) exit 1}')" || return 1
  [[ "$target" =~ ^100\.[0-9]+\.[0-9]+\.[0-9]+$ ]] || return 1
  dir="$(mktemp -d)" || return 1
  mkdir "$dir/source" "$dir/inbox" || return 1
  printf 'synthetic-taildrop-payload\n' >"$dir/source/fixture.txt"
  printf 'existing-file-must-survive\n' >"$dir/inbox/fixture.txt"
  cp "$dir/inbox/fixture.txt" "$dir/original.txt" || return 1
  timeout 40s /usr/bin/tailscale file cp "$dir/source/fixture.txt" "$target:" >/tmp/taildrop-send.log 2>&1 || return 1
  echo 'Official Taildrop send accepted: PASS'
  # Skip is intentionally nonzero on a conflict; verify the existing
  # file is unchanged and then retrieve the still-queued payload by rename.
  local skip_rc=0
  timeout 15s /usr/bin/tailscale --socket=/tmp/b.sock file get --conflict=skip "$dir/inbox" >/tmp/taildrop-skip.log 2>&1 || skip_rc=$?
  [[ "$skip_rc" == 1 ]] || { echo 'Expected CLI conflict failure' >&2; return 1; }
  cmp "$dir/original.txt" "$dir/inbox/fixture.txt" || return 1
  echo 'Taildrop skip preserves existing destination: PASS'
  timeout 15s /usr/bin/tailscale --socket=/tmp/b.sock file get --conflict=rename "$dir/inbox" >/tmp/taildrop-get.log 2>&1 || return 1
  cmp "$dir/original.txt" "$dir/inbox/fixture.txt" || return 1
  local -a received=()
  mapfile -d '' -t received < <(find "$dir/inbox" -maxdepth 1 -type f ! -name fixture.txt -print0)
  [[ "${#received[@]}" == 1 ]] || return 1
  cmp "$dir/source/fixture.txt" "${received[0]}" || return 1
  echo 'Taildrop rename collision, exact received bytes and original unchanged: PASS'
  rm -rf "$dir"
}
