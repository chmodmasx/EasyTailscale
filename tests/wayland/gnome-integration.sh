#!/usr/bin/env bash
# Disposable hosted CI only. Actual GNOME Shell, no extensions or fake server.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
[[ "$(id -u)" != 0 && $# == 3 ]]
binary="$(realpath "$1")"
probe="$(realpath "$2")"
test -x "$binary"
test -x "$probe"
mkdir -p "$3"
out="$(realpath "$3")"
verifier="$(dirname "$(realpath "$0")")/verify-frame.py"
test ! -S /run/tailscale/tailscaled.sock
if systemctl is-active --quiet tailscaled.service; then
  echo 'INFRA_INVALID: unexpected daemon' >&2
  exit 1
fi
runtime="$(mktemp -d)"
chmod 700 "$runtime"
export XDG_RUNTIME_DIR="$runtime"
export HOME="$runtime/home" XDG_CONFIG_HOME="$runtime/config" XDG_CACHE_HOME="$runtime/cache" XDG_DATA_HOME="$runtime/data" XDG_STATE_HOME="$runtime/state"
mkdir -p "$HOME" "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME" "$XDG_DATA_HOME" "$XDG_STATE_HOME"
unset DISPLAY WAYLAND_SOCKET WAYLAND_DISPLAY QT_QPA_PLATFORM
export XDG_SESSION_TYPE=wayland XDG_CURRENT_DESKTOP=GNOME GNOME_SHELL_SESSION_MODE=user
export LIBGL_ALWAYS_SOFTWARE=1 GSETTINGS_BACKEND=memory
export WAYLAND_DISPLAY=easy-gnome
client=""
shell=""
cleanup() {
  for pid in "$client" "$shell"; do
    if [[ -n "$pid" ]]; then kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; fi
  done
  rm -rf "$runtime"
}
trap cleanup EXIT
dpkg-query -W gnome-shell mutter-common >"$out/versions.txt"
dbus-update-activation-environment HOME XDG_RUNTIME_DIR XDG_CONFIG_HOME XDG_CACHE_HOME XDG_DATA_HOME XDG_STATE_HOME XDG_SESSION_TYPE XDG_CURRENT_DESKTOP GNOME_SHELL_SESSION_MODE LIBGL_ALWAYS_SOFTWARE GSETTINGS_BACKEND WAYLAND_DISPLAY
gnome-shell --headless --wayland --no-x11 --virtual-monitor 1280x800 --wayland-display "$WAYLAND_DISPLAY" >"$out/gnome-shell.log" 2>&1 &
shell=$!
ready=false
for _ in $(seq 1 150); do
  kill -0 "$shell"
  if [[ -S "$runtime/$WAYLAND_DISPLAY" ]] && timeout 2s wayland-info >"$out/globals.txt" 2>/dev/null && grep -q "'xdg_wm_base'" "$out/globals.txt" && grep -q "'wl_output'" "$out/globals.txt" && busctl --user --timeout=2s call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus NameHasOwner s org.gnome.Shell | grep -Fxq 'b true'; then
    ready=true
    break
  fi
  sleep .2
done
[[ "$ready" == true ]] || { echo 'INFRA_INVALID: GNOME Shell native display not ready' >&2; tail -n 40 "$out/gnome-shell.log" >&2; exit 1; }
echo 'Actual GNOME Shell Wayland ready: PASS'
# The notification proxy belongs to GNOME Shell, and is started via its
# installed session service on this private bus, not a substitute daemon.
busctl --user --timeout=10s call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus StartServiceByName su org.gnome.Shell.Notifications 0 >"$out/notification-start.txt"
busctl --user --timeout=3s call org.freedesktop.Notifications /org/freedesktop/Notifications org.freedesktop.Notifications GetServerInformation >"$out/notification-server.txt"
EASYTAILSCALE_TEST_NATIVE_NOTIFICATION=1 EASYTAILSCALE_TEST_NO_TRAY=1 "$probe" --ignored --exact native_server_accepts_notice --nocapture | tee "$out/native-notification.txt"
echo 'GNOME without a tray host: real notification transport accepted: PASS'
# A saved preference must not require a tray host to show a native window.
mkdir -p "$XDG_CONFIG_HOME/easy-tailscale"
config="$XDG_CONFIG_HOME/easy-tailscale/preferences.conf"
printf 'version=1\ntheme=dark\nclose_to_tray=true\nnotifications=false\n' >"$config"
cp "$config" "$out/preferences-before.conf"
trace="$out/managed-wayland.log"
WAYLAND_DEBUG=client "$binary" --desktop-settings >"$trace" 2>&1 &
client=$!
ready=false
for _ in $(seq 1 100); do
  kill -0 "$shell" "$client"
  if python3 "$verifier" "$trace" 'EasyTailscale — Desktop settings'; then ready=true; break; fi
  sleep .2
done
[[ "$ready" == true ]]
cmp "$config" "$out/preferences-before.conf"
echo 'GNOME without a tray host: managed application rendered native frame: PASS'
