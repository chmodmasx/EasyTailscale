#!/usr/bin/env bash
# Real KDE components on a disposable hosted runner, not a full login session.
# No real tailnet, no mock watcher, no inherited display or user preferences.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
[[ "$(id -u)" != 0 && $# == 2 ]]
binary="$(realpath "$1")"
test -x "$binary"
mkdir -p "$2"
out="$(realpath "$2")"
verifier="$(dirname "$(realpath "$0")")/verify-frame.py"
test ! -S /run/tailscale/tailscaled.sock
if systemctl is-active --quiet tailscaled.service; then
  echo 'INFRA_INVALID: unexpected daemon on desktop runner' >&2
  exit 1
fi
runtime="$(mktemp -d)"
chmod 700 "$runtime"
export XDG_RUNTIME_DIR="$runtime"
export HOME="$runtime/home" XDG_CONFIG_HOME="$runtime/config" XDG_CACHE_HOME="$runtime/cache" XDG_DATA_HOME="$runtime/data" XDG_STATE_HOME="$runtime/state"
mkdir -p "$HOME" "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME" "$XDG_DATA_HOME" "$XDG_STATE_HOME"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET SWAYSOCK QT_QPA_PLATFORM
export XDG_SESSION_TYPE=wayland XDG_CURRENT_DESKTOP=KDE KDE_FULL_SESSION=true KDE_SESSION_VERSION=6 XDG_MENU_PREFIX=plasma- LIBGL_ALWAYS_SOFTWARE=1
export WAYLAND_DISPLAY=easy-plasma
client=""
compositor=""
shell=""
kded=""
pipewire_pid=""
wireplumber_pid=""
cleanup() {
  for pid in "$client" "$shell" "$kded" "$wireplumber_pid" "$pipewire_pid" "$compositor"; do
    if [[ -n "$pid" ]]; then kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; fi
  done
  rm -rf "$runtime"
}
trap cleanup EXIT
kwin_wayland --version >"$out/kwin-version.txt"
kwin_wayland --virtual --width 1280 --height 800 --socket "$WAYLAND_DISPLAY" --no-lockscreen >"$out/kwin.log" 2>&1 &
compositor=$!
ready=false
for _ in $(seq 1 150); do
  kill -0 "$compositor"
  if [[ -S "$runtime/$WAYLAND_DISPLAY" ]] && timeout 2s wayland-info >"$out/globals.txt" 2>/dev/null && grep -q "'xdg_wm_base'" "$out/globals.txt"; then ready=true; break; fi
  sleep .1
done
[[ "$ready" == true ]] || { echo 'INFRA_INVALID: KWin display not ready' >&2; exit 1; }
# plasmashell constructs a Qt GUI application even for --version.
# Select the Wayland client platform only after KWin provides its socket.
export QT_QPA_PLATFORM=wayland
# dbus-run-session predates the isolated HOME/display exports. Update only
# its activation environment, never the runner systemd user manager.
dbus-update-activation-environment HOME XDG_RUNTIME_DIR XDG_CONFIG_HOME XDG_CACHE_HOME XDG_DATA_HOME XDG_STATE_HOME XDG_SESSION_TYPE XDG_CURRENT_DESKTOP KDE_FULL_SESSION KDE_SESSION_VERSION XDG_MENU_PREFIX WAYLAND_DISPLAY QT_QPA_PLATFORM LIBGL_ALWAYS_SOFTWARE
# Require the real ActivityManager before Plasma loads its desktop. This
# also separates activation failures from tray/notification assertions.
busctl --user --timeout=15s call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus StartServiceByName su org.kde.ActivityManager 0 >"$out/activity-start.txt"
busctl --user --timeout=3s call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus NameHasOwner s org.kde.ActivityManager | tee "$out/activity-owner.txt" | grep -Fxq "b true"
echo "Actual Plasma ActivityManager ready: PASS"
plasmashell --version >"$out/plasma-version.txt"
grep -Eq '6\.[0-9]+' "$out/plasma-version.txt"
if [[ "${EASYTAILSCALE_TEST_VISUAL:-0}" == 1 ]]; then
  pipewire >"$out/pipewire.log" 2>&1 &
  pipewire_pid=$!
  for _ in $(seq 1 50); do
    kill -0 "$pipewire_pid"
    [[ -S "$XDG_RUNTIME_DIR/pipewire-0" ]] && break
    sleep .1
  done
  test -S "$XDG_RUNTIME_DIR/pipewire-0"
  wireplumber >"$out/wireplumber.log" 2>&1 &
  wireplumber_pid=$!
fi
kded6 >"$out/kded.log" 2>&1 &
kded=$!
plasmashell --no-respawn >"$out/plasmashell.log" 2>&1 &
shell=$!
watcher=org.kde.StatusNotifierWatcher
watcher_path=/StatusNotifierWatcher
host_ready=false
for _ in $(seq 1 100); do
  kill -0 "$compositor" "$shell"
  if busctl --user --timeout=2s get-property "$watcher" "$watcher_path" "$watcher" IsStatusNotifierHostRegistered 2>/dev/null | grep -Fxq 'b true'; then host_ready=true; break; fi
  sleep .5
done
[[ "$host_ready" == true ]] || {
  echo "INFRA_INVALID: Plasma SNI host not ready" >&2
  busctl --user --timeout=3s list >"$out/session-services.txt" 2>&1 || true
  tail -n 40 "$out/plasmashell.log" "$out/kded.log" >&2
  exit 1
}
busctl --user --timeout=3s call org.freedesktop.Notifications /org/freedesktop/Notifications org.freedesktop.Notifications GetServerInformation >"$out/notification-server.txt"
echo 'Actual Plasma SNI host and notification server available: PASS'
probe="${EASYTAILSCALE_NATIVE_NOTIFICATION_PROBE:?missing native notification test}"
test -x "$probe"
if [[ "${EASYTAILSCALE_TEST_VISUAL:-0}" == 1 ]]; then
  # Use KDE's own screenshot client; no permission-policy overrides.
  timeout --kill-after=2s 20s spectacle -b -n -f -o "$out/notification-before.png" >"$out/spectacle-before.log" 2>&1 || {
    echo 'INFRA_INVALID: Spectacle before capture failed' >&2
    cat "$out/spectacle-before.log" >&2
    exit 1
  }
  test -s "$out/notification-before.png"
fi
EASYTAILSCALE_TEST_NATIVE_NOTIFICATION=1 "$probe" --ignored --exact native_server_accepts_notice --nocapture | tee "$out/native-notification.txt"
if [[ "${EASYTAILSCALE_TEST_VISUAL:-0}" == 1 ]]; then
  sleep 0.4
  timeout --kill-after=2s 20s spectacle -b -n -f -o "$out/notification-after.png" >"$out/spectacle-after.log" 2>&1 || {
    echo 'INFRA_INVALID: Spectacle after capture failed' >&2
    cat "$out/spectacle-after.log" >&2
    exit 1
  }
  test -s "$out/notification-after.png"
  identify -format '%wx%h\n' "$out/notification-before.png" "$out/notification-after.png" >"$out/notification-dimensions.txt"
  test "$(sort -u "$out/notification-dimensions.txt" | wc -l)" = 1
  if cmp -s "$out/notification-before.png" "$out/notification-after.png"; then
    echo 'FAIL: no changed screenshot evidence' >&2
    exit 1
  fi
  echo 'Native KDE notification screenshots retained; visual inspection required'
fi
mkdir -p "$XDG_CONFIG_HOME/easy-tailscale"
config="$XDG_CONFIG_HOME/easy-tailscale/preferences.conf"
printf 'version=1\ntheme=dark\nclose_to_tray=true\nnotifications=false\n' >"$config"
cp "$config" "$out/preferences-before.conf"
title='EasyTailscale — Desktop settings'
trace="$out/managed-wayland.log"
WAYLAND_DEBUG=client "$binary" --desktop-settings >"$trace" 2>&1 &
client=$!
wait_frame() {
  local log="$1"
  for _ in $(seq 1 100); do
    kill -0 "$client" "$compositor" "$shell" || return 1
    if python3 "$verifier" "$log" "$title"; then return 0; fi
    sleep .2
  done
  return 1
}
wait_frame "$trace"
# Read only the exact item exported by this process on the real KDE watcher.
find_item() {
  /usr/bin/python3 - "$client" <<'PY'
import dbus, sys
bus = dbus.SessionBus()
daemon = dbus.Interface(bus.get_object("org.freedesktop.DBus", "/org/freedesktop/DBus"), "org.freedesktop.DBus")
watcher = dbus.Interface(bus.get_object("org.kde.StatusNotifierWatcher", "/StatusNotifierWatcher"), "org.freedesktop.DBus.Properties")
for entry in watcher.Get("org.kde.StatusNotifierWatcher", "RegisteredStatusNotifierItems", timeout=2):
    service, _, suffix = str(entry).partition("/")
    path = "/" + suffix if suffix else "/StatusNotifierItem"
    try:
        if int(daemon.GetConnectionUnixProcessID(service, timeout=2)) != int(sys.argv[1]):
            continue
        props = dbus.Interface(bus.get_object(service, path), "org.freedesktop.DBus.Properties")
        if props.Get("org.kde.StatusNotifierItem", "Id", timeout=2) == "easy-tailscale":
            print(service, path)
            sys.exit(0)
    except dbus.DBusException:
        continue
sys.exit(1)
PY
}
item=""
for _ in $(seq 1 30); do
  kill -0 "$client"
  if item="$(find_item)"; then break; fi
  sleep .2
done
read -r service item_path <<< "$item"
[[ "$service" =~ ^:[0-9]+\.[0-9]+$ && "$item_path" == /StatusNotifierItem ]]
busctl --user --timeout=2s get-property "$service" "$item_path" org.kde.StatusNotifierItem IconName | grep -Fx 's "network-vpn"'
echo 'Installed application rendered natively and registered with actual Plasma tray: PASS'
# Ask only this isolated KWin to close this exact fixture window.
# No desktop input injection, no script installation or user configuration.
cat >"$runtime/close.js" <<'JS'
for (const window of workspace.windowList()) {
    if (window.caption === "EasyTailscale — Desktop settings") {
        window.closeWindow();
    }
}
JS
script_result="$(busctl --user --timeout=3s call org.kde.KWin /Scripting org.kde.kwin.Scripting loadScript ss "$runtime/close.js" easytailscale-fixture-close)"
[[ "$script_result" =~ ^i\ ([0-9]+)$ ]]
script_id="${BASH_REMATCH[1]}"
sleep 2
# Capture only post-close protocol events. The close request is a real
# compositor xdg_toplevel.close and the old surface must be destroyed.
offset="$(wc -l < "$trace")"
busctl --user --timeout=3s call org.kde.KWin "/Scripting/Script$script_id" org.kde.kwin.Script run
for _ in $(seq 1 100); do
  kill -0 "$client"
  tail -n "+$((offset+1))" "$trace" >"$out/closed-wayland.log"
  if grep -Eq 'xdg_toplevel[@#][0-9]+\.close\(' "$out/closed-wayland.log" && grep -Eq 'xdg_toplevel[@#][0-9]+\.destroy\(' "$out/closed-wayland.log"; then break; fi
  sleep .2
done
grep -Eq 'xdg_toplevel[@#][0-9]+\.close\(' "$out/closed-wayland.log"
grep -Eq 'xdg_toplevel[@#][0-9]+\.destroy\(' "$out/closed-wayland.log"
kill -0 "$client"
[[ "$(find_item)" == "$item" ]]
echo 'Real KWin close destroys surface and retains registered tray process: PASS'
offset="$(wc -l < "$trace")"
busctl --user --timeout=3s call "$service" "$item_path" org.kde.StatusNotifierItem Activate ii 0 0
for _ in $(seq 1 100); do
  kill -0 "$client" "$compositor" "$shell"
  tail -n "+$((offset+1))" "$trace" >"$out/restored-wayland.log"
  if python3 "$verifier" "$out/restored-wayland.log" "$title"; then break; fi
  sleep .2
done
python3 "$verifier" "$out/restored-wayland.log" "$title"
cmp "$config" "$out/preferences-before.conf"
echo 'Actual Plasma host registration and SNI activation restore new native frame: PASS'
