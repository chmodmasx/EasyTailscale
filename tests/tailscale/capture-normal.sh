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
pid=""
cleanup() {
  if [[ -n "$pid" ]]; then
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
  fi
}
trap cleanup EXIT
/usr/local/bin/easy-tailscale-app >/tmp/desktop.log 2>&1 &
pid=$!
window=""
for _ in $(seq 1 100); do
  kill -0 "$pid"
  window="$(xdotool search --onlyvisible --pid "$pid" 2>/dev/null | head -n 1 || true)"
  [[ -n "$window" ]] && break
  sleep 0.1
done
[[ -n "$window" ]]
[[ "$(xdotool getwindowname "$window")" == "EasyTailscale" ]]
# Full observation + minimal fallback each have a five-second bound.
sleep 12
kill -0 "$pid"
import -window "$window" "$output"
test -s "$output"
chmod a+r "$output"
echo "Normal desktop window captured"
