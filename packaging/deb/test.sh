#!/usr/bin/env bash
# Run only inside a disposable hosted CI system. Never change tailscaled.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
[[ $# == 3 ]]
pointer_binary="$(realpath "$3")"
test -x "$pointer_binary"
package="$(realpath "$1")"
mkdir -p "$2"
out="$(realpath "$2")"
tmp="$(mktemp -d)"
installed=0
cleanup() {
  if ((installed)); then sudo dpkg -r easy-tailscale || true; fi
  rm -rf "$tmp"
}
trap cleanup EXIT
test "$(dpkg-deb -f "$package" Package)" = easy-tailscale
test "$(dpkg-deb -f "$package" Architecture)" = amd64
dpkg-deb -e "$package" "$tmp/control"
dpkg-deb -x "$package" "$tmp/files"
for script in preinst postinst prerm postrm triggers; do
  test ! -e "$tmp/control/$script"
done
diff -u <(printf '%s\n' usr/bin/easy-tailscale-app usr/share/applications/easy-tailscale.desktop usr/share/doc/easy-tailscale/README.md usr/share/icons/hicolor/scalable/apps/easy-tailscale.svg) \
  <(cd "$tmp/files"; find usr -type f | LC_ALL=C sort)
test -z "$(find "$tmp/files" -type l -o -perm /6000)"
desktop-file-validate "$tmp/files/usr/share/applications/easy-tailscale.desktop"
grep -Fxq 'Icon=easy-tailscale' "$tmp/files/usr/share/applications/easy-tailscale.desktop"
test -s "$tmp/files/usr/share/icons/hicolor/scalable/apps/easy-tailscale.svg"
python3 -c 'import sys,xml.etree.ElementTree as ET; assert ET.parse(sys.argv[1]).getroot().tag == "{http://www.w3.org/2000/svg}svg"' "$tmp/files/usr/share/icons/hicolor/scalable/apps/easy-tailscale.svg"
grep -Fxq 'Exec=/usr/bin/easy-tailscale-app --desktop-settings' "$tmp/files/usr/share/applications/easy-tailscale.desktop"
snapshot() {
  dpkg-query -W -f='${db:Status-Abbrev} ${Version}\n' tailscale 2>/dev/null || true
  systemctl show tailscaled.service --property=LoadState,ActiveState,UnitFileState 2>/dev/null || true
}
snapshot > "$out/daemon-before.txt"
if dpkg-query -W -f='${db:Status-Status}' easy-tailscale 2>/dev/null | grep -Fxq installed; then
  echo 'Unexpected existing installation' >&2
  exit 1
fi
installed=1
sudo dpkg -i "$package"
test "$(dpkg-query -W -f='${db:Status-Status}' easy-tailscale)" = installed
test -x /usr/bin/easy-tailscale-app
test "$(stat -c '%u:%g:%a' /usr/bin/easy-tailscale-app)" = 0:0:755
test "$(id -u)" -ne 0
cmp /usr/bin/easy-tailscale-app "$tmp/files/usr/bin/easy-tailscale-app"
cmp /usr/share/applications/easy-tailscale.desktop "$tmp/files/usr/share/applications/easy-tailscale.desktop"
bash tests/iced-smoke/capture-wayland.sh /usr/bin/easy-tailscale-app "$out/wayland"
timeout --kill-after=5s 120s dbus-run-session -- bash tests/tray/lifecycle.sh /usr/bin/easy-tailscale-app "$out/managed" "$pointer_binary"
echo 'Installed DEB preview and private-bus managed lifecycle: PASS'
if [[ "${EASYTAILSCALE_TEST_PLASMA:-0}" == 1 ]]; then
  timeout --kill-after=5s 180s dbus-run-session -- bash tests/wayland/plasma-integration.sh /usr/bin/easy-tailscale-app "$out/plasma"
fi
sudo dpkg -r easy-tailscale
installed=0
test ! -e /usr/bin/easy-tailscale-app
test ! -e /usr/share/applications/easy-tailscale.desktop
test ! -e /usr/share/icons/hicolor/scalable/apps/easy-tailscale.svg
snapshot > "$out/daemon-after.txt"
diff -u "$out/daemon-before.txt" "$out/daemon-after.txt"
echo 'Internal DEB installation, native Wayland preview, managed lifecycle and removal: PASS' | tee "$out/result.txt"
