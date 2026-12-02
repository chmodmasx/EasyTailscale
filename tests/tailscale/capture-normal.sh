#!/usr/bin/env bash
# Executed as nobody in the isolated fixture. No preview or injected report.
set -euo pipefail
export HOME=/tmp/desktop-home
mkdir -p "$HOME"
export XDG_RUNTIME_DIR="$HOME/runtime"
mkdir -m 700 -p "$XDG_RUNTIME_DIR"
unset ICED_BACKEND
export XDG_SESSION_TYPE=x11
unset WAYLAND_DISPLAY EASYTAILSCALE_SMOKE_THEME EASYTAILSCALE_SMOKE_PAGE
output="$1"
action_mode="${2:-}"
case "$action_mode" in ""|denied|roundtrip|initial) ;; *) exit 2 ;; esac
pid=""
cleanup() {
  if [[ -n "$pid" ]]; then
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
  fi
}
trap cleanup EXIT
startup_failure() {
  echo "Normal desktop startup failed: $1" >&2
  # This is a disposable synthetic fixture. Restrict output to known
  # library names and error categories, never raw daemon output.
  grep -oE "lib[A-Za-z0-9_+.-]+\\.so(\\.[0-9]+)*" /tmp/desktop.log | sort -u || true
  for category in "not found" "could not be loaded" "NoAvailableBackend" "panic" "permission denied" "X11" "Xkb" "Xcursor" "XInput" "font" "event loop" "display"; do
    printf "%s: %s\n" "$category" "$(grep -icF "$category" /tmp/desktop.log || true)"
  done
  exit 1
}
for library in libX11.so.6 libX11-xcb.so.1 libxcb.so.1 libXcursor.so.1 libXi.so.6 libXrandr.so.2 libxkbcommon.so.0 libxkbcommon-x11.so.0; do
  if ! ldconfig -p | grep -F "$library" >/dev/null; then
    echo "Missing runtime library: $library" >&2
    exit 1
  fi
done
test -r /usr/local/bin/easy-tailscale-app
test -x /usr/local/bin/easy-tailscale-app
ldd /usr/local/bin/easy-tailscale-app > /tmp/desktop-ldd.log
if grep -F "not found" /tmp/desktop-ldd.log; then
  exit 1
fi
/usr/local/bin/easy-tailscale-app >/tmp/desktop.log 2>&1 &
pid=$!
window=""
for _ in $(seq 1 100); do
  kill -0 "$pid" 2>/dev/null || startup_failure process-exited
  window="$(xdotool search --onlyvisible --pid "$pid" 2>/dev/null | head -n 1 || true)"
  [[ -n "$window" ]] && break
  sleep 0.1
done
[[ -n "$window" ]] || startup_failure no-window
[[ "$(xdotool getwindowname "$window")" == "EasyTailscale" ]] || startup_failure unexpected-window-title
# Full observation + minimal fallback each have a five-second bound.
sleep 12
kill -0 "$pid" 2>/dev/null || startup_failure process-exited-after-window
import -window "$window" "$output"
test -s "$output"
chmod a+r "$output"
echo "Normal desktop window captured"
if [[ -n "$action_mode" ]]; then
  source /usr/local/bin/gui-actions.sh
fi
