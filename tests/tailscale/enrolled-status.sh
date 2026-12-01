#!/usr/bin/env bash
# Run only inside CI. Test-only control server is never reachable outside
# the container, and no host state or daemon socket is mounted.
set -euo pipefail
umask 077
control="$(realpath "$1")"
upstream="tailscale/tailscale@sha256:72c1e19e0aedca96b8533bbb0b4368564410ff20b17e53b804eb6c1f04a31be4"
runtime="ubuntu@sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b"
work="$(mktemp -d)"
source_container=""
cleanup() {
  if [[ -n "$source_container" ]]; then
    docker rm "$source_container" >/dev/null 2>&1 || true
  fi
  rm -rf "$work"
}
trap cleanup EXIT
cargo +1.88.0 test --locked -p easy-tailscale-tailscale-client --features cli \
  --test enrolled --no-run --message-format=json > "$work/build.json"
test_bin="$(python3 - "$work/build.json" <<'PY'
import json, sys
with open(sys.argv[1]) as source:
    for line in source:
        value = json.loads(line)
        if value.get("reason") == "compiler-artifact" and value.get("target", {}).get("name") == "enrolled" and value.get("executable"):
            print(value["executable"])
            break
    else:
        raise SystemExit("test binary missing")
PY
)"
docker pull "$upstream"
docker pull "$runtime"
source_container="$(docker create "$upstream")"
docker cp "$source_container:/usr/local/bin/tailscale" "$work/tailscale"
docker cp "$source_container:/usr/local/bin/tailscaled" "$work/tailscaled"
chmod 755 "$work/tailscale" "$work/tailscaled"
sudo chown root:root "$work/tailscale" "$work/tailscaled"
timeout 150s docker run --rm --network none --cap-drop ALL \
  --cap-add SETUID --cap-add SETGID --cap-add CHOWN --cap-add DAC_OVERRIDE \
  --security-opt no-new-privileges \
  --mount "type=bind,src=$work/tailscale,dst=/usr/bin/tailscale,readonly" \
  --mount "type=bind,src=$work/tailscaled,dst=/usr/bin/tailscaled,readonly" \
  --mount "type=bind,src=$control,dst=/usr/local/bin/testcontrol,readonly" \
  --mount "type=bind,src=$test_bin,dst=/usr/local/bin/adapter-tests,readonly" \
  --entrypoint /bin/bash "$runtime" -ec '
    export TS_NO_LOGS_NO_SUPPORT=true
    export LANG=C
    /usr/local/bin/testcontrol >/tmp/control.log 2>&1 &
    control=$!
    mkdir -p /var/run/tailscale
    /usr/bin/tailscaled --tun=userspace-networking --port=0 --state=mem: >/tmp/a.log 2>&1 &
    a=$!
    /usr/bin/tailscaled --tun=userspace-networking --port=0 --state=mem: --socket=/tmp/b.sock >/tmp/b.log 2>&1 &
    b=$!
    trap "kill $a $b $control 2>/dev/null || true; wait $a $b $control 2>/dev/null || true" EXIT
    ready=false
    for i in $(seq 1 60); do
      kill -0 "$a" "$b" "$control"
      if /usr/bin/tailscale status --json --peers=false >/dev/null 2>&1 &&
         /usr/bin/tailscale --socket=/tmp/b.sock status --json --peers=false >/dev/null 2>&1; then
        ready=true
        break
      fi
      sleep 0.2
    done
    test "$ready" = true
    echo "Both isolated daemon sockets ready"
    /usr/bin/tailscale up --login-server=http://127.0.0.1:18080 --hostname=fixture-a --accept-dns=false --accept-routes=false --timeout=25s >/tmp/up-a.log 2>&1
    echo "Fixture node A enrolled"
    /usr/bin/tailscale --socket=/tmp/b.sock up --login-server=http://127.0.0.1:18080 --hostname=fixture-b --accept-dns=false --accept-routes=false --timeout=25s >/tmp/up-b.log 2>&1
    echo "Fixture node B enrolled"
    # Poll the typed assertion, not raw JSON or logs. Never print a failed payload.
    for i in $(seq 1 50); do
      if setpriv --reuid=nobody --regid=nogroup --clear-groups -- /usr/local/bin/adapter-tests --ignored --exact enrolled_inventory --nocapture >/tmp/result.log 2>&1; then
        cat /tmp/result.log
        exit 0
      fi
      sleep 0.2
    done
    echo "Enrolled inventory assertion not satisfied within deadline" >&2
    exit 1
  '
