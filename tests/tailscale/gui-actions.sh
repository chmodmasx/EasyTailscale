#!/usr/bin/env bash
# Sourced only by capture-normal.sh in the network-isolated synthetic fixture.
# Native Wayland pointer events via the private Sway seat; no production hooks.
# The 800x560 light-theme geometry and blue button locator are test contracts.
# A changed visual layout fails explicitly instead of blindly clicking.
gui_fail() {
  echo "GUI_ACTION_FAIL: $1" >&2
  capture_frame "${output%.png}-failure.png" || true
  exit 1
}
capture_frame() {
  kill -0 "$pid" || return 1
  capture_wayland "$1" || return 1
  test -s "$1" || return 1
  chmod a+r "$1"
}
mouse_click() {
  swaymsg -q seat seat0 cursor set "$1" "$2"
  sleep 0.1
  swaymsg -q seat seat0 cursor press button1
  sleep 0.1
  swaymsg -q seat seat0 cursor release button1
  swaymsg -q seat seat0 cursor set 790 10
}
frame="$HOME/action-frame.png"
find_buttons() {
  capture_frame "$frame" || return 1
  [[ "$(identify -format '%wx%h' "$frame")" == 800x560 ]] || return 1
  # Match the actual Iced light-theme primary button fill in the content pane.
  # Large connected components only; text holes and the background are ignored.
  convert "$frame" -crop 600x560+200+0 +repage -alpha off \
    -transparent '#2463d5' -alpha extract -negate \
    -define connected-components:verbose=true -connected-components 4 null: |
    awk 'NR>1 {
      split($2,b,/[x+]/);
      if (b[1]>=40 && b[1]<400 && b[2]>=22 && b[2]<=40 && $4>=500)
        printf "%d %d %d\n", 200+b[3]+int(b[1]/2), b[4]+int(b[2]/2), b[1];
    }' | sort -k2,2n -k1,1n
}
wait_buttons() {
  local expected="$1" found
  for _ in $(seq 1 40); do
    if found="$(find_buttons)"; then
      mapfile -t buttons <<< "$found"
      if [[ -n "$found" && "${#buttons[@]}" == "$expected" ]]; then
        return 0
      fi
    fi
    sleep 0.25
  done
  gui_fail "button-layout-$expected"
}
click_button() {
  local x y width
  read -r x y width <<< "${buttons[$1]}"
  mouse_click "$x" "$y"
}
daemon_state() {
  timeout 5s /usr/bin/tailscale status --json --peers=false 2>/dev/null |
    grep -oE '"BackendState":[[:space:]]*"(NoState|NeedsLogin|NeedsMachineAuth|Stopped|Starting|Running)"' |
    grep -oE '(NoState|NeedsLogin|NeedsMachineAuth|Stopped|Starting|Running)'
}
await_daemon() {
  local expected="$1"
  for _ in $(seq 1 60); do
    [[ "$(daemon_state || true)" == "$expected" ]] && return 0
    sleep 0.25
  done
  gui_fail "daemon-not-$expected"
}
assert_unchanged_running() {
  for _ in $(seq 1 8); do
    [[ "$(daemon_state || true)" == Running ]] || gui_fail unexpected-mutation
    sleep 0.25
  done
}
open_confirmation() {
  local expected="$1" attempt found ax ay aw bx by bw
  # A five-second automatic observation can remove the action button
  # between capturing a frame and delivering a click. Retry only the
  # non-mutating proposal, never the final Confirm click.
  for attempt in 1 2 3; do
    [[ "$(daemon_state || true)" == "$expected" ]] || gui_fail proposal-state-changed
    wait_buttons 2
    read -r ax ay aw <<< "${buttons[0]}"
    read -r bx by bw <<< "${buttons[1]}"
    [[ "$ay" -lt "$by" ]] || gui_fail proposal-idle-layout
    click_button 1
    for _ in $(seq 1 20); do
      if found="$(find_buttons)"; then
        mapfile -t buttons <<< "$found"
        if [[ -n "$found" && "${#buttons[@]}" == 3 ]]; then
          read -r ax ay aw <<< "${buttons[1]}"
          read -r bx by bw <<< "${buttons[2]}"
          [[ "$ax" -lt "$bx" && "$ay" -eq "$by" ]] || gui_fail confirmation-row
          [[ "$(daemon_state || true)" == "$expected" ]] || gui_fail proposal-mutated
          return 0
        fi
      fi
      sleep 0.25
    done
    echo "GUI proposal not rendered: attempt $attempt"
  done
  gui_fail confirmation-not-rendered
}
if [[ "$action_mode" == benchmark ]]; then return 0; fi
# Select the explicit Light theme in the fixed sidebar, then move the pointer
# away from the buttons so hover styling does not affect their detection.
mouse_click 60 466
if [[ "$action_mode" == ipn-recovery || "$action_mode" == ipn-startup || "$action_mode" == ipn-repeat ]]; then
  source /usr/local/bin/gui-ipn.sh
  source /usr/local/bin/gui-ipn-recovery.sh
  if [[ "$action_mode" == ipn-startup ]]; then
    gui_ipn_startup_gate
  elif [[ "$action_mode" == ipn-repeat ]]; then
    gui_ipn_repeat_gate
  else
    gui_ipn_recovery_gate
  fi
  return 0
