# Roadmap

- M0: repository, domain boundaries and documentation (scaffold only).
- M1a (complete, local contract scope): dependency-free core/status/connection ports, enrollment reducer, profile-scoped inventory, serialized session composition, cancellation/reconciliation rules and locked CI. 43 tests passed with Rust 1.88.0 in run 46631158174. Real worker, daemon adapter, capability verification and cancellation enforcement remain M2 obligations.
- M1b (initial integration complete): native Iced desktop with optional renderer features and unified lockfile validated in run 46637373688. Desktop scaling, accessibility, native KDE/GNOME and physical GPU runtime remain separate gates.
- M2a (initial read-only scope complete): run 46682171779 passed two-daemon normal desktop before/after shutdown, artifact 15506305704 visually verified; X11 live and X11/Wayland preview, pinned v1.104.7 only. Desktop scaling, accessibility and other versions remain separate.
- M2b (pending authorization validated at unit/GUI regression scope): all 108 ordinary tests and live desktop gates passed (46799203145, 46799203015, 46799203060). Actual custom-provider pending challenge rejection and automatic status refresh on leaving QR staged. New enrollment initiation still requires an explicit mutation scope decision; no privilege grants.
- M3 (persistence fixture candidate): file-backed state restart with same synthetic node identity, no second up command, and peer observation staged. Persistent connection, explicit disconnect and N-device inventory; restart and failure validation; prove an actual connection to an existing authorized test service between machines.
- M4: tray and desktop notifications; packaging and usability checks.
- M5: optional file transfer and diagnostic features.
- Separate research track: scoped temporary access and Headscale. Exact time-limited mode is blocked until upstream capabilities, plan/role constraints, overlapping grants and revocation enforcement are verified. Prefer documented sharing labeled 'shared until revoked' as a distinct later feature; no guest access to the whole tailnet by default.

License choice and trademark review remain open. Do not release or use upstream logos while these questions remain unresolved.

M1a contract gates passed; proceed with M1b and M2 without conflating simulated tests with real daemon behavior; do not block the core on optional features, licensing review (before distribution), Headscale, or precise timed sharing. Feature availability requires tests.
