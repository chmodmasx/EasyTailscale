#!/usr/bin/env bash
# Real Wayland rendering and independent fixture operations.
watch_children() {
  local task child
  for task in /proc/"$pid"/task/*/children; do
    [[ -r "$task" ]] || continue
    for child in $(cat "$task" 2>/dev/null || true); do
      if [[ -r "/proc/$child/cmdline" ]] &&
         tr '\0' '\n' <"/proc/$child/cmdline" 2>/dev/null |
           grep -Fxq '/localapi/v0/watch-ipn-bus?mask=2'; then
        printf '%s\n' "$child"
      fi
    done
  done
}
ipn_count() {
  grep -Fxc "IPN_DESKTOP: $1" /tmp/desktop.log || true
}
ipn_wait_width() {
  local relation="$1" initial="$2" found x y width
  for _ in $(seq 1 40); do
    if found="$(find_buttons)"; then
      mapfile -t buttons <<< "$found"
      if [[ -n "$found" && "${#buttons[@]}" == 2 ]]; then
        read -r x y width <<< "${buttons[1]}"
        if [[ "$relation" == smaller && "$width" -lt "$initial" ]] ||
           [[ "$relation" == same && "$width" == "$initial" ]]; then
          return 0
        fi
      fi
    fi
    sleep 0.1
  done
  gui_fail "ipn-render-$relation"
}
gui_ipn_gate() {
  await_daemon Running
  wait_buttons 2
  local x y initial_width watch event_before safety_before
  read -r x y initial_width <<< "${buttons[1]}"
  watch="$(watch_children)"
  [[ "$watch" =~ ^[0-9]+$ ]] || gui_fail ipn-single-observer
  [[ "$(ipn_count event-read)" -gt 0 ]] || gui_fail ipn-no-initial-event
  capture_frame "${output%.png}-initial.png"
  event_before="$(ipn_count event-read)"
  safety_before="$(ipn_count safety-read)"
  /usr/local/bin/adapter-tests --ignored --exact service_disconnect --nocapture || gui_fail ipn-external-stop
  await_daemon Stopped
  ipn_wait_width smaller "$initial_width"
  [[ "$(ipn_count event-read)" -gt "$event_before" ]] || gui_fail ipn-stop-no-event
  [[ "$(ipn_count safety-read)" == "$safety_before" ]] || gui_fail ipn-stop-poll-contaminated
  [[ "$(watch_children)" == "$watch" ]] || gui_fail ipn-stop-watch-replaced
  capture_frame "${output%.png}-stopped.png"
  echo "IPN GUI: external Stopped rendered after event read, no safety poll"
  sleep 1
  event_before="$(ipn_count event-read)"
  safety_before="$(ipn_count safety-read)"
  /usr/local/bin/adapter-tests --ignored --exact service_reconnect --nocapture || gui_fail ipn-external-reconnect
  await_daemon Running
  ipn_wait_width same "$initial_width"
  [[ "$(ipn_count event-read)" -gt "$event_before" ]] || gui_fail ipn-reconnect-no-event
  [[ "$(ipn_count safety-read)" == "$safety_before" ]] || gui_fail ipn-reconnect-poll-contaminated
  [[ "$(watch_children)" == "$watch" ]] || gui_fail ipn-reconnect-watch-replaced
  capture_frame "${output%.png}-reconnected.png"
  echo "IPN GUI: external Running rendered after event read, no safety poll"
  # Normal Wayland close, not SIGTERM.
  swaymsg -q "[pid=$pid]" kill || gui_fail ipn-close-request
  for _ in $(seq 1 80); do
    if ! kill -0 "$pid" 2>/dev/null; then
      wait "$pid" || gui_fail ipn-app-exit
      [[ ! -e "/proc/$watch" ]] || gui_fail ipn-orphaned-observer
      pid=""
      echo "IPN GUI: graceful close reaped original observer"
      return 0
    fi
    sleep 0.1
  done
  gui_fail ipn-close-timeout
}
