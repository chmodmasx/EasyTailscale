# EasyTailscale development instructions

Read [ADR 0003 — Frontend first](docs/architecture/adr/0003-frontend-first.md) before proposing or implementing a change. It records the project owner's accepted direction and current priorities.

- EasyTailscale is a native Rust/Iced Wayland-only frontend, not another Tailscale implementation. Reuse official documented capabilities before writing custom logic.
- Justify any new component with a concrete unmet UX/integration need and a verified upstream limitation. Prefer simplifying existing code to creating parallel implementations.
- Finish existing Taildrop integration using official operations first; then return to the core onboarding, compatibility and device-management backlog. Do not expand optional features while closing a milestone.
- Preserve authorization, consent, privacy, correct recipient/context and truthful state. Do not weaken existing safeguards without an explicit reviewed decision and tests.
- Keep changes modular and independently verifiable. Parallelize independent work and CI; prefer real user-flow acceptance and avoid redundant gates. Distinguish synthetic fixtures, actual isolated daemon tests and production functionality.
- Respect the existing private runner/KVM trust boundary. Do not change the user's host, network, accounts, or desktop configuration. No main merge, licensing change, public release or distribution without explicit authorization.

See [architecture](docs/architecture/overview.md), [requirements](docs/product/requirements.md), [security boundaries](docs/security/threat-model.md) and [roadmap](docs/roadmap.md).
