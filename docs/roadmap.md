# Roadmap

- M0: repository, domain boundaries and documentation (scaffold only).
- M1a (complete, local contract scope): dependency-free core/status/connection ports, enrollment reducer, profile-scoped inventory, serialized session composition, cancellation/reconciliation rules and locked CI. 43 tests passed with Rust 1.88.0 in run 46631158174. Real worker, daemon adapter, capability verification and cancellation enforcement remain M2 obligations.
- M1b (initial integration complete): native Iced desktop with optional renderer features and unified lockfile validated in run 46637373688. Desktop scaling, accessibility, native KDE/GNOME and physical GPU runtime remain separate gates.
- M2a (initial read-only scope complete): run 46682171779 passed two-daemon normal desktop before/after shutdown, artifact 15506305704 visually verified; X11 live and X11/Wayland preview, pinned v1.104.7 only. Desktop scaling, accessibility and other versions remain separate.
- M2b (local-daemon desktop candidate): real enable from NeedsLogin generated a pending test-provider challenge; nonoperator rejected, operator disconnect/reconnect preserved identity (46811706498). Three adapter unit tests passed (46811706513); candidate UI explicit device-scope confirmation and fresh observation staged. Production SaaS login, permission provisioning, full UI validation and concurrent profile limitations remain.
- M3 (service persistence validated): same synthetic node and peer after daemon restart passed twice. Connect/disconnect candidate, complete OS restart and authorized service connectivity still pending.
- M4: tray and desktop notifications; packaging and usability checks.
- M5: optional file transfer and diagnostic features.
- Separate research track: scoped temporary access and Headscale. Exact time-limited mode is blocked until upstream capabilities, plan/role constraints, overlapping grants and revocation enforcement are verified. Prefer documented sharing labeled 'shared until revoked' as a distinct later feature; no guest access to the whole tailnet by default.

License choice and trademark review remain open. Do not release or use upstream logos while these questions remain unresolved.

M1a contract gates passed; proceed with M1b and M2 without conflating simulated tests with real daemon behavior; do not block the core on optional features, licensing review (before distribution), Headscale, or precise timed sharing. Feature availability requires tests.

## Current candidate gate

The local-daemon Iced connection candidate remains on the development branch. The adapter formatting failure was addressed using the exact pinned CI diff. The desktop software runner exhausted the old APT download deadline twice; package preparation now separates signed index update, bounded download retries and local installation. The new desktop composition fixture checks operator denial and disconnect/reconnect against the isolated daemon, and reducer tests check confirmation, cancellation, refresh invalidation and uncertain-write reconciliation. These are staged gates, not passing results yet. Actual GUI button activation, public SaaS QR enrollment and native KDE/GNOME runtime remain separate acceptance gates.

Candidate b7454d4: all 11 jobs passed (46868103610, 46868103122, 46868103460), including APT preparation, desktop composition denial/roundtrip, and X11/Wayland preview QR regression. The next candidate stages native X11 mouse interaction against the same isolated fixture (cancel, denied write, disconnect and reconnect); this is pending CI, not SaaS QR or native Wayland interaction evidence.

Candidate c7b6c66: isolated real X11 mouse interaction passed (46873836761, artifact 15599442870): cancel, denied write, actual Stopped/Running roundtrip, and recovered peer inventory. Adapter candidate also passed (46873836816). Next candidate distinguishes initial sign-in from reconnect, opens the read-only official QR view only after acknowledged explicit sign-in and fresh NeedsLogin status, and uses a short cancellable lookup window. No automatic privilege grants, new protocol or public SaaS validation implied. Native Wayland interaction remains a separate gate.

Candidate a7d454a: adapter and desktop GUI workflows passed (46875940334, 46875940340), five of six enrolled fixture jobs passed (46875940540). The desktop-live run passed denied and permitted actual GUI actions, but a later application launch failed before showing its window (event-loop panic/display markers); f213ddc also failed on a subsequent launch after a successful denial scenario. Neither run reached the new initial desktop scenario. This does not establish the precise underlying X11 error or certify initial GUI sign-in. The next candidate uses distinct Xvfb display numbers, -noreset, explicit X11 readiness and diagnostic markers, and independent desktop/desktop-initial matrix jobs. No daemon operation is retried automatically.

M3 parallel candidate: four official daemon processes (one local plus three peers) in a disposable network-isolated fixture, typed uniqueness and membership checks before and after restarting the local daemon, plus stable self ID comparison without re-enrollment. Pending CI. This does not prove full OS reboot, ACL enforcement, actual service reachability or public tailnet enrollment.
