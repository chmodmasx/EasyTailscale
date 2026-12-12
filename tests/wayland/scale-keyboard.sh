#!/usr/bin/env bash
# Synthetic preview only. No account, daemon mutation, or host input.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
[[ $# == 3 ]]
mode="$1"
binary="$(realpath "$2")"
mkdir -p "$3"
out="$(realpath "$3")"
source "$(dirname "$0")/session.sh"
client=""
cleanup_client() {
  if [[ -n "$client" ]]; then kill "$client" 2>/dev/null || true; wait "$client" 2>/dev/null || true; client=""; fi
}
trap 'cleanup_client; stop_wayland' EXIT
start_wayland "$out/sway.log"
if [[ "$mode" == keyboard ]]; then
  WAYLAND_DEBUG=client EASYTAILSCALE_SMOKE_THEME=light EASYTAILSCALE_SMOKE_PAGE=devices "$binary" --preview >"$out/keyboard.log" 2>&1 &
  client=$!
  wait_native_surface "$client" 'EasyTailscale — Preview'
  sleep .5
  capture_wayland "$out/keyboard-before.png"
  if zbarimg --quiet --raw "$out/keyboard-before.png" >/dev/null 2>&1; then exit 1; fi
  # Keep a single virtual keyboard alive across keymap delivery, focus,
  # Tab traversal and activation. Creating/destroying a device per key
  # may remove the headless seat's keyboard before the client sees it.
  swaymsg '[title="^EasyTailscale — Preview$"] focus' >"$out/focus.json"
  swaymsg -t get_tree -r | jq -e 'any(.. | objects; .name? == "EasyTailscale — Preview" and .focused == true)' >/dev/null
  wtype -s 700 -k Tab -s 350 -k Tab -s 350 -k Return -s 1500 >"$out/wtype.log" 2>&1 &
  keyboard_pid=$!
  sleep 1.65
  capture_wayland "$out/keyboard-focus.png"
  wait "$keyboard_pid"
  capture_wayland "$out/keyboard-after.png"
  grep -Eq 'wl_keyboard[@#][0-9]+\.enter\(' "$out/keyboard.log" || { echo 'INFRA_INVALID: no keyboard enter delivered'; exit 1; }
  grep -Eq 'wl_keyboard[@#][0-9]+\.key\(' "$out/keyboard.log" || { echo 'INFRA_INVALID: no keyboard key events delivered'; exit 1; }
  [[ "$(zbarimg --quiet --raw "$out/keyboard-after.png" 2>/dev/null || true)" == "https://example.invalid/easy-tailscale-smoke" ]] || { echo 'FAIL: keyboard events delivered but QR not reached'; exit 1; }
  echo 'Keyboard-only native navigation to readable QR: PASS'
  exit 0
fi
case "$mode" in
  1) width=800; height=560 ;;
  1.25) width=1000; height=700 ;;
  1.5) width=1200; height=840 ;;
  2) width=1600; height=1120 ;;
  *) exit 2 ;;
esac
swaymsg output HEADLESS-1 mode "${width}x${height}" >/dev/null
swaymsg output HEADLESS-1 scale "$mode" >/dev/null
swaymsg -t get_outputs -r >"$out/output.json"
jq -e --argjson scale "$mode" --argjson w "$width" --argjson h "$height" 'any(.[]; .name == "HEADLESS-1" and .active and .scale == $scale and .current_mode.width == $w and .current_mode.height == $h and .rect.width == 800 and .rect.height == 560)' "$out/output.json" >/dev/null
for theme in light dark; do
  for page in devices qr; do
    EASYTAILSCALE_SMOKE_THEME="$theme" EASYTAILSCALE_SMOKE_PAGE="$page" "$binary" --preview >"$out/$page-$theme.log" 2>&1 &
    client=$!
    wait_native_surface "$client" 'EasyTailscale — Preview'
    sleep .7
    image="$out/$page-$theme.png"
    grim -s "$mode" -o HEADLESS-1 "$image"
    [[ "$(identify -format '%wx%h' "$image")" == "${width}x${height}" ]]
    colors="$(identify -format '%k' "$image")"
    [[ "$colors" -gt 16 ]]
    if [[ "$page" == qr ]]; then
      [[ "$(zbarimg --quiet --raw "$image")" == "https://example.invalid/easy-tailscale-smoke" ]]
    fi
    cleanup_client
    echo "Scale $mode $theme $page: PASS"
  done
done
