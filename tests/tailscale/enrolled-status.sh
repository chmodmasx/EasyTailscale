#!/usr/bin/env bash
# Run only inside CI. Test-only control server is never reachable outside
# the container, and no host state or daemon socket is mounted.
set -euo pipefail
umask 077
control="$(realpath "$1")"
desktop_mode="${2:-}"
benchmark_order="${3:-abba}"
case "$benchmark_order" in abba|baab) ;; *) exit 2 ;; esac
if [[ "$desktop_mode" != desktop-benchmark && "$benchmark_order" != abba ]]; then exit 2; fi
case "$desktop_mode" in ""|desktop|desktop-initial|persistence|pending|connection|initial|multi-peer|service-traffic|stopped-persistence|approval|ipn-watch|ipn-rust|desktop-ipn|desktop-ipn-recovery|desktop-ipn-startup|desktop-ipn-repeat|desktop-benchmark|desktop-notifications|taildrop-targets|taildrop-transfer|taildrop-progress) ;; *) exit 2 ;; esac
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
install -m 0644 tests/tailscale/service-traffic.sh "$work/service-traffic.sh"
install -m 0644 tests/tailscale/stopped-persistence.sh "$work/stopped-persistence.sh"
install -m 0644 tests/tailscale/approval.sh "$work/approval.sh"
install -m 0644 tests/tailscale/ipn-watch.sh "$work/ipn-watch.sh"
if [[ "$desktop_mode" == taildrop-targets || "$desktop_mode" == taildrop-transfer ]]; then
  cargo +1.88.0 test --locked -p easy-tailscale-tailscale-client --features cli --test taildrop --no-run --message-format=json > "$work/taildrop-build.json"
  taildrop_test="$(python3 -c 'import json,sys; print(next(x["executable"] for x in map(json.loads,sys.stdin) if x.get("reason")=="compiler-artifact" and x.get("target",{}).get("name")=="taildrop" and x.get("executable")))' < "$work/taildrop-build.json")"
  install -m 0755 "$taildrop_test" "$work/taildrop-tests"
  install -m 0644 tests/tailscale/taildrop.sh "$work/taildrop.sh"
  extra_mounts+=(--mount "type=bind,src=$work/taildrop-tests,dst=/usr/local/bin/taildrop-tests,readonly" --mount "type=bind,src=$work/taildrop.sh,dst=/usr/local/bin/taildrop.sh,readonly")
