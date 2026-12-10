#!/usr/bin/env bash
# Disposable container only. No host daemon, privileges or credentials mounted.
set -euo pipefail
umask 077
case "$#:$*" in
  0:|1:1.104.7)
    release=1.104.7
    upstream="tailscale/tailscale@sha256:72c1e19e0aedca96b8533bbb0b4368564410ff20b17e53b804eb6c1f04a31be4"
    ;;
  1:1.106.4)
    release=1.106.4
    upstream="ghcr.io/tailscale/tailscale@sha256:991a8f247d3f4c4eb21e4dfe8adfaa10636b2890b51a2ffaf7307151e20478bd"
    ;;
  *)
    echo "Unsupported fixture release" >&2
    exit 2
    ;;
esac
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
  --test installed --no-run --message-format=json > "$work/build.json"
test_bin="$(python3 - "$work/build.json" <<'PY'
import json, sys
with open(sys.argv[1]) as source:
    for line in source:
        value = json.loads(line)
        if value.get("reason") == "compiler-artifact" and value.get("target", {}).get("name") == "installed" and value.get("executable"):
            print(value["executable"])
            break
    else:
        raise SystemExit("test binary missing")
PY
)"
docker pull "$upstream"
docker image inspect --format '{{index .RepoDigests 0}}' "$upstream"
docker pull "$runtime"
docker image inspect --format '{{index .RepoDigests 0}}' "$runtime"
source_container="$(docker create "$upstream")"
docker cp "$source_container:/usr/local/bin/tailscale" "$work/tailscale"
docker cp "$source_container:/usr/local/bin/tailscaled" "$work/tailscaled"
# Only disposable copies, not the host installation.
chmod 755 "$work/tailscale" "$work/tailscaled"
sudo chown root:root "$work/tailscale" "$work/tailscaled"
timeout 70s docker run --rm --network none --cap-drop ALL \
  --cap-add SETUID --cap-add SETGID --cap-add CHOWN --cap-add DAC_OVERRIDE \
  --security-opt no-new-privileges \
  --env EASYTAILSCALE_FIXTURE_RELEASE="$release" \
  --mount "type=bind,src=$work/tailscale,dst=/usr/bin/tailscale,readonly" \
  --mount "type=bind,src=$work/tailscaled,dst=/usr/bin/tailscaled,readonly" \
  --mount "type=bind,src=$test_bin,dst=/usr/local/bin/adapter-tests,readonly" \
  --entrypoint /bin/bash "$runtime" -ec '
    export TS_NO_LOGS_NO_SUPPORT=true
    export LANG=C
    test "$(id -u nobody)" != 0
    /usr/bin/tailscale version
    run_user() {
      setpriv --reuid=nobody --regid=nogroup --clear-groups -- "$@"
    }
    run_user /usr/local/bin/adapter-tests --ignored --exact installed_cli_without_daemon --nocapture
    mkdir -p /var/run/tailscale
    /usr/bin/tailscaled --tun=userspace-networking --state=mem: >/tmp/daemon.log 2>&1 &
    daemon=$!
    trap "kill $daemon 2>/dev/null || true; wait $daemon 2>/dev/null || true" EXIT
    ready=false
    for i in $(seq 1 60); do
      kill -0 "$daemon"
      if /usr/bin/tailscale status --json --peers=false >/tmp/status.json 2>/dev/null &&
         grep -q '"'"'"BackendState": "NeedsLogin"'"'"' /tmp/status.json; then
        ready=true
        break
      fi
      sleep 0.2
    done
    test "$ready" = true
    run_user /usr/local/bin/adapter-tests --ignored --exact installed_cli_unregistered_daemon --nocapture
    echo "Unprivileged installed-path status: PASS"
    if run_user /usr/bin/tailscale switch --list --json >/dev/null 2>&1; then
      echo "Unprivileged profile list: permitted by this daemon"
    else
      echo "Unprivileged profile list: not available"
    fi
    kill "$daemon"
    wait "$daemon" || true
    trap - EXIT
    run_user /usr/local/bin/adapter-tests --ignored --exact installed_cli_without_daemon --nocapture
    echo "Daemon stop and unavailable state: PASS"
  '
