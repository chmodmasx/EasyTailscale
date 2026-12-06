#!/usr/bin/env bash
# Nobody-owned native Wayland session; root fixture owns the daemon lifecycle.
gui_ipn_recovery_gate() {
  await_daemon Running
  wait_buttons 2
  local x y initial_width refresh_width old_watch new_watch found width
  local event_before safety_before offline=false recovered=false
  read -r x y initial_width <<< "${buttons[1]}"
  read -r x y refresh_width <<< "${buttons[0]}"
  old_watch="$(watch_children)"
  [[ "$old_watch" =~ ^[0-9]+$ ]] || gui_fail recovery-single-initial-watch
  [[ "$(ipn_count event-read)" -gt 0 ]] || gui_fail recovery-initial-event
  safety_before="$(ipn_count safety-read)"
  capture_frame "${output%.png}-before.png"
  echo "IPN_RECOVERY: ready-to-stop"

  # A missing action button alone is insufficient: require an enabled
  # Refresh, daemon unavailable, old observer gone and actual fallback tick.
  for _ in $(seq 1 100); do
    if [[ ! -e "/proc/$old_watch" ]] &&
       ! /usr/bin/tailscale status --json --peers=false >/dev/null 2>&1 &&
       [[ "$(ipn_count safety-read)" -gt "$safety_before" ]] &&
       found="$(find_buttons)"; then
      mapfile -t buttons <<< "$found"
      if [[ -n "$found" && "${#buttons[@]}" == 1 ]]; then
        read -r x y width <<< "${buttons[0]}"
        if [[ "$width" == "$refresh_width" ]]; then
          offline=true
          break
        fi
      fi
    fi
    sleep 0.2
  done
  [[ "$offline" == true ]] || gui_fail recovery-fallback-not-rendered
  capture_frame "${output%.png}-unavailable.png"
  event_before="$(ipn_count event-read)"
  echo "IPN_RECOVERY: unavailable-and-fallback"

  # The same application PID remains alive. Require a different actual
  # CLI observer, a new event read and the original Running geometry.
  for _ in $(seq 1 140); do
    kill -0 "$pid" || gui_fail recovery-app-exited
    new_watch="$(watch_children)"
    if [[ "$new_watch" =~ ^[0-9]+$ && "$new_watch" != "$old_watch" ]] &&
       [[ ! -e "/proc/$old_watch" ]] &&
       [[ "$(ipn_count event-read)" -gt "$event_before" ]] &&
       [[ "$(daemon_state || true)" == Running ]] &&
       found="$(find_buttons)"; then
      mapfile -t buttons <<< "$found"
      if [[ -n "$found" && "${#buttons[@]}" == 2 ]]; then
        read -r x y width <<< "${buttons[1]}"
        if [[ "$width" == "$initial_width" ]]; then
          recovered=true
          break
        fi
      fi
    fi
    sleep 0.25
  done
  [[ "$recovered" == true ]] || gui_fail recovery-no-new-observer
  capture_frame "${output%.png}-recovered.png"
  echo "IPN_RECOVERY: new-observer-running"
  # Reuse the existing proven event-only roundtrip and close oracle.
  # Give the coalescing interval time to settle after the initial new event.
  sleep 1
  gui_ipn_gate
}