fi
docker pull "$upstream"
docker pull "$runtime"
if [[ "$desktop_mode" == desktop || "$desktop_mode" == desktop-initial || "$desktop_mode" == desktop-ipn || "$desktop_mode" == desktop-ipn-recovery || "$desktop_mode" == desktop-ipn-startup || "$desktop_mode" == desktop-ipn-repeat || "$desktop_mode" == desktop-benchmark || "$desktop_mode" == desktop-notifications ]]; then
  feature=desktop
  if [[ "$desktop_mode" == desktop-notifications ]]; then feature=experimental-tray; fi
  cargo +1.88.0 build --locked -p easy-tailscale-app --features "$feature"
  # Integration tests also build the binary target. Stage the exact
  # requested executable before any subsequent Cargo invocation.
  install -m 0755 target/debug/easy-tailscale-app "$work/easy-tailscale-app"
  echo "Staged GUI feature: $feature"
  sha256sum "$work/easy-tailscale-app"
  cargo +1.88.0 test --locked -p easy-tailscale-app --features "$feature" --test live_desktop --no-run --message-format=json > "$work/desktop-build.json"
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
  install -m 0755 "$desktop_test" "$work/desktop-tests"
  install -m 0755 tests/tailscale/capture-normal.sh "$work/capture-normal.sh"
  install -m 0644 tests/tailscale/gui-actions.sh "$work/gui-actions.sh"
  install -m 0644 tests/tailscale/gui-ipn.sh "$work/gui-ipn.sh"
  install -m 0644 tests/tailscale/gui-ipn-recovery.sh "$work/gui-ipn-recovery.sh"
  install -m 0644 tests/tailscale/ipn-recovery-fixture.sh "$work/ipn-recovery-fixture.sh"
  if [[ "$desktop_mode" == desktop-benchmark ]]; then
    install -m 0644 tests/tailscale/desktop-benchmark.sh "$work/desktop-benchmark.sh"
    install -m 0644 tests/tailscale/benchmark-sample.py "$work/benchmark-sample.py"
  fi
  install -m 0644 tests/wayland/session.sh "$work/wayland-session.sh"
  bash tests/wayland/build-pointer.sh "$work/fixture-pointer"
  # Preparation only: runner network has working package access.
  # The actual fixture below remains --network none.
  build_target=normal
  if [[ "$desktop_mode" == desktop-benchmark ]]; then build_target=benchmark; fi
  if [[ "$desktop_mode" == desktop-notifications ]]; then build_target=notifications; fi
  docker build --target "$build_target" --network host --progress=plain -t easy-tailscale-desktop-ci -f tests/tailscale/desktop-runtime.Dockerfile tests
  runtime=easy-tailscale-desktop-ci
  evidence="$RUNNER_TEMP/live-desktop-evidence"
  mkdir -p "$evidence"
  chmod 0777 "$evidence"
  extra_mounts=(
    --mount "type=bind,src=$work/easy-tailscale-app,dst=/usr/local/bin/easy-tailscale-app,readonly"
    --mount "type=bind,src=$work/desktop-tests,dst=/usr/local/bin/desktop-tests,readonly"
    --mount "type=bind,src=$work/capture-normal.sh,dst=/usr/local/bin/capture-normal.sh,readonly"
    --mount "type=bind,src=$work/gui-actions.sh,dst=/usr/local/bin/gui-actions.sh,readonly"
    --mount "type=bind,src=$work/gui-ipn.sh,dst=/usr/local/bin/gui-ipn.sh,readonly"
    --mount "type=bind,src=$work/gui-ipn-recovery.sh,dst=/usr/local/bin/gui-ipn-recovery.sh,readonly"
    --mount "type=bind,src=$work/ipn-recovery-fixture.sh,dst=/usr/local/bin/ipn-recovery-fixture.sh,readonly"
    --mount "type=bind,src=$work/wayland-session.sh,dst=/usr/local/bin/wayland-session.sh,readonly"
    --mount "type=bind,src=$work/fixture-pointer,dst=/usr/local/bin/fixture-pointer,readonly"
    --mount "type=bind,src=$evidence,dst=/evidence"
  )
  if [[ "$desktop_mode" == desktop-notifications ]]; then
    install -m 0644 tests/tray/watcher.py "$work/notification-watcher.py"
    install -m 0644 tests/tray/notifications.py "$work/notifications.py"
    install -m 0644 tests/tailscale/gui-notifications.sh "$work/gui-notifications.sh"
    extra_mounts+=(
      --mount "type=bind,src=$work/notification-watcher.py,dst=/usr/local/bin/notification-watcher.py,readonly"
      --mount "type=bind,src=$work/notifications.py,dst=/usr/local/bin/notifications.py,readonly"
      --mount "type=bind,src=$work/gui-notifications.sh,dst=/usr/local/bin/gui-notifications.sh,readonly"
    )
  fi
  if [[ "$desktop_mode" == desktop-benchmark ]]; then
    extra_mounts+=(
      --mount "type=bind,src=$work/desktop-benchmark.sh,dst=/usr/local/bin/desktop-benchmark.sh,readonly"
      --mount "type=bind,src=$work/benchmark-sample.py,dst=/usr/local/bin/benchmark-sample.py,readonly"
    )
  fi
