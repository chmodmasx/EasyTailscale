#!/usr/bin/env bash
# Only called by the enrolled network-none fixture as its non-root user.
set -euo pipefail
[[ "$(id -un)" == nobody ]]
source /usr/local/bin/wayland-session.sh
work="$(mktemp -d)"
client=""
watcher=""
notifier=""
stage=setup
cleanup() {
  local rc=$?
  if ((rc)); then
    printf 'Notification fixture failed: %s (exit %s)\n' "$stage" "$rc" >&2
    for log in disabled enabled sway watcher; do
      [[ -f "$work/$log.log" ]] || continue
      # Fixed categories only; do not dump raw daemon or authorization data.
      for marker in "Usage: easy-tailscale-app" "Unable to start" "panic" "event loop" "Wayland" "not found" "Permission denied"; do
        printf '%s: %s = %s\n' "$log" "$marker" "$(grep -icF "$marker" "$work/$log.log" || true)" >&2
      done
    done
  fi
  for pid in "$client" "$watcher" "$notifier"; do
    if [[ -n "$pid" ]]; then kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; fi
  done
  stop_wayland
  if [[ -f "$work/notice.log" ]]; then
    grep -E '^(READY|NOTICE (Running|Stopped|NeedsLogin|NeedsApproval)|INVALID)$' "$work/notice.log" || true
  fi
  rm -rf "$work"
}
trap cleanup EXIT
test -x /usr/local/bin/easy-tailscale-app
ldd /usr/local/bin/easy-tailscale-app >"$work/ldd.log"
if grep -F 'not found' "$work/ldd.log"; then exit 1; fi
start_wayland "$work/sway.log"
title='EasyTailscale — Tray experiment'
wait_ready() {
  local pid="$1" log="$2"
  for _ in $(seq 1 100); do
    kill -0 "$pid"
    if grep -qx READY "$log"; then return 0; fi
    sleep .1
  done
  return 1
}
await_daemon() {
  for _ in $(seq 1 80); do
    if /usr/bin/tailscale status --json --peers=false 2>/dev/null |
      jq -e --arg expected "$1" '.BackendState == $expected' >/dev/null; then
      return 0
    fi
    sleep .25
  done
  return 1
}
visible() {
  swaymsg -t get_tree -r | jq -e --arg title "$title" 'any(.. | objects; .name? == $title and .shell? == "xdg_shell")' >/dev/null
}
wait_hidden() {
  for _ in $(seq 1 100); do
    kill -0 "$client" || return 1
    if ! visible; then return 0; fi
    sleep .1
  done
  return 1
}
wait_exit() {
  for _ in $(seq 1 100); do
    if ! kill -0 "$client" 2>/dev/null; then
      wait "$client"
      client=""
      return 0
    fi
    sleep .1
  done
  return 1
}
close_window() {
  swaymsg "[title=\"^$title$\"] kill" >/dev/null
}
assert_no_notice() {
  [[ "$(cat "$work/notice.log")" == READY ]]
}
disconnect() {
  /usr/local/bin/adapter-tests --ignored --exact service_disconnect --nocapture
  await_daemon Stopped
}
reconnect() {
  /usr/local/bin/adapter-tests --ignored --exact service_reconnect --nocapture
  await_daemon Running
}
stage=notification-server
/usr/bin/python3 /usr/local/bin/notifications.py >"$work/notice.log" 2>&1 &
notifier=$!
wait_ready "$notifier" "$work/notice.log"
await_daemon Running
stage=disabled-startup
/usr/local/bin/easy-tailscale-app --experimental-tray >"$work/disabled.log" 2>&1 &
client=$!
wait_native_surface "$client" "$title"
sleep 6
stage=disabled-transitions
disconnect
sleep 7
assert_no_notice
reconnect
sleep 7
assert_no_notice
close_window
wait_exit
echo 'Notifications disabled: real daemon transitions are silent PASS'

stage=watcher-startup
/usr/bin/python3 /usr/local/bin/notification-watcher.py "$work/item-name" >"$work/watcher.log" 2>&1 &
watcher=$!
wait_ready "$watcher" "$work/watcher.log"
stage=enabled-startup
/usr/local/bin/easy-tailscale-app --experimental-tray-notifications >"$work/enabled.log" 2>&1 &
client=$!
wait_native_surface "$client" "$title"
for _ in $(seq 1 100); do
  if [[ -s "$work/item-name" ]]; then break; fi
  kill -0 "$client"
  sleep .1
done
name="$(cat "$work/item-name")"
[[ "$name" =~ ^:[0-9]+\.[0-9]+$ ]]
sleep 6
assert_no_notice
stage=hidden-notification
close_window
wait_hidden
disconnect
for _ in $(seq 1 100); do
  kill -0 "$client"
  kill -0 "$notifier"
  if grep -qx 'NOTICE Stopped' "$work/notice.log"; then break; fi
  sleep .1
done
grep -qx 'NOTICE Stopped' "$work/notice.log"
sleep 7
[[ "$(cat "$work/notice.log")" == $'READY\nNOTICE Stopped' ]]
if visible; then exit 1; fi
echo 'Notifications enabled: actual Stopped delivered while hidden, no duplicates PASS'
stage=restore-and-exit
reconnect
busctl --user call "$name" /StatusNotifierItem org.kde.StatusNotifierItem Activate ii 0 0
wait_native_surface "$client" "$title"
capture_wayland /evidence/notification-restored.png
chmod a+r /evidence/notification-restored.png
kill "$watcher"
wait "$watcher" || true
watcher=""
sleep 5
close_window
wait_exit
await_daemon Running
echo 'Notifications: UI exit leaves real daemon Running PASS'
