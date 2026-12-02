#!/usr/bin/env bash
# Test-only private Wayland compositor, shared by preview and live fixture.
# No display socket inherited from the host, no XWayland, no hardware GPU.
start_wayland() {
  local log="$1" socket
  [[ "$(id -u)" != 0 ]] || { echo "Compositor must be unprivileged" >&2; return 1; }
  unset DISPLAY WAYLAND_DISPLAY SWAYSOCK
  export XDG_SESSION_TYPE=wayland
  export WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 WLR_HEADLESS_OUTPUTS=1
  runtime="$(mktemp -d)"
  chmod 700 "$runtime"
  export XDG_RUNTIME_DIR="$runtime"
  cat > "$runtime/sway.conf" <<'CONF'
xwayland disable
output HEADLESS-1 mode 800x560
output HEADLESS-1 scale 1
default_border none
default_floating_border none
gaps inner 0
gaps outer 0
seat seat0 fallback true
for_window [title="^EasyTailscale"] fullscreen enable
CONF
  sway --unsupported-gpu -c "$runtime/sway.conf" >"$log" 2>&1 &
  compositor=$!
  for _ in $(seq 1 100); do
    kill -0 "$compositor" || { echo "INFRA_INVALID: headless compositor exited" >&2; return 1; }
    for socket in "$runtime"/wayland-*; do
      if [[ -S "$socket" ]]; then export WAYLAND_DISPLAY="${socket##*/}"; break; fi
    done
    for socket in "$runtime"/sway-ipc.*.sock; do
      if [[ -S "$socket" ]]; then export SWAYSOCK="$socket"; break; fi
    done
    if [[ -n "${WAYLAND_DISPLAY:-}" && -n "${SWAYSOCK:-}" ]] &&
       swaymsg -t get_outputs -r | jq -e 'any(.[]; .name == "HEADLESS-1" and .active and .rect.width == 800 and .rect.height == 560)' >/dev/null; then
      echo "Native Wayland compositor readiness: PASS"
      return 0
    fi
    sleep 0.1
  done
  echo "INFRA_INVALID: headless Wayland output not ready" >&2
  return 1
}
stop_wayland() {
  if [[ -n "${pointer:-}" ]]; then kill "$pointer" 2>/dev/null || true; wait "$pointer" 2>/dev/null || true; fi
  if [[ -n "${compositor:-}" ]]; then kill "$compositor" 2>/dev/null || true; wait "$compositor" 2>/dev/null || true; fi
  if [[ -n "${runtime:-}" ]]; then rm -rf "$runtime"; fi
}
wait_native_surface() {
  local pid="$1" title="$2"
  for _ in $(seq 1 100); do
    kill -0 "$pid" || return 1
    if swaymsg -t get_tree -r | jq -e --arg title "$title" '
      any(.. | objects; .name? == $title and .shell? == "xdg_shell" and
          .rect.width? == 800 and .rect.height? == 560 and .fullscreen_mode? == 1)' >/dev/null; then
      return 0
    fi
    sleep 0.1
  done
  return 1
}
capture_wayland() {
  grim -o HEADLESS-1 "$1" && test -s "$1" &&
    [[ "$(identify -format "%wx%h" "$1")" == 800x560 ]]
}
start_pointer() {
  local binary="$1"
  "$binary" >"$runtime/pointer.log" 2>&1 &
  pointer=$!
  for _ in $(seq 1 50); do
    kill -0 "$pointer" || return 1
    if grep -qx READY "$runtime/pointer.log"; then return 0; fi
    sleep 0.1
  done
  echo "INFRA_INVALID: virtual Wayland pointer not ready" >&2
  return 1
}
