#!/usr/bin/env bash
# CI only. Preserve signed repository validation; never ignore failed indices.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
options=(-o Acquire::Retries=1 -o Acquire::http::Timeout=15 -o Acquire::https::Timeout=15)
retry_phase() {
  local phase="$1" attempt status
  shift
  for attempt in 1 2; do
    if "$@"; then
      return 0
    else
      status=$?
      echo "CI APT $phase attempt $attempt failed (exit $status)" >&2
    fi
  done
  echo "INFRA_INVALID: APT $phase failed" >&2
  return 100
}
# Keep valid downloaded archives between download attempts. Do not update
# indices again between those attempts or interrupt dpkg with a short timer.
retry_phase update timeout --kill-after=15s 180s apt-get "${options[@]}" \
  -o APT::Update::Error-Mode=any update
retry_phase download timeout --kill-after=15s 480s apt-get "${options[@]}" \
  install -y --no-install-recommends --download-only "$@"
# No network fallback or ignored missing archives. The workflow's overall
# deadline still bounds installation; a dpkg error is not retried blindly.
if apt-get "${options[@]}" install -y --no-install-recommends --no-download "$@"; then
  echo "CI APT package preparation: PASS"
else
  status=$?
  echo "INFRA_INVALID: APT install failed (exit $status)" >&2
  exit "$status"
fi
