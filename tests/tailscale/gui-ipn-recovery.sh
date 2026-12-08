#!/usr/bin/env bash
# Nobody-owned native Wayland session; root fixture owns the daemon lifecycle.
gui_ipn_recovery_cycle() {
  local suffix="${1:-}" marker_dir="/tmp/ipn-recovery-supervisor${1:-}"
  local prefix="${output%.png}${1:-}"
  await_daemon Running
  wait_buttons 2
  local x y initial_width refresh_width old_watch new_watch found width
  local event_before safety_before safety_failed_before unavailable_before ready_before
  local offline=false recovered=false
  read -r x y initial_width <<< "${buttons[1]}"
  read -r x y refresh_width <<< "${buttons[0]}"
  old_watch="$(watch_children)"
  [[ "$old_watch" =~ ^[0-9]+$ ]] || gui_fail recovery-single-initial-watch
  [[ "$(ipn_count event-read)" -gt 0 ]] || gui_fail recovery-initial-event
  safety_before="$(ipn_count safety-read)"
  safety_failed_before="$(ipn_count safety-unavailable)"
  unavailable_before="$(ipn_count status-unavailable)"
  ready_before="$(ipn_count watch-ready)"
  capture_frame "$prefix-before.png"
  echo "IPN_RECOVERY: ready-to-stop$suffix"

  # The root supervisor independently confirms actual daemon exit.
  # Never run an unbounded CLI query against the absent daemon here.
  for _ in $(seq 1 150); do
    kill -0 "$pid" || gui_fail recovery-app-exited-offline
    if [[ -f "$marker_dir/stopped" ]] &&
       [[ ! -e "/proc/$old_watch" ]] &&
       [[ "$(ipn_count status-unavailable)" -gt "$unavailable_before" ]] &&
       [[ "$(ipn_count safety-read)" -gt "$safety_before" ]] &&
       [[ "$(ipn_count safety-unavailable)" -gt "$safety_failed_before" ]] &&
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
  if [[ "$offline" != true ]]; then
    [[ -f "$marker_dir/stopped" ]] || gui_fail recovery-daemon-not-stopped
    [[ ! -e "/proc/$old_watch" ]] || gui_fail recovery-old-watch-present
    [[ "$(ipn_count status-unavailable)" -gt "$unavailable_before" ]] || gui_fail recovery-no-failed-read
    [[ "$(ipn_count safety-read)" -gt "$safety_before" ]] || gui_fail recovery-no-fallback-read
    [[ "$(ipn_count safety-unavailable)" -gt "$safety_failed_before" ]] || gui_fail recovery-no-failed-fallback
    gui_fail recovery-fallback-not-rendered
  fi
  capture_frame "$prefix-unavailable.png"
  event_before="$(ipn_count event-read)"
  echo "IPN_RECOVERY: unavailable-and-fallback$suffix"

  # The same application PID remains alive. Require a different actual
  # CLI observer, a new event read and the original Running geometry.
  for _ in $(seq 1 140); do
    kill -0 "$pid" || gui_fail recovery-app-exited
    new_watch="$(watch_children)"
    if [[ "$new_watch" =~ ^[0-9]+$ && "$new_watch" != "$old_watch" ]] &&
       [[ ! -e "/proc/$old_watch" ]] &&
       [[ "$(ipn_count event-read)" -gt "$event_before" ]] &&
       [[ "$(ipn_count watch-ready)" -gt "$ready_before" ]] &&
       [[ -f "$marker_dir/verified" ]] &&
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
  capture_frame "$prefix-recovered.png"
  echo "IPN_RECOVERY: new-observer-running$suffix"
}

gui_ipn_recovery_gate() {
  gui_ipn_recovery_cycle
  # Give the coalescing interval time to settle after the initial new event.
  sleep 1
  gui_ipn_gate
}

gui_ipn_repeat_gate() {
  local cycle
  for cycle in 1 2 3; do
    gui_ipn_recovery_cycle "-$cycle"
    # A full successful recovery precedes every subsequent loss.
    # The final roundtrip is intentionally reserved for the third cycle.
    sleep 1
  done
  gui_ipn_gate
}

# Different from a running GUI losing its daemon: no watch has ever been
# established for this GUI PID. Root has already reaped daemon A.
gui_ipn_startup_gate() {
  local found x y refresh_width width watch
  local offline=false recovered=false event_before
  [[ -f /tmp/ipn-recovery-supervisor/stopped ]] || gui_fail startup-daemon-not-stopped
  for _ in $(seq 1 150); do
    kill -0 "$pid" || gui_fail startup-app-exited-offline
    [[ "$(ipn_count watch-ready)" == 0 ]] || gui_fail startup-unexpected-watch
    if [[ "$(ipn_count status-unavailable)" -gt 0 ]] &&
       [[ "$(ipn_count safety-unavailable)" -gt 0 ]] &&
       [[ -z "$(watch_children)" ]] &&
       found="$(find_buttons)"; then
      mapfile -t buttons <<< "$found"
      if [[ -n "$found" && "${#buttons[@]}" == 1 ]]; then
        read -r x y refresh_width <<< "${buttons[0]}"
        offline=true
        break
      fi
    fi
    sleep 0.2
  done
  [[ "$offline" == true ]] || gui_fail startup-no-offline-render
  capture_frame "${output%.png}-unavailable.png"
  event_before="$(ipn_count event-read)"
  echo "IPN_RECOVERY: unavailable-and-fallback"

  # Keep the original GUI process; no Refresh clicks or new sign-in.
  for _ in $(seq 1 160); do
    kill -0 "$pid" || gui_fail startup-app-exited
    watch="$(watch_children)"
    if [[ "$watch" =~ ^[0-9]+$ ]] &&
       [[ "$(ipn_count watch-ready)" -gt 0 ]] &&
       [[ "$(ipn_count event-read)" -gt "$event_before" ]] &&
       [[ -f /tmp/ipn-recovery-supervisor/verified ]] &&
       found="$(find_buttons)"; then
      mapfile -t buttons <<< "$found"
      if [[ -n "$found" && "${#buttons[@]}" == 2 ]]; then
        read -r x y width <<< "${buttons[0]}"
        if [[ "$width" == "$refresh_width" ]]; then
          recovered=true
          break
        fi
      fi
    fi
    sleep 0.25
  done
  [[ "$recovered" == true ]] || gui_fail startup-no-observer
  capture_frame "${output%.png}-recovered.png"
  echo "IPN_RECOVERY: new-observer-running"
  sleep 1
  gui_ipn_gate
}
