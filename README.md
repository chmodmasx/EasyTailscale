# EasyTailscale

An independent, unofficial Linux desktop client for Tailscale, focused on making private networking as simple as pairing Bluetooth devices.

**Status:** M1a core contracts validated; M1b graphical feasibility in progress, pre-alpha; not yet a usable client.

## Product principles

- Connect N authorized devices, not only a pair of machines.
- Rust + Iced; native Linux desktop experience inspired by macOS simplicity, without proprietary Apple assets.
- No terminal required for normal workflows. Prefer graphical authorization and the official Tailscale QR login.
- Persistent device enrollment and explicitly authorized temporary access are distinct features.
- Reuse the official Tailscale daemon; no custom VPN protocol or coordination service in the initial release.
- Respect existing tailnet policy, device approval, key expiry and local installation state. Never silently weaken authorization.
- Modular workspace with independent feature boundaries, testable interfaces and no GUI root privileges.

## Documentation

- [Product requirements](docs/product/requirements.md)
- [Architecture](docs/architecture/overview.md)
- [Stack decision](docs/architecture/adr/0001-stack.md)
- [QR and enrollment research](docs/research/tailscale-enrollment.md)
- [Backend and state contracts](docs/architecture/backend-contract.md)
- [Security boundaries](docs/security/threat-model.md)
- [Linux and Iced feasibility](docs/research/linux-iced.md)
- [Architecture audit, 2026-12-01](docs/research/audit-2026-12-01.md)
- [Compatibility and release policy](docs/architecture/adr/0002-compatibility.md)
- [User journeys and scope](docs/product/user-journeys.md)
- [Follow-up research: upstream capabilities](docs/research/upstream-capabilities.md)
- [Test strategy](docs/testing/strategy.md)
- [Roadmap](docs/roadmap.md)

## Development

The workspace includes initial toolkit-independent domain contracts, an enrollment state machine, profile-scoped peer inventory, a connection controller and local operation coordination with a deterministic test-only backend. The executable remains a placeholder: no Iced GUI, real network adapter or privileged operation yet. CI validates the dependency-free workspace (43 passing synthetic tests at M1a closure). An isolated Iced feasibility experiment in tests/iced-smoke is not the production GUI. Run `cargo test --workspace --locked --offline` with Rust 1.88 or the documented CI toolchain.

## Naming and licensing

EasyTailscale is a working name. This project is not affiliated with or endorsed by Tailscale Inc. Tailscale is a registered trademark of its owner. Trademark review and selection of a project license are pending; no release or upstream asset redistribution is authorized by this initial scaffold.
