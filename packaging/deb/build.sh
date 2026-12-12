#!/usr/bin/env bash
# Internal Ubuntu 24.04 amd64 packaging gate; no publishing or privileged steps.
set -euo pipefail
[[ $# == 2 ]] || { echo 'Usage: build.sh DESKTOP_BINARY OUTPUT_DIRECTORY' >&2; exit 2; }
root="$(cd "$(dirname "$0")/../.." && pwd)"
binary="$(realpath "$1")"
test -f "$binary" && test -x "$binary"
mkdir -p "$2"
out="$(realpath "$2")"
[[ "$(dpkg --print-architecture)" == amd64 ]]
readelf -h "$binary" | grep -F 'Advanced Micro Devices X86-64' >/dev/null
cd "$root"
version="$(cargo +1.88.0 metadata --no-deps --locked --format-version 1 | python3 -c 'import json,sys; p=next(p for p in json.load(sys.stdin)["packages"] if p["name"]=="easy-tailscale-app"); print(p["version"].replace("-", "~", 1))')"
dpkg --validate-version "$version"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p debian pkg/DEBIAN
cat > debian/control <<'EOF'
Source: easy-tailscale
Section: net
Priority: optional
Maintainer: EasyTailscale development team <packaging@example.invalid>
Standards-Version: 4.7.0

Package: easy-tailscale
Architecture: amd64
Description: Unofficial Wayland desktop client for Tailscale
EOF
# Derive ELF dependencies from the actual built executable; include runtime
# libraries loaded dynamically by Wayland/font handling.
deps="$(dpkg-shlibdeps -O -e"$binary" | sed -n 's/^shlibs:Depends=//p')"
[[ -n "$deps" ]]
install -Dm755 "$binary" pkg/usr/bin/easy-tailscale-app
install -Dm644 "$root/packaging/deb/easy-tailscale.desktop" pkg/usr/share/applications/easy-tailscale.desktop
install -Dm644 "$root/packaging/deb/easy-tailscale.svg" pkg/usr/share/icons/hicolor/scalable/apps/easy-tailscale.svg
install -Dm644 "$root/README.md" pkg/usr/share/doc/easy-tailscale/README.md
cat > pkg/DEBIAN/control <<EOF
Package: easy-tailscale
Version: $version
Architecture: amd64
Section: net
Priority: optional
Maintainer: EasyTailscale development team <packaging@example.invalid>
Depends: $deps, libwayland-client0, libwayland-cursor0, libxkbcommon0, libfontconfig1, fonts-dejavu-core
Suggests: tailscale
Homepage: https://github.com/chmodmasx/EasyTailscale
Description: Unofficial Wayland desktop client for Tailscale
 Internal pre-alpha build for validation only. Uses an existing compatible
 host daemon, if available. No daemon or privileged helper is bundled.
EOF
find pkg -type d -exec chmod 0755 {} +
(cd pkg; find usr -type f -print0 | LC_ALL=C sort -z | xargs -0 md5sum > DEBIAN/md5sums)
archive="$out/easy-tailscale_${version}_amd64.deb"
dpkg-deb --root-owner-group --build pkg "$archive"
dpkg-deb --info "$archive"
dpkg-deb --contents "$archive"
