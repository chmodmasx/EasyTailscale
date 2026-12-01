# Roadmap

- M0: repository, domain boundaries and documentation (scaffold only).
- M1a (complete, local contract scope): dependency-free core/status/connection ports, enrollment reducer, profile-scoped inventory, serialized session composition, cancellation/reconciliation rules and locked CI. 43 tests passed with Rust 1.88.0 in run 46631158174. Real worker, daemon adapter, capability verification and cancellation enforcement remain M2 obligations.
- M1b (initial integration complete): native Iced desktop with optional renderer features and unified lockfile validated in run 46637373688. Desktop scaling, accessibility, native KDE/GNOME and physical GPU runtime remain separate gates.
- M2a (final read-only desktop validation in progress): two real enrolled daemons validated twice (46653868276, 46654281220); desktop integration and 79 ordinary tests passed (46654459946, 46654459880). New normal-mode GUI integration gate runs the real app against the isolated network before and after daemon shutdown. SaaS login, cross-version compatibility and all mutations remain pending.
- M2b (transport candidate): parser and operation-scoped event coordination passed 46673954582 and GUI regression 46673954316. Internal direct-child streaming transport staged, with distinct not-started/reaped/unconfirmed completion and synthetic cancellation tests. Real enrollment worker, permission/profile scope and GUI activation remain pending.
- M3: persistent connection, explicit disconnect and N-device inventory; restart and failure validation; prove an actual connection to an existing authorized test service between machines.
- M4: tray and desktop notifications; packaging and usability checks.
- M5: optional file transfer and diagnostic features.
- Separate research track: scoped temporary access and Headscale. Exact time-limited mode is blocked until upstream capabilities, plan/role constraints, overlapping grants and revocation enforcement are verified. Prefer documented sharing labeled 'shared until revoked' as a distinct later feature; no guest access to the whole tailnet by default.

License choice and trademark review remain open. Do not release or use upstream logos while these questions remain unresolved.

M1a contract gates passed; proceed with M1b and M2 without conflating simulated tests with real daemon behavior; do not block the core on optional features, licensing review (before distribution), Headscale, or precise timed sharing. Feature availability requires tests.
