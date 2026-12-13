# EasyTailscale

An independent, unofficial Linux desktop client for Tailscale, focused on making private networking as simple as pairing Bluetooth devices.

**Status:** pre-alpha; local daemon integration and multi-peer persistence validated on the previous candidate. Wayland-only migration passed all initial CI gates; no production release.

## Product principles

- Connect N authorized devices, not only a pair of machines.
- Rust + Iced; native Wayland-only Linux desktop experience inspired by macOS simplicity, without proprietary Apple assets. X11 sessions are outside the target scope.
- No terminal required for normal workflows. Prefer graphical authorization and the official Tailscale QR login.
- Persistent device enrollment and explicitly authorized temporary access are distinct features.
- **Frontend first: reuse before reimplementation.** Consume official Tailscale capabilities; develop custom components only for necessary graphical UX, safe orchestration and Linux integration. See [ADR 0003](docs/architecture/adr/0003-frontend-first.md).
- Respect existing tailnet policy, device approval, key expiry and local installation state. Never silently weaken authorization.
- Modular workspace with independent feature boundaries, testable interfaces and no GUI root privileges.

## Documentation

- [Product requirements](docs/product/requirements.md)
- [Architecture](docs/architecture/overview.md)
- [Stack decision](docs/architecture/adr/0001-stack.md)
- [Frontend-first architecture (accepted)](docs/architecture/adr/0003-frontend-first.md)
- [Development instructions](AGENTS.md)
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

The workspace includes toolkit-independent domain contracts, an enrollment state machine, profile-scoped peer inventory, a connection controller and local operation coordination. Iced 0.14 is integrated through optional workspace features; normal startup requests a read-only daemon observation. Synthetic data is only available in explicit preview mode. Local connection control and initial sign-in are implemented with explicit confirmation, fresh status and pinned daemon compatibility. Production SaaS sign-in and installer remain unvalidated.

```sh
cargo test --workspace --no-default-features --locked
cargo build --locked -p easy-tailscale-app --features desktop
cargo run --locked -p easy-tailscale-app --features desktop -- --preview
cargo build --locked -p easy-tailscale-app --features gpu
```

Core CI checks that the activated graph contains only workspace crates. The root lockfile includes the optional graphical graph, so registry metadata may be required for Cargo resolution even in a core build. Rust 1.88.0 is the currently tested baseline. The historical GUI baseline passed X11 and nested Wayland. The current target is native Wayland only, validated with a headless compositor, real isolated daemon operations and no X server in CI. The locked Wayland-only graph passed all 14 CI jobs. Independent headless KWin 5.27.11 and Mutter 46.2 preview compatibility gates passed. Full Plasma/GNOME session validation remains separate.

## Naming and licensing

EasyTailscale is a working name. This project is not affiliated with or endorsed by Tailscale Inc. Tailscale is a registered trademark of its owner. Trademark review and selection of a project license are pending; no release or upstream asset redistribution is authorized by this initial scaffold.
