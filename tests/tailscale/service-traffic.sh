#!/usr/bin/env bash
# Sourced exclusively by enrolled-status.sh inside its network-disabled fixture.
# Both daemons and the service are disposable; never target the host network.
service_traffic_gate() {
  local service before after peer_ip local_ip rc
  local -a as_user=(setpriv --reuid=nobody --regid=nogroup --clear-groups --)
  local helper=/usr/local/bin/testcontrol
  local adapter=/usr/local/bin/adapter-tests
  # Run the HTTP service unprivileged. The fixture's B netstack forwards
  # incoming overlay TCP traffic to this fixed loopback port.
  "${as_user[@]}" "$helper" service >/tmp/service.log 2>&1 &
  service=$!
  # Shell EXIT trap needs the current daemon PID even after A restarts.
  trap 'kill "$a" "$b" "$control" "$service" 2>/dev/null || true; wait "$a" "$b" "$control" "$service" 2>/dev/null || true' EXIT
  local ready=false
  for _ in $(seq 1 30); do
    kill -0 "$service" || failure service-exited
    if "${as_user[@]}" "$helper" local-check; then ready=true; break; fi
    sleep 0.2
  done
  [[ "$ready" == true ]] || failure local-service-not-ready
  peer_ip="$(/usr/bin/tailscale --socket=/tmp/b.sock ip -4)"
  local_ip="$(/usr/bin/tailscale ip -4)"
  [[ -n "$peer_ip" && -n "$local_ip" && "$peer_ip" != "$local_ip" ]] || failure service-peer-address

  await_service() {
    local rc
    for _ in $(seq 1 12); do
      if "${as_user[@]}" "$helper" peer-check "$peer_ip"; then return 0; else rc=$?; fi
      [[ "$rc" == 1 ]] || failure service-invalid-response
      sleep 0.25
    done
    return 1
  }
  await_service || failure service-baseline
  echo "Overlay TCP HTTP challenge: baseline PASS"
  # Ensure the application adapter, not a direct CLI up/down, changes A.
  /usr/bin/tailscale set --operator=nobody >/tmp/operator.log 2>&1 || failure service-operator
  "${as_user[@]}" "$adapter" --ignored --exact service_disconnect --nocapture || failure service-disconnect
  "${as_user[@]}" "$helper" local-check || failure service-local-unavailable
  if "${as_user[@]}" "$helper" peer-check "$peer_ip"; then
    failure service-reachable-while-stopped
  else
    rc=$?
    [[ "$rc" == 1 ]] || failure service-invalid-negative
  fi
  echo "Overlay TCP blocked while local daemon Stopped: PASS"
  "${as_user[@]}" "$adapter" --ignored --exact service_reconnect --nocapture || failure service-reconnect
  await_service || failure service-after-reconnect
  echo "Overlay TCP HTTP challenge after adapter reconnect: PASS"
  # Compare only fixed synthetic local identifiers. No state/key artifacts.
  read_service_id() {
    /usr/bin/tailscale status --json --peers=false 2>/dev/null |
      grep -m1 -oE '"ID":[[:space:]]*"TESTCTRL[0-9a-f]+"'
  }
  before="$(read_service_id)"
  [[ -n "$before" && -s "$state_a" ]] || failure service-state
  kill "$a"
  wait "$a" || true
  start_a
  ready=false
  for _ in $(seq 1 80); do
    if "${as_user[@]}" "$adapter" --ignored --exact enrolled_inventory >/tmp/service-restart.log 2>&1; then
      ready=true
      break
    fi
    sleep 0.25
  done
  [[ "$ready" == true ]] || failure service-restart-inventory
  after="$(read_service_id)"
  [[ "$after" == "$before" ]] || failure service-restart-identity
  await_service || failure service-after-restart
  echo "Overlay TCP HTTP challenge after daemon restart, same node: PASS"
  kill "$service"
  wait "$service" || true
  # The trap no longer needs to refer to the function-local variable.
  trap 'kill "$a" "$b" "$control" 2>/dev/null || true; wait "$a" "$b" "$control" 2>/dev/null || true' EXIT
}
