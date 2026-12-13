#!/usr/bin/env bash
# Actual desktop portal backends, disposable hosted runner and private bus.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
[[ "$(id -u)" != 0 && $# == 3 ]]
backend="$1"
binary="$(realpath "$2")"
mkdir -p "$3"
out="$(realpath "$3")"
test -x "$binary"
source "$(dirname "$0")/session.sh"
client="" portal_pid="" backend_pid=""
cleanup() {
  for pid in "$client" "$portal_pid" "$backend_pid"; do
    if [[ -n "$pid" ]]; then kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; fi
  done
  if [[ -n "${runtime:-}" ]] && mountpoint -q "$runtime/doc"; then
    fusermount3 -u "$runtime/doc" || fusermount3 -uz "$runtime/doc"
  fi
  stop_wayland
}
trap cleanup EXIT
start_wayland "$out/sway.log"
start_pointer "$EASYTAILSCALE_TEST_POINTER"
swaymsg output HEADLESS-1 mode 1280x800 >/dev/null
export HOME="$runtime/home" XDG_CONFIG_HOME="$runtime/config" XDG_CACHE_HOME="$runtime/cache" XDG_DATA_HOME="$runtime/data" XDG_STATE_HOME="$runtime/state"
mkdir -p "$HOME/fixture-folder" "$XDG_CONFIG_HOME/xdg-desktop-portal" "$XDG_CACHE_HOME" "$XDG_DATA_HOME" "$XDG_STATE_HOME"
printf 'synthetic data only\n' >"$HOME/fixture file.txt"
export LC_ALL=C.UTF-8 QT_QPA_PLATFORM=wayland GDK_BACKEND=wayland LIBGL_ALWAYS_SOFTWARE=1 GSETTINGS_BACKEND=memory
case "$backend" in
  kde)
    export XDG_CURRENT_DESKTOP=KDE KDE_FULL_SESSION=true KDE_SESSION_VERSION=6
    package=xdg-desktop-portal-kde
    ;;
  gtk)
    export XDG_CURRENT_DESKTOP=GNOME
    package=xdg-desktop-portal-gtk
    ;;
  *) exit 2 ;;
esac
# Explicit private config for the fixture, never the host desktop.
printf '[preferred]\ndefault=%s\norg.freedesktop.impl.portal.FileChooser=%s\n' "$backend" "$backend" >"$XDG_CONFIG_HOME/xdg-desktop-portal/portals.conf"
dbus-update-activation-environment HOME XDG_RUNTIME_DIR XDG_CONFIG_HOME XDG_CACHE_HOME XDG_DATA_HOME XDG_STATE_HOME XDG_SESSION_TYPE XDG_CURRENT_DESKTOP WAYLAND_DISPLAY QT_QPA_PLATFORM GDK_BACKEND LIBGL_ALWAYS_SOFTWARE GSETTINGS_BACKEND
dpkg-query -W xdg-desktop-portal "$package" >"$out/versions.txt"
backend_exe="$(dpkg -L "$package" | grep -E "/xdg-desktop-portal-$backend$" | while IFS= read -r p; do if [[ -f "$p" && -x "$p" ]]; then printf '%s\n' "$p"; fi; done)"
portal_exe="$(dpkg -L xdg-desktop-portal | grep -E '/xdg-desktop-portal$' | while IFS= read -r p; do if [[ -f "$p" && -x "$p" ]]; then printf '%s\n' "$p"; fi; done)"
test -x "$backend_exe" && test -x "$portal_exe"
QT_DEBUG_PLUGINS=1 "$backend_exe" >"$out/backend.log" 2>&1 &
backend_pid=$!
owner="org.freedesktop.impl.portal.desktop.$backend"
ready=false
for _ in $(seq 1 100); do
  kill -0 "$backend_pid"
  if busctl --user --timeout=2s call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus NameHasOwner s "$owner" | grep -Fxq 'b true'; then ready=true; break; fi
  sleep .2
done
[[ "$ready" == true ]]
"$portal_exe" >"$out/portal.log" 2>&1 &
portal_pid=$!
ready=false
for _ in $(seq 1 100); do
  kill -0 "$portal_pid" "$backend_pid"
  if busctl --user --timeout=2s get-property org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop org.freedesktop.portal.FileChooser version 2>/dev/null | grep -Eq '^u [3-9][0-9]*$'; then ready=true; break; fi
  sleep .2
