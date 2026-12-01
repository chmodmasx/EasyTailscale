# Roadmap

- M0: repository, domain boundaries and documentation (scaffold only).
- M1a (complete, local contract scope): dependency-free core/status/connection ports, enrollment reducer, profile-scoped inventory, serialized session composition, cancellation/reconciliation rules and locked CI. 43 tests passed with Rust 1.88.0 in run 46631158174. Real worker, daemon adapter, capability verification and cancellation enforcement remain M2 obligations.
- M1b (feasibility started in parallel): isolated Iced 0.14 software-renderer spike with light/dark tokens, synthetic device list and QR widget; independent CI resolves candidate lockfile, builds and attempts real X11 screenshots/QR decoding. Integrate production UI only after feasibility evidence; native Wayland, GPU renderer, keyboard, system theme, scaling and accessibility remain pending.
- M2a: official daemon discovery, read-only status adapter, version fixtures and permission UX.
- M2b: real QR/browser enrollment and safe connect/disconnect on isolated test machines; signed package installation feasibility; release-tagged compatibility and Personal-plan onboarding evidence.
- M3: persistent connection, explicit disconnect and N-device inventory; restart and failure validation; prove an actual connection to an existing authorized test service between machines.
- M4: tray and desktop notifications; packaging and usability checks.
- M5: optional file transfer and diagnostic features.
- Separate research track: scoped temporary access and Headscale. Exact time-limited mode is blocked until upstream capabilities, plan/role constraints, overlapping grants and revocation enforcement are verified. Prefer documented sharing labeled 'shared until revoked' as a distinct later feature; no guest access to the whole tailnet by default.

License choice and trademark review remain open. Do not release or use upstream logos while these questions remain unresolved.

M1a contract gates passed; proceed with M1b and M2 without conflating simulated tests with real daemon behavior; do not block the core on optional features, licensing review (before distribution), Headscale, or precise timed sharing. Feature availability requires tests.
