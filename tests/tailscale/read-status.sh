#!/usr/bin/env bash
set -euo pipefail
umask 077
image="tailscale/tailscale@sha256:72c1e19e0aedca96b8533bbb0b4368564410ff20b17e53b804eb6c1f04a31be4"
docker pull "$image"
docker image inspect --format '{{index .RepoDigests 0}}' "$image"
timeout 35s docker run --rm --network none --cap-drop ALL \
  --security-opt no-new-privileges --entrypoint /bin/sh "$image" -ec '
    export TS_NO_LOGS_NO_SUPPORT=true
    tailscaled --tun=userspace-networking --state=mem: --socket=/tmp/ts.sock >/tmp/daemon.log 2>&1 &
    daemon=$!
    trap "kill $daemon 2>/dev/null || true" EXIT
    for i in $(seq 1 50); do
      kill -0 "$daemon"
      if tailscale --socket=/tmp/ts.sock status --json --peers=false >/tmp/status.json 2>/dev/null; then
        if grep -q '"'"'"BackendState": "NeedsLogin"'"'"' /tmp/status.json; then
          cat /tmp/status.json
          exit 0
        fi
      fi
      sleep 0.2
    done
    exit 1
  ' > "$RUNNER_TEMP/tailscale-status.json"
test -s "$RUNNER_TEMP/tailscale-status.json"
echo "Isolated daemon response captured without logging payload"
