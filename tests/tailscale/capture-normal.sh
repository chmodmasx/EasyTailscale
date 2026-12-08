#!/usr/bin/env bash
# Executed as nobody in the isolated fixture. Native Wayland, no preview.
set -euo pipefail
export HOME=/tmp/desktop-home
mkdir -p "$HOME"
unset ICED_BACKEND EASYTAILSCALE_SMOKE_THEME EASYTAILSCALE_SMOKE_PAGE
source /usr/local/bin/wayland-session.sh
output="$1"
action_mode="${2:-}"
case "$action_mode" in ""|denied|roundtrip|initial|ipn|ipn-recovery|ipn-startup|ipn-repeat) ;; *) exit 2 ;; esac
pid=""
cleanup() {
  if [[ -n "$pid" ]]; then kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; fi
  stop_wayland
}
trap cleanup EXIT
# Let the recovery supervisor request cleanup as the same unprivileged UID.
if [[ "$action_mode" == ipn-recovery || "$action_mode" == ipn-startup || "$action_mode" == ipn-repeat ]]; then trap 'exit 143' TERM; fi
test -r /usr/local/bin/easy-tailscale-app
test -x /usr/local/bin/easy-tailscale-app
ldd /usr/local/bin/easy-tailscale-app > /tmp/desktop-ldd.log
if grep -F "not found" /tmp/desktop-ldd.log; then exit 1; fi
start_wayland /tmp/desktop-sway.log
if [[ -n "$action_mode" ]]; then start_pointer /usr/local/bin/fixture-pointer; fi
if [[ "$action_mode" == ipn || "$action_mode" == ipn-recovery || "$action_mode" == ipn-startup || "$action_mode" == ipn-repeat ]]; then
  /usr/local/bin/easy-tailscale-app --experimental-ipn >/tmp/desktop.log 2>&1 &
else
  /usr/local/bin/easy-tailscale-app >/tmp/desktop.log 2>&1 &
fi
pid=$!
if ! wait_native_surface "$pid" "EasyTailscale"; then
  echo "Normal Wayland desktop failed to map native surface" >&2
  for marker in "panic" "event loop" "Wayland" "display" "permission denied" "not found"; do
    printf '%s: %s\n' "$marker" "$(grep -icF "$marker" /tmp/desktop.log || true)"
  done
  exit 1
fi
sleep 12
kill -0 "$pid"
capture_wayland "$output"
chmod a+r "$output"
echo "Normal native Wayland surface captured"
if [[ -n "$action_mode" ]]; then source /usr/local/bin/gui-actions.sh; fi
