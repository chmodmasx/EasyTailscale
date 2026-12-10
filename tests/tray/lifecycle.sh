#!/usr/bin/env bash
# Hosted CI only: no real desktop, no production account, no daemon writes.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
binary="$(realpath "$1")"
mkdir -p "$2"
out="$(realpath "$2")"
source "$(dirname "$0")/../wayland/session.sh"
client=""
watcher=""
cleanup() {
  for pid in "$client" "$watcher"; do
    if [[ -n "$pid" ]]; then kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; fi
  done
  stop_wayland
}
trap cleanup EXIT
start_wayland "$out/sway.log"
title='EasyTailscale — Tray experiment'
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
"$binary" --experimental-tray >"$out/no-host.log" 2>&1 &
client=$!
wait_native_surface "$client" "$title"
sleep 4
close_window
wait_exit
echo 'No host: close exits PASS'

/usr/bin/python3 "$(dirname "$0")/watcher.py" "$out/item-name" >"$out/watcher.log" 2>&1 &
watcher=$!
for _ in $(seq 1 100); do
  if grep -qx READY "$out/watcher.log"; then break; fi
  kill -0 "$watcher"
  sleep .1
done
grep -qx READY "$out/watcher.log"
"$binary" --experimental-tray >"$out/with-host.log" 2>&1 &
client=$!
wait_native_surface "$client" "$title"
for _ in $(seq 1 100); do
  if [[ -s "$out/item-name" ]]; then break; fi
  kill -0 "$client"
  sleep .1
done
name="$(cat "$out/item-name")"
[[ "$name" =~ ^:[0-9]+\.[0-9]+$ ]]
sleep 2
close_window
wait_hidden
echo 'Registered host: close removes surface but retains process PASS'
busctl --user call "$name" /StatusNotifierItem org.kde.StatusNotifierItem Activate ii 0 0
wait_native_surface "$client" "$title"
echo 'SNI click: new native surface PASS'
close_window
wait_hidden
kill "$watcher"
wait "$watcher" || true
watcher=""
wait_native_surface "$client" "$title"
echo 'Watcher loss: restores surface PASS'
close_window
wait_exit
echo 'After watcher loss: close exits PASS'
