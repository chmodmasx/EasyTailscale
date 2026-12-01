# Roadmap

- M0: repository, domain boundaries and documentation (scaffold only).
- M1a (complete, local contract scope): dependency-free core/status/connection ports, enrollment reducer, profile-scoped inventory, serialized session composition, cancellation/reconciliation rules and locked CI. 43 tests passed with Rust 1.88.0 in run 46631158174. Real worker, daemon adapter, capability verification and cancellation enforcement remain M2 obligations.
- M1b (initial integration complete): native Iced desktop with optional renderer features and unified lockfile validated in run 46637373688. Desktop scaling, accessibility, native KDE/GNOME and physical GPU runtime remain separate gates.
- M2a (in progress): minimal bounded read-only status and normal GUI worker passed candidate runs 46640433627 and 46640433376 (43 core, 10 adapter, 6 UI tests, separate authentic fixture). New installed-path test runs as nobody in an isolated Ubuntu container with the official CLI/daemon; pending CI. Provider/profile identity, peer inventory and version compatibility remain open; no mutations.
- M2b: real QR/browser enrollment and safe connect/disconnect on isolated test machines; signed package installation feasibility; release-tagged compatibility and Personal-plan onboarding evidence.
- M3: persistent connection, explicit disconnect and N-device inventory; restart and failure validation; prove an actual connection to an existing authorized test service between machines.
- M4: tray and desktop notifications; packaging and usability checks.
- M5: optional file transfer and diagnostic features.
- Separate research track: scoped temporary access and Headscale. Exact time-limited mode is blocked until upstream capabilities, plan/role constraints, overlapping grants and revocation enforcement are verified. Prefer documented sharing labeled 'shared until revoked' as a distinct later feature; no guest access to the whole tailnet by default.

License choice and trademark review remain open. Do not release or use upstream logos while these questions remain unresolved.

M1a contract gates passed; proceed with M1b and M2 without conflating simulated tests with real daemon behavior; do not block the core on optional features, licensing review (before distribution), Headscale, or precise timed sharing. Feature availability requires tests.
