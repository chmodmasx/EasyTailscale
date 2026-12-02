#!/usr/bin/env bash
# Native Wayland only: no X server, GPU or inherited host display.
set -euo pipefail
binary="$(realpath "$1")"
mkdir -p "$2"
output="$(realpath "$2")"
source "$(dirname "$0")/../wayland/session.sh"
client=""
cleanup_client() {
  if [[ -n "$client" ]]; then kill "$client" 2>/dev/null || true; wait "$client" 2>/dev/null || true; client=""; fi
}
cleanup() { cleanup_client; stop_wayland; }
trap cleanup EXIT
start_wayland "$output/sway.log"
for theme in light dark; do
  for page in devices qr; do
    EASYTAILSCALE_SMOKE_THEME="$theme" EASYTAILSCALE_SMOKE_PAGE="$page" \
      "$binary" --preview >"$output/$page-$theme.log" 2>&1 &
    client=$!
    wait_native_surface "$client" "EasyTailscale — Preview"
    sleep 1
    image="$output/$page-$theme-wayland.png"
    capture_wayland "$image"
    echo "Native Wayland surface captured: $page-$theme"
    if [[ "$page" == qr ]]; then
      decoded="$(zbarimg --quiet --raw "$image")"
      [[ "$decoded" == "https://example.invalid/easy-tailscale-smoke" ]]
      echo "Wayland QR $theme: PASS"
    fi
    cleanup_client
  done
done