fi
source_container="$(docker create "$upstream")"
docker cp "$source_container:/usr/local/bin/tailscale" "$work/tailscale"
docker cp "$source_container:/usr/local/bin/tailscaled" "$work/tailscaled"
chmod 755 "$work/tailscale" "$work/tailscaled"
sudo chown root:root "$work/tailscale" "$work/tailscaled"
fixture_timeout=300s
if [[ "$desktop_mode" == desktop-benchmark ]]; then fixture_timeout=900s; fi
if [[ "$desktop_mode" == desktop-ipn-repeat ]]; then fixture_timeout=420s; fi
timeout "$fixture_timeout" docker run --rm --network none --cap-drop ALL \
  --cap-add SETUID --cap-add SETGID --cap-add CHOWN --cap-add DAC_OVERRIDE \
  --security-opt no-new-privileges \
  -e "EASY_FIXTURE_MODE=$desktop_mode" \
  -e "EASY_BENCHMARK_ORDER=$benchmark_order" \
  --mount "type=bind,src=$work/tailscale,dst=/usr/bin/tailscale,readonly" \
  --mount "type=bind,src=$work/tailscaled,dst=/usr/bin/tailscaled,readonly" \
  --mount "type=bind,src=$work/testcontrol,dst=/usr/local/bin/testcontrol,readonly" \
  --mount "type=bind,src=$work/service-traffic.sh,dst=/usr/local/bin/service-traffic.sh,readonly" \
  --mount "type=bind,src=$work/stopped-persistence.sh,dst=/usr/local/bin/stopped-persistence.sh,readonly" \
  --mount "type=bind,src=$work/approval.sh,dst=/usr/local/bin/approval.sh,readonly" \
  --mount "type=bind,src=$work/ipn-watch.sh,dst=/usr/local/bin/ipn-watch.sh,readonly" \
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
    if [[ "$EASY_FIXTURE_MODE" == pending || "$EASY_FIXTURE_MODE" == initial || "$EASY_FIXTURE_MODE" == desktop-initial ]]; then
      export EASY_FIXTURE_REQUIRE_AUTH=1
    fi
    if [[ "$EASY_FIXTURE_MODE" == approval ]]; then
      export EASY_FIXTURE_REQUIRE_AUTH=1
      mkdir -m 0700 /tmp/easy-fixture-approval
    fi
    /usr/local/bin/testcontrol >/tmp/control.log 2>&1 &
    control=$!
    mkdir -p /var/run/tailscale /tmp/node-a /tmp/node-b
    state_a=mem:
    if [[ "$EASY_FIXTURE_MODE" == persistence || "$EASY_FIXTURE_MODE" == multi-peer || "$EASY_FIXTURE_MODE" == service-traffic || "$EASY_FIXTURE_MODE" == stopped-persistence || "$EASY_FIXTURE_MODE" == desktop-ipn-recovery || "$EASY_FIXTURE_MODE" == desktop-ipn-startup || "$EASY_FIXTURE_MODE" == desktop-ipn-repeat ]]; then state_a=/tmp/node-a/tailscaled.state; fi
    start_a() {
      local -a proxy_args=()
      if [[ "$EASY_FIXTURE_MODE" == service-traffic ]]; then proxy_args=(--socks5-server=127.0.0.1:18082); fi
      /usr/bin/tailscaled --tun=userspace-networking --port=0 --statedir=/tmp/node-a --state="$state_a" "${proxy_args[@]}" >/tmp/a.log 2>&1 &
      a=$!
    }
    start_a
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
      timeout 5s /usr/bin/tailscale status --json --peers=false 2>/dev/null | grep -oE '"'"'"BackendState":[[:space:]]*"(NoState|NeedsLogin|NeedsMachineAuth|Stopped|Starting|Running)"'"'"' || true
      for file in /tmp/a.log /tmp/b.log /tmp/c.log /tmp/d.log /tmp/control.log /tmp/up-a.log /tmp/up-b.log /tmp/up-c.log /tmp/up-d.log; do
        [[ -f "$file" ]] || continue
        # Only fixed diagnostic categories; never print raw logs.
        for category in "network down" "paused" "connection refused" "deadline exceeded" "panic:" "permission denied" "no route to host" "register" "netmap" "derp" "starting" "running"; do
          count="$(grep -icF "$category" "$file" || true)"
          printf "%s: %s = %s\n" "${file##*/}" "$category" "$count"
        done
      done
      exit 1
    }
    if [[ "$EASY_FIXTURE_MODE" == initial || "$EASY_FIXTURE_MODE" == desktop-initial || "$EASY_FIXTURE_MODE" == approval ]]; then
      # Configure the disposable daemon for the local test provider only.
      # This is fixture setup, not a production operation.
      /usr/bin/tailscale debug localapi POST start "{\"UpdatePrefs\":{\"ControlURL\":\"http://127.0.0.1:18080\",\"WantRunning\":false,\"LoggedOut\":true,\"OperatorUser\":\"nobody\",\"Hostname\":\"fixture-a\"}}" >/tmp/configure.log 2>&1 || failure initial-config
      if [[ "$EASY_FIXTURE_MODE" == approval ]]; then
        source /usr/local/bin/approval.sh
        approval_gate
      elif [[ "$EASY_FIXTURE_MODE" == desktop-initial ]]; then
        setpriv --reuid=nobody --regid=nogroup --clear-groups -- mkdir -p /tmp/desktop-home
        setpriv --reuid=nobody --regid=nogroup --clear-groups -- env HOME=/tmp/desktop-home bash /usr/local/bin/capture-normal.sh /evidence/05-initial.png initial || failure desktop-initial
      else
        setpriv --reuid=nobody --regid=nogroup --clear-groups -- /usr/local/bin/adapter-tests --ignored --exact initial_enable_request --nocapture || failure initial-enable
      fi
      exit 0
    fi
    if [[ "$EASY_FIXTURE_MODE" == pending ]]; then
      # Official CLI initiates a login on a disposable daemon only.
      # A local test provider is intentionally rejected by the product.
      /usr/bin/tailscale up --login-server=http://127.0.0.1:18080 --hostname=fixture-a --accept-dns=false --accept-routes=false --timeout=25s --json >/tmp/pending.log 2>&1 &
      login=$!
      trap "kill $login $a $b $control 2>/dev/null || true; wait $login $a $b $control 2>/dev/null || true" EXIT
      for i in $(seq 1 60); do
        if setpriv --reuid=nobody --regid=nogroup --clear-groups -- /usr/local/bin/adapter-tests --ignored --exact pending_custom_provider_rejected --nocapture >/tmp/result.log 2>&1; then
          cat /tmp/result.log
          kill "$login" 2>/dev/null || true
          wait "$login" || true
          echo "Actual pending local-provider authorization rejected without mutation"
          exit 0
        fi
        sleep 0.2
      done
      failure pending-authorization
    fi
    /usr/bin/tailscale up --login-server=http://127.0.0.1:18080 --hostname=fixture-a --accept-dns=false --accept-routes=false --timeout=25s >/tmp/up-a.log 2>&1 || failure enrollment-a
    echo "Fixture node A enrolled"
    /usr/bin/tailscale --socket=/tmp/b.sock up --login-server=http://127.0.0.1:18080 --hostname=fixture-b --accept-dns=false --accept-routes=false --timeout=25s >/tmp/up-b.log 2>&1 || failure enrollment-b
    echo "Fixture node B enrolled"
    if [[ "$EASY_FIXTURE_MODE" == multi-peer ]]; then
      # All four daemons remain inside this disposable network namespace.
      mkdir -p /tmp/node-c /tmp/node-d
      /usr/bin/tailscaled --tun=userspace-networking --port=0 --statedir=/tmp/node-c --state=mem: --socket=/tmp/c.sock >/tmp/c.log 2>&1 &
      c=$!
      /usr/bin/tailscaled --tun=userspace-networking --port=0 --statedir=/tmp/node-d --state=mem: --socket=/tmp/d.sock >/tmp/d.log 2>&1 &
      d=$!
      trap "kill \$a \$b \$c \$d \$control 2>/dev/null || true; wait \$a \$b \$c \$d \$control 2>/dev/null || true" EXIT
      ready=false
      for i in $(seq 1 60); do
        kill -0 "$a" "$b" "$c" "$d" "$control"
        if /usr/bin/tailscale --socket=/tmp/c.sock status --json --peers=false >/dev/null 2>&1 &&
           /usr/bin/tailscale --socket=/tmp/d.sock status --json --peers=false >/dev/null 2>&1; then
          ready=true
          break
        fi
        sleep 0.2
      done
      test "$ready" = true || failure multi-peer-sockets
      /usr/bin/tailscale --socket=/tmp/c.sock up --login-server=http://127.0.0.1:18080 --hostname=fixture-c --accept-dns=false --accept-routes=false --timeout=25s >/tmp/up-c.log 2>&1 || failure enrollment-c
      /usr/bin/tailscale --socket=/tmp/d.sock up --login-server=http://127.0.0.1:18080 --hostname=fixture-d --accept-dns=false --accept-routes=false --timeout=25s >/tmp/up-d.log 2>&1 || failure enrollment-d
      assert_four_nodes() {
        for i in $(seq 1 80); do
          if setpriv --reuid=nobody --regid=nogroup --clear-groups -- /usr/local/bin/adapter-tests --ignored --exact four_node_inventory --nocapture >/tmp/multi-result.log 2>&1; then
            cat /tmp/multi-result.log
            return 0
          fi
          sleep 0.25
        done
        return 1
      }
      assert_four_nodes || failure multi-peer-inventory
      read_id() {
        /usr/bin/tailscale status --json --peers=false 2>/dev/null |
          grep -m1 -oE "\\\"ID\\\":[[:space:]]*\\\"TESTCTRL[0-9a-f]+\\\""
      }
      before="$(read_id)"
      test -n "$before"
      test -s "$state_a"
      kill "$a"
      wait "$a" || true
      start_a
      assert_four_nodes || failure multi-peer-restart
      after="$(read_id)"
      test "$before" = "$after" || failure multi-peer-identity
      echo "Four-daemon persistence: same local identity and three peers after daemon restart"
      exit 0
    fi
    # Poll the typed assertion, not raw JSON or logs. Never print a failed payload.
    for i in $(seq 1 50); do
      if setpriv --reuid=nobody --regid=nogroup --clear-groups -- /usr/local/bin/adapter-tests --ignored --exact enrolled_inventory --nocapture >/tmp/result.log 2>&1; then
        cat /tmp/result.log
        if [[ "$EASY_FIXTURE_MODE" == ipn-watch || "$EASY_FIXTURE_MODE" == ipn-rust ]]; then
          source /usr/local/bin/ipn-watch.sh
          ipn_watch_gate
          exit 0
        fi
        if [[ "$EASY_FIXTURE_MODE" == stopped-persistence ]]; then
          source /usr/local/bin/stopped-persistence.sh
          stopped_persistence_gate
          exit 0
        fi
        if [[ "$EASY_FIXTURE_MODE" == taildrop-progress ]]; then
          timeout 120s /usr/local/bin/testcontrol taildrop-progress || failure taildrop-progress
          exit 0
        fi
        if [[ "$EASY_FIXTURE_MODE" == taildrop-targets || "$EASY_FIXTURE_MODE" == taildrop-transfer ]]; then
          source /usr/local/bin/taildrop.sh
          if [[ "$EASY_FIXTURE_MODE" == taildrop-targets ]]; then
            taildrop_targets_gate || failure taildrop-targets
          else
            taildrop_transfer_gate || failure taildrop-transfer
          fi
          exit 0
        fi
        if [[ "$EASY_FIXTURE_MODE" == service-traffic ]]; then
          source /usr/local/bin/service-traffic.sh
          service_traffic_gate
          exit 0
        fi
        if [[ "$EASY_FIXTURE_MODE" == connection ]]; then
          setpriv --reuid=nobody --regid=nogroup --clear-groups -- /usr/local/bin/adapter-tests --ignored --exact local_intent_denied --nocapture || failure operator-denied
          # Grant only inside disposable test environment, never from app.
          /usr/bin/tailscale set --operator=nobody >/tmp/operator.log 2>&1 || failure fixture-operator
          setpriv --reuid=nobody --regid=nogroup --clear-groups -- /usr/local/bin/adapter-tests --ignored --exact local_intent_roundtrip --nocapture || failure connection-roundtrip
          exit 0
        fi
        if [[ "$EASY_FIXTURE_MODE" == persistence ]]; then
          # Private state is never mounted out of this disposable container.
          # Compare synthetic stable node identity, not keys or full JSON.
          # The testcontrol stable IDs are synthetic. Extract only the self ID
          # from the minimal status object, whose Self is the only node.
          read_id() {
            /usr/bin/tailscale status --json --peers=false 2>/dev/null |
              grep -m1 -oE "\"ID\":[[:space:]]*\"TESTCTRL[0-9a-f]+\"" 
          }
          before="$(read_id)"
          test -n "$before"
          test -s "$state_a"
          kill "$a"
          wait "$a" || true
          start_a
          for i in $(seq 1 80); do
            if setpriv --reuid=nobody --regid=nogroup --clear-groups -- /usr/local/bin/adapter-tests --ignored --exact enrolled_inventory --nocapture >/tmp/restart.log 2>&1; then
              after="$(read_id)"
              test "$after" = "$before"
              echo "Persistent daemon restart: same synthetic node, Running, peer present, no new up command"
              exit 0
            fi
            sleep 0.25
          done
          failure persistent-restart
        fi
        if [[ "$EASY_FIXTURE_MODE" == desktop-notifications ]]; then
          /usr/bin/tailscale set --operator=nobody >/tmp/notification-operator.log 2>&1 || failure notification-operator
          setpriv --reuid=nobody --regid=nogroup --clear-groups -- mkdir -p /tmp/desktop-home
          setpriv --reuid=nobody --regid=nogroup --clear-groups -- env HOME=/tmp/desktop-home dbus-run-session -- bash /usr/local/bin/gui-notifications.sh || failure desktop-notifications
          exit 0
        fi
        if [[ "$EASY_FIXTURE_MODE" == desktop-benchmark ]]; then
          /usr/bin/tailscale set --operator=nobody >/tmp/benchmark-operator.log 2>&1 || failure benchmark-operator
          setpriv --reuid=nobody --regid=nogroup --clear-groups -- bash /usr/local/bin/desktop-benchmark.sh "$EASY_BENCHMARK_ORDER" || failure desktop-benchmark
          exit 0
        fi
        if [[ "$EASY_FIXTURE_MODE" == desktop-ipn-recovery || "$EASY_FIXTURE_MODE" == desktop-ipn-startup || "$EASY_FIXTURE_MODE" == desktop-ipn-repeat ]]; then
          source /usr/local/bin/ipn-recovery-fixture.sh
          recovery_mode=ipn-recovery
          if [[ "$EASY_FIXTURE_MODE" == desktop-ipn-startup ]]; then recovery_mode=ipn-startup; fi
          if [[ "$EASY_FIXTURE_MODE" == desktop-ipn-repeat ]]; then recovery_mode=ipn-repeat; fi
          ipn_recovery_fixture "$recovery_mode"
          exit 0
        fi
        if [[ "$EASY_FIXTURE_MODE" == desktop-ipn ]]; then
          /usr/bin/tailscale set --operator=nobody >/tmp/ipn-gui-operator.log 2>&1 || failure ipn-gui-operator
          setpriv --reuid=nobody --regid=nogroup --clear-groups -- mkdir -p /tmp/desktop-home
          setpriv --reuid=nobody --regid=nogroup --clear-groups -- env HOME=/tmp/desktop-home bash /usr/local/bin/capture-normal.sh /evidence/06-ipn.png ipn || failure ipn-gui
          exit 0
        fi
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
          run_user /usr/local/bin/desktop-tests --ignored --exact desktop_action_denial_reconciles_running --nocapture || failure desktop-action-denied
          run_user mkdir -p /tmp/desktop-home
          run_user env HOME=/tmp/desktop-home bash /usr/local/bin/capture-normal.sh /evidence/03-denial.png denied || failure desktop-gui-denied
          # Fixture-only permission change; production UI never sets operator.
          /usr/bin/tailscale set --operator=nobody >/tmp/desktop-operator.log 2>&1 || failure desktop-fixture-operator
          run_user /usr/local/bin/desktop-tests --ignored --exact desktop_action_roundtrip_reconciles_actual_daemon --nocapture || failure desktop-action-roundtrip
          run_user env HOME=/tmp/desktop-home bash /usr/local/bin/capture-normal.sh /evidence/04-roundtrip.png roundtrip || failure desktop-gui-roundtrip
          run_user /usr/local/bin/desktop-tests --ignored --exact normal_desktop_reads_actual_devices --nocapture || failure desktop-gui-reconnect
          run_user env HOME=/tmp/desktop-home bash /usr/local/bin/capture-normal.sh /evidence/01-running.png
          kill "$a"
          wait "$a" || true
          run_user /usr/local/bin/desktop-tests --ignored --exact normal_desktop_reports_daemon_unavailable --nocapture
          run_user env HOME=/tmp/desktop-home bash /usr/local/bin/capture-normal.sh /evidence/02-unavailable.png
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
