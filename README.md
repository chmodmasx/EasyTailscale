# EasyTailscale

An independent, unofficial Linux desktop client for Tailscale, focused on making private networking as simple as pairing Bluetooth devices.

**Status:** architecture and research, pre-alpha; not yet a usable client.

## Product principles

- Connect N authorized devices, not only a pair of machines.
- Rust + Iced; native Linux desktop experience inspired by macOS simplicity, without proprietary Apple assets.
- No terminal required for normal workflows. Prefer graphical authorization and the official Tailscale QR login.
- Persistent device enrollment and explicitly authorized temporary access are distinct features.
- Reuse the official Tailscale daemon; no custom VPN protocol or coordination service in the initial release.
- Respect existing tailnet policy, device approval, key expiry and local installation state. Never silently weaken authorization.
- Modular workspace with independent feature boundaries, testable interfaces and no GUI root privileges.

## Documentation

Architecture, product requirements, research, security boundaries and test strategy live under `docs/`. Each feature must be validated before it is described as available.

## Naming and licensing

EasyTailscale is a working name. This project is not affiliated with or endorsed by Tailscale Inc. Tailscale is a registered trademark of its owner. Trademark review and selection of a project license are pending; no release or upstream asset redistribution is authorized by this initial commit.
