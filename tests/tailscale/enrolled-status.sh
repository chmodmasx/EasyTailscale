#!/usr/bin/env bash
# Run only inside CI. Test-only control server is never reachable outside
# the container, and no host state or daemon socket is mounted.
set -euo pipefail
umask 077
control="$(realpath "$1")"
desktop_mode="${2:-}"
extra_mounts=()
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
install -m 0755 "$test_bin" "$work/adapter-tests"
install -m 0755 "$control" "$work/testcontrol"
docker pull "$upstream"
docker pull "$runtime"
if [[ "$desktop_mode" == desktop ]]; then
  cargo +1.88.0 build --locked -p easy-tailscale-app --features desktop
  cargo +1.88.0 test --locked -p easy-tailscale-app --features desktop --test live_desktop --no-run --message-format=json > "$work/desktop-build.json"
  desktop_test="$(python3 - "$work/desktop-build.json" <<'PY'
import json, sys
for line in open(sys.argv[1]):
    value = json.loads(line)
    if value.get("reason") == "compiler-artifact" and value.get("target", {}).get("name") == "live_desktop" and value.get("executable"):
        print(value["executable"])
        break
else:
    raise SystemExit("desktop test binary missing")
PY
)"
  # Cargo builds under umask 077; do not bind-mount private build outputs.
  # Stage disposable, readable/executable copies only, no host mode changes.
  install -m 0755 target/debug/easy-tailscale-app "$work/easy-tailscale-app"
  install -m 0755 "$desktop_test" "$work/desktop-tests"
  install -m 0755 tests/tailscale/capture-normal.sh "$work/capture-normal.sh"
  # Preparation only: runner network has working package access.
  # The actual fixture below remains --network none.
  docker build --network host --progress=plain -t easy-tailscale-desktop-ci -f tests/tailscale/desktop-runtime.Dockerfile tests
  runtime=easy-tailscale-desktop-ci
  evidence="$RUNNER_TEMP/live-desktop-evidence"
  mkdir -p "$evidence"
  chmod 0777 "$evidence"
  extra_mounts=(
    --mount "type=bind,src=$work/easy-tailscale-app,dst=/usr/local/bin/easy-tailscale-app,readonly"
    --mount "type=bind,src=$work/desktop-tests,dst=/usr/local/bin/desktop-tests,readonly"
    --mount "type=bind,src=$work/capture-normal.sh,dst=/usr/local/bin/capture-normal.sh,readonly"
    --mount "type=bind,src=$evidence,dst=/evidence"
  )
