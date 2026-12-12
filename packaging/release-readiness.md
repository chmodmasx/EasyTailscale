# Internal distribution readiness

No public release is authorized. The existing DEB builder produces internal
amd64 Ubuntu 24.04 and 26.04 candidates, compiled separately with locked Rust
1.88.0, and retains evidence only. The audit workflow inventories workspace
license declarations, the active dependency license metadata, the desktop
entry and placeholder maintainer. An audit PASS means the report exists, not
that any license is compatible or that a trademark is approved.

## Mandatory before a distributable release

- Owner selects a project license and confirms rights to contributions.
- Review actual dependency licenses and notices, including vendored assets,
  fonts, icons, and any generated or bundled components.
- Resolve working name/trademark and create original or appropriately licensed
  icon; replace placeholder package maintainer address.
- Add correct Debian copyright and distribution documentation; verify metadata.
- Confirm supported distributions, CPU architectures and tested desktop sessions.
- Complete installed-system, enrolled reboot, recovery and removal gates.
- Document intentional restrictions (Wayland only, official existing daemon,
  no automatic privilege escalation, no unsupported production Taildrop).
- Review and authorize release signing/publication separately.

## Installation and troubleshooting (internal candidate only)

Inside a disposable compatible guest, install the matching internally built DEB
using dpkg, then launch EasyTailscale from the application menu as a normal user.
Do not use sudo to launch the GUI. The UI uses the existing daemon; a missing
daemon is reported, not automatically installed. A different Ubuntu release
may require a separately compiled candidate. Closing to tray requires a real
registered host; GNOME without a tray host should not hide an unreachable UI.
Notifications are opt-in. Removing the UI must leave the official daemon,
its state and the account untouched. Never reset the VPN to fix a UI issue.

No public downloads, source license choice, release assets or version tags
are created by this audit.

An original geometric SVG candidate now has a freedesktop desktop entry and hicolor icon path, and the package gate validates its XML, installation and removal. This is an internal visual proposal only; naming/trademark/license approval remains pending.

The independent release evidence collector additionally inventories Git-tracked asset and locale paths with byte counts and SHA-256, rejecting symlink assets and traversal. It does not assess licensing or ownership; every entry remains pending rights review. This supplements the locked dependency metadata inventory, not a full third-party notice or bundled-asset audit. Distribution remains blocked.
