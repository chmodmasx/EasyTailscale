#!/usr/bin/env bash
# CI only. Preserve signed repository validation; never ignore failed indices.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
options=(-o Acquire::Retries=2 -o Acquire::http::Timeout=15 -o Acquire::https::Timeout=15)
for attempt in 1 2; do
  if timeout 180s apt-get "${options[@]}" -o APT::Update::Error-Mode=any update &&
     timeout 240s apt-get "${options[@]}" install -y --no-install-recommends "$@"; then
    exit 0
  fi
  echo "CI package preparation attempt $attempt failed" >&2
done
echo "INFRA_INVALID: required packages unavailable" >&2
exit 100