fi
if [[ "$action_mode" == ipn ]]; then
  source /usr/local/bin/gui-ipn.sh
  gui_ipn_gate
  return 0
fi
if [[ "$action_mode" == initial ]]; then
  await_daemon NeedsLogin
  /usr/local/bin/adapter-tests --ignored --exact initial_no_pending_challenge --nocapture || gui_fail initial-already-pending
  wait_buttons 3
  click_button 1
  # Initial idle and confirmation both have three buttons. Wait for the
  # actual confirmation row, not just the component count.
  confirmation=false
  for _ in $(seq 1 20); do
    wait_buttons 3
    read -r ax ay aw <<< "${buttons[1]}"
    read -r bx by bw <<< "${buttons[2]}"
    if [[ "$ax" -lt "$bx" && "$ay" -eq "$by" ]]; then
      confirmation=true
      break
    fi
    sleep 0.25
  done
  [[ "$confirmation" == true ]] || gui_fail initial-confirmation-row
  capture_frame "${output%.png}-confirm.png"
  click_button 1
  wait_buttons 3
  /usr/local/bin/adapter-tests --ignored --exact initial_no_pending_challenge --nocapture || gui_fail initial-cancel-mutated
  capture_frame "${output%.png}-cancel.png"
  # Wait for the vertical idle layout after cancel, then propose again.
  idle=false
  for _ in $(seq 1 20); do
    wait_buttons 3
    read -r ax ay aw <<< "${buttons[1]}"
    read -r bx by bw <<< "${buttons[2]}"
    if [[ "$ay" -lt "$by" ]]; then
      idle=true
      break
    fi
    sleep 0.25
  done
  [[ "$idle" == true ]] || gui_fail initial-cancel-layout
  click_button 1
  confirmation=false
  for _ in $(seq 1 20); do
    wait_buttons 3
    read -r ax ay aw <<< "${buttons[1]}"
    read -r bx by bw <<< "${buttons[2]}"
    if [[ "$ax" -lt "$bx" && "$ay" -eq "$by" ]]; then
      confirmation=true
      break
    fi
    sleep 0.25
  done
  [[ "$confirmation" == true ]] || gui_fail initial-confirmation-row
  click_button 2
  # Only the GUI initiates this authorization. The independent adapter
  # verifies an actual challenge, rejecting the local provider.
  challenge=false
  for _ in $(seq 1 60); do
    if /usr/local/bin/adapter-tests --ignored --exact pending_custom_provider_rejected --nocapture >/tmp/gui-pending-result.log 2>&1; then
      challenge=true
      break
    fi
    sleep 0.25
  done
  [[ "$challenge" == true ]] || gui_fail initial-no-challenge
  wait_buttons 1
  # Allow the bounded lookup to finish; no provider payload is captured.
  sleep 2
  wait_buttons 1
  capture_frame "${output%.png}-provider-rejected.png"
  click_button 0
  wait_buttons 3
  await_daemon NeedsLogin
  capture_frame "${output%.png}-returned.png"
  echo "GUI initial sign-in: cancel preserved state, consent generated actual unsupported-provider challenge, returned to devices"
  return 0
