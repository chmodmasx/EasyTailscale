#!/usr/bin/env bash
# Only in the enrolled, network-isolated fixture. Each trial has a new GUI
# and compositor, but the same daemons, binary and runner.
set -euo pipefail
source /usr/local/bin/wayland-session.sh
unset ICED_BACKEND EASYTAILSCALE_SMOKE_THEME EASYTAILSCALE_SMOKE_PAGE
export EASYTAILSCALE_LAB_METRICS=1

clock_ns() { python3 -c 'import time; print(time.monotonic_ns())'; }

trial() (
  local mode="$1" number="$2"
  export HOME="/tmp/bench-home-$number"
  mkdir -p "$HOME"
  local output="/evidence/benchmark-$number-$mode.png"
  local action_mode=benchmark
  local pid="" compositor="" pointer="" runtime=""
  cleanup() {
    if [[ -n "$pid" ]]; then kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; fi
    stop_wayland
  }
  trap cleanup EXIT
  start_wayland "$HOME/sway.log"
  start_pointer /usr/local/bin/fixture-pointer
  local -a args=()
  if [[ "$mode" == ipn ]]; then args=(--experimental-ipn); fi
  /usr/local/bin/easy-tailscale-app "${args[@]}" >/tmp/desktop.log 2>&1 &
  pid=$!
  wait_native_surface "$pid" EasyTailscale
  sleep 12
  source /usr/local/bin/gui-actions.sh
  source /usr/local/bin/gui-ipn.sh
  mouse_click 60 466
  await_daemon Running
  wait_buttons 2
  local x y initial_width found width
  read -r x y initial_width <<< "${buttons[1]}"
  if [[ "$mode" == ipn ]]; then
    [[ "$(ipn_count watch-ready)" -ge 1 ]] || gui_fail benchmark-no-watch
  fi
  capture_frame "$output"
  python3 /usr/local/bin/benchmark-sample.py "$pid" "${output%.png}-idle.json" /tmp/desktop.log "$mode"

  # Time from the external request to the first matching real rendered
  # frame after the adapter independently confirms the backend state.
  local start confirmed observed stop_total stop_after run_total run_after
  transition() {
    local test="$1" relation="$2"
    start="$(clock_ns)"
    /usr/local/bin/adapter-tests --ignored --exact "$test" --nocapture
    confirmed="$(clock_ns)"
    for _ in $(seq 1 100); do
      if found="$(find_buttons)"; then
        mapfile -t buttons <<< "$found"
        if [[ -n "$found" && "${#buttons[@]}" == 2 ]]; then
          read -r x y width <<< "${buttons[1]}"
          if [[ "$relation" == smaller && "$width" -lt "$initial_width" ]] ||
             [[ "$relation" == same && "$width" == "$initial_width" ]]; then
            observed="$(clock_ns)"
            return 0
          fi
        fi
      fi
      sleep 0.1
    done
    gui_fail benchmark-transition-not-rendered
  }
  transition service_disconnect smaller
  stop_total=$((observed - start))
  stop_after=$((observed - confirmed))
  capture_frame "${output%.png}-stopped.png"
  sleep 2
  transition service_reconnect same
  run_total=$((observed - start))
  run_after=$((observed - confirmed))
  capture_frame "${output%.png}-running.png"
  local close_start close_end watch
  watch="$(watch_children)"
  close_start="$(clock_ns)"
  swaymsg -q "[pid=$pid]" kill
  for _ in $(seq 1 100); do
    if ! kill -0 "$pid" 2>/dev/null; then
      wait "$pid"
      pid=""
      break
    fi
    sleep 0.1
  done
  [[ -z "$pid" ]] || gui_fail benchmark-close-timeout
  close_end="$(clock_ns)"
  for child in $watch; do [[ ! -e "/proc/$child" ]] || gui_fail benchmark-orphan; done
  printf '{"mode":"%s","trial":%s,"stop_request_to_frame_ns":%s,"stop_confirmed_to_frame_ns":%s,"run_request_to_frame_ns":%s,"run_confirmed_to_frame_ns":%s,"close_ns":%s}\n' \
    "$mode" "$number" "$stop_total" "$stop_after" "$run_total" "$run_after" "$((close_end - close_start))" \
    > "${output%.png}-latency.json"
  chmod a+r "${output%.png}-latency.json"
  echo "BENCHMARK: trial $number $mode complete"
)
trial polling 1
trial ipn 2
trial ipn 3
trial polling 4
echo "BENCHMARK: both paired comparisons complete"
