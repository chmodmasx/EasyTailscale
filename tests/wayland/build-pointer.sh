#!/usr/bin/env bash
# Reuse the protocol XML from the exact Cargo-resolved crate; no new source download.
set -euo pipefail
output="$(realpath -m "$1")"
registry="${CARGO_HOME:-$HOME/.cargo}/registry/src"
mapfile -t protocols < <(find "$registry" -path '*/wayland-protocols-wlr-0.3.12/wlr-protocols/unstable/wlr-virtual-pointer-unstable-v1.xml' -type f)
[[ "${#protocols[@]}" == 1 ]] || { echo "Expected one pinned virtual-pointer protocol source" >&2; exit 1; }
temp="$(mktemp -d)"
trap 'rm -rf "$temp"' EXIT
wayland-scanner client-header "${protocols[0]}" "$temp/virtual-pointer-client.h"
wayland-scanner private-code "${protocols[0]}" "$temp/virtual-pointer.c"
cc -std=c11 -Wall -Wextra -Werror -I"$temp" $(pkg-config --cflags wayland-client) \
  tests/wayland/virtual-pointer.c "$temp/virtual-pointer.c" \
  $(pkg-config --libs wayland-client) -o "$output"
chmod 0755 "$output"