fi
await_daemon Running
wait_buttons 2
read -r initial_x initial_y initial_width <<< "${buttons[1]}"
open_confirmation Running
capture_frame "${output%.png}-confirm.png"
assert_unchanged_running
click_button 1
wait_buttons 2
assert_unchanged_running
capture_frame "${output%.png}-cancel.png"
echo "GUI cancellation: no daemon mutation"

open_confirmation Running
click_button 2
if [[ "$action_mode" == denied ]]; then
  # A denied request must return to the action view with explanatory text
  # above the button, not just leave the confirmation open.
  wait_buttons 2
  read -r result_x result_y result_width <<< "${buttons[1]}"
  [[ "$result_y" -gt "$initial_y" && "$result_width" == "$initial_width" ]] ||
    gui_fail missing-denial-result
  assert_unchanged_running
  capture_frame "${output%.png}-denied.png"
  echo "GUI confirmation without operator: daemon remains Running"
else
  await_daemon Stopped
  # No Refresh click: require the completed action's fresh observation to
  # change the rendered control. A stale Running control is not sufficient.
  changed=false
  for _ in $(seq 1 40); do
    wait_buttons 2
    read -r result_x result_y result_width <<< "${buttons[1]}"
    if [[ "$result_width" -lt "$initial_width" ]]; then changed=true; break; fi
    sleep 0.25
  done
  [[ "$changed" == true ]] || gui_fail missing-automatic-enable-action
  capture_frame "${output%.png}-stopped.png"
  open_confirmation Stopped
  click_button 2
  await_daemon Running
  changed=false
  for _ in $(seq 1 40); do
    wait_buttons 2
    read -r result_x result_y result_width <<< "${buttons[1]}"
    if [[ "$result_width" == "$initial_width" ]]; then changed=true; break; fi
    sleep 0.25
  done
  [[ "$changed" == true ]] || gui_fail missing-automatic-disconnect-action
  capture_frame "${output%.png}-reconnected.png"
  echo "GUI confirmation: actual daemon Stopped then Running, UI reconciled without Refresh"

  # External operations use the typed adapter from a different process,
  # not an injected UI message or a click on the Refresh control.
  /usr/local/bin/adapter-tests --ignored --exact service_disconnect --nocapture || gui_fail external-stop
  await_daemon Stopped
  changed=false
  for _ in $(seq 1 60); do
    if found="$(find_buttons)"; then
      mapfile -t buttons <<< "$found"
      if [[ "${#buttons[@]}" == 2 ]]; then
        read -r result_x result_y result_width <<< "${buttons[1]}"
        if [[ "$result_width" -lt "$initial_width" ]]; then changed=true; break; fi
      fi
    fi
    sleep 0.25
  done
  [[ "$changed" == true ]] || gui_fail missing-external-stop-observation
  capture_frame "${output%.png}-external-stopped.png"
  /usr/local/bin/adapter-tests --ignored --exact service_reconnect --nocapture || gui_fail external-reconnect
  await_daemon Running
  changed=false
  for _ in $(seq 1 60); do
    if found="$(find_buttons)"; then
      mapfile -t buttons <<< "$found"
      if [[ "${#buttons[@]}" == 2 ]]; then
        read -r result_x result_y result_width <<< "${buttons[1]}"
        if [[ "$result_width" == "$initial_width" ]]; then changed=true; break; fi
      fi
    fi
    sleep 0.25
  done
  [[ "$changed" == true ]] || gui_fail missing-external-reconnect-observation
  capture_frame "${output%.png}-external-reconnected.png"
  echo "External adapter stop/reconnect observed by native Wayland desktop without Refresh: PASS"
fi
