#!/usr/bin/env bash
# Native Wayland client on a nested Weston compositor. Xvfb is only its host
# display/capture mechanism, not the application's windowing backend.
set -euo pipefail
binary="$(realpath "$1")"
output="$(realpath "$2")"
mkdir -p "$output"
runtime="$(mktemp -d)"
chmod 700 "$runtime"
export XDG_RUNTIME_DIR="$runtime"
export WAYLAND_DISPLAY=easy-smoke
export XDG_SESSION_TYPE=wayland
compositor=""
client=""
cleanup_client() {
  if [[ -n "$client" ]]; then
    kill "$client" 2>/dev/null || true
    wait "$client" 2>/dev/null || true
    client=""
  fi
}
cleanup() {
  cleanup_client
  if [[ -n "$compositor" ]]; then
    kill "$compositor" 2>/dev/null || true
    wait "$compositor" 2>/dev/null || true
  fi
  rm -rf "$runtime"
}
trap cleanup EXIT
weston --backend=x11-backend.so --use-pixman --shell=kiosk-shell.so \
  --socket="$WAYLAND_DISPLAY" --width=1100 --height=720 --no-config \
  --log="$output/weston.log" &
compositor=$!
for _ in $(seq 1 100); do
  kill -0 "$compositor"
  [[ -S "$runtime/$WAYLAND_DISPLAY" ]] && break
  sleep 0.1
done
[[ -S "$runtime/$WAYLAND_DISPLAY" ]]
failed=0
for theme in light dark; do
  for page in devices qr; do
    log="$output/$page-$theme-wayland.log"
    env -u DISPLAY WAYLAND_DEBUG=client EASYTAILSCALE_SMOKE_THEME="$theme" \
      EASYTAILSCALE_SMOKE_PAGE="$page" "$binary" --preview >"$log" 2>&1 &
    client=$!
    ready=false
    for _ in $(seq 1 100); do
      kill -0 "$client"
      if grep -q 'xdg_surface.*ack_configure' "$log" &&
         grep -q 'wl_surface.*attach' "$log"; then
        ready=true
        break
      fi
      sleep 0.1
    done
    if [[ "$ready" != true ]]; then
      echo "Wayland client did not configure and attach a surface" >&2
      exit 1
    fi
    sleep 1
    image="$output/$page-$theme-wayland.png"
    import -window root "$image"
    echo "Native Wayland surface captured: $page-$theme"
    if [[ "$page" == qr ]]; then
      if decoded="$(zbarimg --quiet --raw "$image")" &&
         [[ "$decoded" == "https://example.invalid/easy-tailscale-smoke" ]]; then
        echo "Wayland QR $theme: PASS"
      else
        echo "Wayland QR $theme: FAIL" >&2
        failed=1
      fi
    fi
    cleanup_client
  done
done
exit "$failed"