fi
source_container="$(docker create "$upstream")"
docker cp "$source_container:/usr/local/bin/tailscale" "$work/tailscale"
docker cp "$source_container:/usr/local/bin/tailscaled" "$work/tailscaled"
chmod 755 "$work/tailscale" "$work/tailscaled"
sudo chown root:root "$work/tailscale" "$work/tailscaled"
timeout 210s docker run --rm --network none --cap-drop ALL \
  --cap-add SETUID --cap-add SETGID --cap-add CHOWN --cap-add DAC_OVERRIDE \
  --security-opt no-new-privileges \
  --mount "type=bind,src=$work/tailscale,dst=/usr/bin/tailscale,readonly" \
  --mount "type=bind,src=$work/tailscaled,dst=/usr/bin/tailscaled,readonly" \
  --mount "type=bind,src=$work/testcontrol,dst=/usr/local/bin/testcontrol,readonly" \
  --mount "type=bind,src=$work/adapter-tests,dst=/usr/local/bin/adapter-tests,readonly" \
  "${extra_mounts[@]}" \
  --entrypoint /bin/bash "$runtime" -ec '
    export TS_NO_LOGS_NO_SUPPORT=true
    export LANG=C
    # Upstream integration harness explicitly assumes networking in tests.
    # This setting belongs only to this disposable --network none fixture.
    export TS_ASSUME_NETWORK_UP_FOR_TEST=1
    export TS_PANIC_IF_HIT_MAIN_CONTROL=1
    export TS_DISABLE_PORTMAPPER=1
    export TS_NETCHECK_GENERATE_204_URL=http://127.0.0.1:18080/generate_204
    /usr/local/bin/testcontrol >/tmp/control.log 2>&1 &
    control=$!
    mkdir -p /var/run/tailscale /tmp/node-a /tmp/node-b
    /usr/bin/tailscaled --tun=userspace-networking --port=0 --statedir=/tmp/node-a --state=mem: >/tmp/a.log 2>&1 &
    a=$!
    /usr/bin/tailscaled --tun=userspace-networking --port=0 --statedir=/tmp/node-b --state=mem: --socket=/tmp/b.sock >/tmp/b.log 2>&1 &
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
    failure() {
      echo "Fixture stage failed: $1" >&2
      /usr/bin/tailscale status --json --peers=false 2>/dev/null | grep -oE '"'"'"BackendState":[[:space:]]*"(NoState|NeedsLogin|NeedsMachineAuth|Stopped|Starting|Running)"'"'"' || true
      for file in /tmp/a.log /tmp/b.log /tmp/control.log /tmp/up-a.log /tmp/up-b.log; do
        [[ -f "$file" ]] || continue
        # Only fixed diagnostic categories; never print raw logs.
        for category in "network down" "paused" "connection refused" "deadline exceeded" "panic:" "permission denied" "no route to host" "register" "netmap" "derp" "starting" "running"; do
          count="$(grep -icF "$category" "$file" || true)"
          printf "%s: %s = %s\n" "${file##*/}" "$category" "$count"
        done
      done
      exit 1
    }
    /usr/bin/tailscale up --login-server=http://127.0.0.1:18080 --hostname=fixture-a --accept-dns=false --accept-routes=false --timeout=25s >/tmp/up-a.log 2>&1 || failure enrollment-a
    echo "Fixture node A enrolled"
    /usr/bin/tailscale --socket=/tmp/b.sock up --login-server=http://127.0.0.1:18080 --hostname=fixture-b --accept-dns=false --accept-routes=false --timeout=25s >/tmp/up-b.log 2>&1 || failure enrollment-b
    echo "Fixture node B enrolled"
    # Poll the typed assertion, not raw JSON or logs. Never print a failed payload.
    for i in $(seq 1 50); do
      if setpriv --reuid=nobody --regid=nogroup --clear-groups -- /usr/local/bin/adapter-tests --ignored --exact enrolled_inventory --nocapture >/tmp/result.log 2>&1; then
        cat /tmp/result.log
        if [[ -f /usr/local/bin/desktop-tests ]]; then
          run_user() {
            setpriv --reuid=nobody --regid=nogroup --clear-groups -- "$@"
          }
          for binary in /usr/local/bin/easy-tailscale-app /usr/local/bin/desktop-tests /usr/local/bin/capture-normal.sh; do
            run_user test -r "$binary"
            run_user test -x "$binary"
          done
          echo "Unprivileged desktop artifact permissions: PASS"
          run_user /usr/local/bin/desktop-tests --ignored --exact normal_desktop_reads_actual_devices --nocapture
          run_user mkdir -p /tmp/desktop-home
          run_user env HOME=/tmp/desktop-home xvfb-run -a -s "-screen 0 1280x800x24" bash /usr/local/bin/capture-normal.sh /evidence/01-running.png
          kill "$a"
          wait "$a" || true
          run_user /usr/local/bin/desktop-tests --ignored --exact normal_desktop_reports_daemon_unavailable --nocapture
          run_user env HOME=/tmp/desktop-home xvfb-run -a -s "-screen 0 1280x800x24" bash /usr/local/bin/capture-normal.sh /evidence/02-unavailable.png
          if cmp -s /evidence/01-running.png /evidence/02-unavailable.png; then
            echo "Unexpected identical normal-mode screenshots" >&2
            exit 1
          fi
          echo "Normal-mode desktop screenshots captured before and after daemon shutdown"
        fi
        exit 0
      fi
      sleep 0.2
    done
    grep -oE "FIXTURE_CHECK: [a-z-]+" /tmp/result.log | sort -u || true
    failure inventory-assertion
  '
