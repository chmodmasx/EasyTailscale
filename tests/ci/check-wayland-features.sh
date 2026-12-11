#!/usr/bin/env bash
set -euo pipefail
feature="$1"
case "$feature" in desktop|gpu|experimental-tray) ;; *) exit 2 ;; esac
cargo +1.88.0 tree --locked -p easy-tailscale-app --features "$feature" \
  --target x86_64-unknown-linux-gnu -e features >"$2"
grep -F 'winit feature "wayland"' "$2" >/dev/null
if grep -E '(iced(_winit|_renderer|_tiny_skia|_wgpu)?|winit|softbuffer) feature "x11"' "$2"; then
  echo "Unexpected X11 window or presentation feature" >&2
  exit 1
fi
if grep -Eq '(^|[[:space:]])(x11-dl|x11rb|x11rb-protocol|tiny-xlib|clipboard_x11|as-raw-xcb-connection) v[0-9]' "$2"; then
  echo "Unexpected X11 client dependency in active Linux graph" >&2
  exit 1
fi
echo "Native Wayland feature graph ($feature): PASS"