done
[[ "$ready" == true ]]
export EASYTAILSCALE_REAL_PICKER_FIXTURE=1
"$binary" --ignored --exact native_file_and_folder_dialogs --nocapture >"$out/probe.log" 2>&1 &
client=$!
wait_dialog() {
  local title="$1" name="$2"
  for _ in $(seq 1 120); do
    kill -0 "$client" "$backend_pid" "$portal_pid" || return 1
    if swaymsg -t get_tree -r | jq -e --arg title "$title" 'any(.. | objects; .name? == $title and .shell? == "xdg_shell")' >/dev/null; then
      swaymsg "[title=\"^$title$\"] focus" >/dev/null
      swaymsg -t get_tree -r >"$out/$name-tree.json"
      jq -e --arg title "$title" 'any(.. | objects; .name? == $title and .focused? == true)' "$out/$name-tree.json" >/dev/null
      sleep .5
      grim -o HEADLESS-1 "$out/$name.png"
      test -s "$out/$name.png"
      return 0
    fi
    sleep .2
  done
  echo "INFRA_INVALID: native portal dialog not observed: $name" >&2
  return 1
}
wait_marker() {
  local marker="$1"
  for _ in $(seq 1 100); do
    if grep -Fxq "REAL_PICKER: $marker" "$out/probe.log"; then return 0; fi
    kill -0 "$client" || return 1
    sleep .15
  done
  grim -o HEADLESS-1 "$out/marker-$marker-timeout.png" || true
  swaymsg -t get_tree -r >"$out/marker-$marker-timeout-tree.json" || true
  return 1
}
focused_dialog() {
  swaymsg -t get_tree -r | jq -e --arg title "$1" '
    any(.. | objects; .name? == $title and .focused? == true and .shell? == "xdg_shell" and
      .rect == {"x":0,"y":0,"width":1280,"height":800})' >/dev/null
}
click_dialog() {
  local title="$1" x="$2" y="$3"
  focused_dialog "$title"
  swaymsg "seat seat0 cursor set $x $y" | jq -e 'all(.[]; .success == true)' >/dev/null
  swaymsg 'seat seat0 cursor press button1' | jq -e 'all(.[]; .success == true)' >/dev/null
  swaymsg 'seat seat0 cursor release button1' | jq -e 'all(.[]; .success == true)' >/dev/null
  sleep .4
}
enter_path() {
  local title="$1" path="$2" label="$3"
  focused_dialog "$title"
  wtype -s 400 -M ctrl -k l -m ctrl -s 600 "$path" -s 600
  grim -o HEADLESS-1 "$out/$label-location.png"
  if [[ "$backend" == gtk ]]; then
    # GTK's captured location entry contained the full path, but Return
    # did not accept it. Use the visible Select button instead.
    click_dialog "$title" 1232 23
  else
    # KDE Return navigates, rather than selecting the filename.
    wtype -k Return -s 800
    if focused_dialog "$title"; then
      grim -o HEADLESS-1 "$out/$label-navigated.png"
      if [[ "$label" == file ]]; then
        # The captured synthetic Home has the directory on the first
        # row and the file on the second. Select the file explicitly.
        click_dialog "$title" 220 104
      fi
      if focused_dialog "$title"; then
        click_dialog "$title" 1145 780
      fi
    fi
  fi
  grim -o HEADLESS-1 "$out/$label-after-input.png" || true
}
wait_dialog 'Select a file' file
enter_path 'Select a file' "$HOME/fixture file.txt" file
wait_marker FILE_PASS
wait_dialog 'Select a destination folder' directory
folder_title='Select a destination folder'
if [[ "$backend" == gtk ]]; then
  # In the actual GTK directory chooser the location entry leaves Select
  # disabled. Navigate to the isolated Home and select its only directory.
  click_dialog "$folder_title" 60 106
  grim -o HEADLESS-1 "$out/directory-home.png"
  # GTK lists the disabled file at y=130 and the selectable folder at y=155.
  click_dialog "$folder_title" 245 155
  if focused_dialog "$folder_title"; then
    grim -o HEADLESS-1 "$out/directory-selected.png"
    click_dialog "$folder_title" 1232 23
  fi
else
  # KDE's directory chooser is a different Qt layout from its file chooser.
  # Its text field is already focused and Choose sits above Cancel.
  wtype -M ctrl -k a -m ctrl "$HOME/fixture-folder" -s 500
  grim -o HEADLESS-1 "$out/directory-location.png"
  click_dialog "$folder_title" 1230 747
fi
grim -o HEADLESS-1 "$out/directory-after-input.png" || true
wait_marker DIRECTORY_PASS
wait_dialog 'Select a file' cancellation
if [[ "$backend" == gtk ]]; then
  # Run 49039125332: both path assertions passed; Escape timed out.
  # The captured GTK header has a native Cancel button at (47,23).
  click_dialog 'Select a file' 47 23
else
  wtype -s 600 -k Escape -s 800
fi
grim -o HEADLESS-1 "$out/cancellation-after-input.png" || true
wait "$client"
client=""
grep -Fx 'REAL_PICKER: FILE_PASS' "$out/probe.log"
grep -Fx 'REAL_PICKER: DIRECTORY_PASS' "$out/probe.log"
grep -Fx 'REAL_PICKER: CANCEL_PASS' "$out/probe.log"
echo "Actual $backend portal: local file, directory, cancellation via native Wayland dialog: PASS"
