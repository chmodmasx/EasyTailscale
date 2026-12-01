# Packaging

Plan: native DEB first, then RPM, Arch and AppImage; assess Flatpak host integration separately. No package scripts or privileged installation until reviewed and tested.

## Installation boundary

Reuse a compatible installed daemon. Prefer the distribution's signed package or documented official signed repository; verify distro support, package provenance and explicit admin consent. Do not pipe network content into a shell, bundle a second daemon, change repository trust or remove an existing installation silently. AppImage is a UI distribution format, not a substitute for installing tailscaled; the host service remains separate. Do not remove Tailscale, its state or account when uninstalling EasyTailscale by default. DEB first is a proposed sequencing choice; confirm supported distro matrix with tests. See docs/security/threat-model.md.

## Updates and host variants

EasyTailscale and Tailscale have independent release lifecycles. Never pin the host daemon to an obsolete security release, downgrade it, or change its package repository as an automatic repair. The official Linux documentation supports distribution-specific package managers. First native packaging target is a proposed DEB on Ubuntu/Debian-family systemd hosts; verify specific distributions and architecture before declaring support. Keep root-managed files separate from user preferences; installing/removing the UI must not unexpectedly stop, enable, reset, or uninstall an existing VPN. Non-systemd hosts, custom sockets and immutable distributions require capability-based handling; no blanket Linux support claim.
