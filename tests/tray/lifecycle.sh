#!/usr/bin/env bash
# Hosted CI only: no real desktop, no production account, no daemon writes.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
binary="$(realpath "$1")"
pointer_binary="$(realpath "$3")"
test -x "$pointer_binary"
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
start_pointer "$pointer_binary"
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

# Dedicated XDG base; never access the runner user's own preferences.
export XDG_CONFIG_HOME="$out/xdg-config"
mkdir -p "$XDG_CONFIG_HOME/easy-tailscale"
config="$XDG_CONFIG_HOME/easy-tailscale/preferences.conf"
title='EasyTailscale — Desktop settings'
rm -f "$out/item-name"
/usr/bin/python3 "$(dirname "$0")/watcher.py" "$out/item-name" >"$out/settings-watcher.log" 2>&1 &
watcher=$!
for _ in $(seq 1 100); do
  if grep -qx READY "$out/settings-watcher.log"; then break; fi
  kill -0 "$watcher"
  sleep .1
done
grep -qx READY "$out/settings-watcher.log"
"$binary" --desktop-settings >"$out/settings-default.log" 2>&1 &
client=$!
wait_native_surface "$client" "$title"
sleep 4
close_window
wait_exit
test ! -e "$config"
echo 'Fresh desktop preferences: safe defaults and no implicit write PASS'
printf 'version=1\ntheme=dark\nclose_to_tray=true\nnotifications=false\n' >"$config"
cp "$config" "$out/preferences-before.conf"
rm -f "$out/item-name"
"$binary" --desktop-settings >"$out/settings-loaded.log" 2>&1 &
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
busctl --user call "$name" /StatusNotifierItem org.kde.StatusNotifierItem Activate ii 0 0
wait_native_surface "$client" "$title"
kill "$watcher"
wait "$watcher" || true
watcher=""
sleep 5
close_window
wait_exit
cmp "$config" "$out/preferences-before.conf"
echo 'Saved desktop preferences: tray behavior restored without rewriting file PASS'

# Wait for rendered content, not just an xdg_shell node. The cursor is
# outside this crop; the empty compositor background is uniform.
capture_rendered() {
  local image="$1" colors
  for _ in $(seq 1 50); do
    kill -0 "$client" || return 1
    capture_wayland "$image"
    colors="$(convert "$image" -crop 760x460+20+80 +repage -format '%k' info:)"
    if ((colors > 16)); then return 0; fi
    sleep .1
  done
  echo 'Mapped surface did not render visible content' >&2
  return 1
}
assert_dark_sidebar() {
  local mean
  mean="$(convert "$1" -crop 1x1+5+550 +repage -colorspace Gray -format '%[fx:mean]' info:)"
  awk -v mean="$mean" 'BEGIN { exit !(mean < 0.25) }'
}

# Actual pointer-driven save, not a test-only product hook. A fresh settings
# session without a watcher can still edit its preferences.
rm "$config"
click_at() {
  swaymsg -q seat seat0 cursor set "$1" "$2"
  sleep .15
  swaymsg -q seat seat0 cursor press button1
  sleep .15
  swaymsg -q seat seat0 cursor release button1
  swaymsg -q seat seat0 cursor set 790 10
}
"$binary" --desktop-settings >"$out/settings-save.log" 2>&1 &
client=$!
wait_native_surface "$client" "$title"
sleep 2
capture_rendered "$out/settings-initial.png"
# Managed toolbar: 8px padding, fixed 156px toggles, 12px gap,
# then a 184px Save button, vertically centered in a 48px row.
click_at 85 24
click_at 252 24
# Appearance > Dark, at the bottom of the 800x560 fixture sidebar.
click_at 90 503
sleep .3
test ! -e "$config"
capture_rendered "$out/settings-dirty.png"
assert_dark_sidebar "$out/settings-dirty.png"
click_at 435 24
for _ in $(seq 1 100); do
  kill -0 "$client"
  if [[ -f "$config" ]]; then break; fi
  sleep .1
done
printf 'version=1\ntheme=dark\nclose_to_tray=true\nnotifications=true\n' >"$out/preferences-expected.conf"
cmp "$config" "$out/preferences-expected.conf"
test "$(stat -c '%a' "$config")" = 600
sleep 1
capture_rendered "$out/settings-saved.png"
assert_dark_sidebar "$out/settings-saved.png"
close_window
wait_exit
echo 'Native Wayland pointer: explicit Save writes selected preferences with mode 0600 PASS'

# A second launch must use the saved close preference; verify restoring
# a genuine surface by activating the registered item.
rm -f "$out/item-name"
/usr/bin/python3 "$(dirname "$0")/watcher.py" "$out/item-name" >"$out/reopen-watcher.log" 2>&1 &
watcher=$!
for _ in $(seq 1 100); do
  if grep -qx READY "$out/reopen-watcher.log"; then break; fi
  kill -0 "$watcher"
  sleep .1
done
grep -qx READY "$out/reopen-watcher.log"
"$binary" --desktop-settings >"$out/settings-reopen.log" 2>&1 &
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
busctl --user call "$name" /StatusNotifierItem org.kde.StatusNotifierItem Activate ii 0 0
wait_native_surface "$client" "$title"
capture_rendered "$out/settings-reopened.png"
assert_dark_sidebar "$out/settings-reopened.png"
# Explicit Quit while a watcher remains available must exit.
click_at 572 24
wait_exit
cmp "$config" "$out/preferences-expected.conf"
echo 'Saved GUI preferences: dark theme, restart, rendered tray restore and explicit Quit PASS'
