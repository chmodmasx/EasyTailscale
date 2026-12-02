#!/usr/bin/env bash
# Test-only compositor compatibility, not a full desktop-session test.
set -euo pipefail
[[ "$(id -u)" != 0 ]]
mode="$1"
binary="$(realpath "$2")"
mkdir -p "$3"
output="$(realpath "$3")"
verifier="$(dirname "$(realpath "$0")")/verify-frame.py"
runtime="$(mktemp -d)"
chmod 700 "$runtime"
export XDG_RUNTIME_DIR="$runtime"
export XDG_CONFIG_HOME="$runtime/config" XDG_CACHE_HOME="$runtime/cache"
mkdir -p "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET SWAYSOCK
export XDG_SESSION_TYPE=wayland LIBGL_ALWAYS_SOFTWARE=1
export WAYLAND_DISPLAY=easy-compositor
client=""
compositor=""
cleanup_client() {
  if [[ -n "$client" ]]; then kill "$client" 2>/dev/null || true; wait "$client" 2>/dev/null || true; client=""; fi
}
cleanup() {
  cleanup_client
  if [[ -n "$compositor" ]]; then kill "$compositor" 2>/dev/null || true; wait "$compositor" 2>/dev/null || true; fi
  rm -rf "$runtime"
}
trap cleanup EXIT
case "$mode" in
  kwin)
    export XDG_CURRENT_DESKTOP=KDE
    kwin_wayland --version >"$output/version.txt"
    kwin_wayland --virtual --width 1280 --height 800 --socket "$WAYLAND_DISPLAY" --no-lockscreen >"$output/compositor.log" 2>&1 &
    ;;
  mutter)
    export XDG_CURRENT_DESKTOP=GNOME
    mutter --version >"$output/version.txt"
    mutter --wayland --no-x11 --sm-disable --headless --virtual-monitor 1280x800 --wayland-display "$WAYLAND_DISPLAY" >"$output/compositor.log" 2>&1 &
    ;;
  *) exit 2 ;;
esac
compositor=$!
ready=false
for _ in $(seq 1 150); do
  kill -0 "$compositor" || { echo "INFRA_INVALID: $mode compositor exited" >&2; exit 1; }
  if [[ -S "$runtime/$WAYLAND_DISPLAY" ]] &&
      timeout 2s wayland-info >"$output/globals.txt" 2>"$output/globals-error.log" &&
      grep -q "'xdg_wm_base'" "$output/globals.txt" &&
      grep -q "'wl_output'" "$output/globals.txt"; then
    ready=true
    break
  fi
  sleep 0.1
done
[[ "$ready" == true ]] || { echo "INFRA_INVALID: $mode native display not ready" >&2; exit 1; }
echo "$mode private Wayland monitor ready"
for theme in light dark; do
  for page in devices qr; do
    log="$output/$page-$theme.log"
    # Protocol traces contain synthetic preview data only, never live status or auth URLs.
    WAYLAND_DEBUG=client EASYTAILSCALE_SMOKE_THEME="$theme" EASYTAILSCALE_SMOKE_PAGE="$page" \
      "$binary" --preview >"$log" 2>&1 &
    client=$!
    frame=false
    for _ in $(seq 1 150); do
      kill -0 "$compositor" "$client" || { echo "FAIL: process exited ($mode $page $theme)" >&2; exit 1; }
      if python3 "$verifier" "$log"; then frame=true; break; fi
      sleep 0.1
    done
    [[ "$frame" == true ]] || { echo "FAIL: no native rendered frame ($mode $page $theme)" >&2; exit 1; }
    sleep 0.5
    kill -0 "$compositor" "$client"
    cleanup_client
    echo "$mode $page $theme native preview: PASS"
  done
done
