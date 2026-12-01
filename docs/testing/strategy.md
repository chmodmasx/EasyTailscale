# Verification strategy

No test has run against real Tailscale or Iced yet. The initial workspace is scaffolding, not an application release.

## Gates

1. Cargo fmt, check, clippy, unit tests; commit the application lockfile and enable baseline CI now, before real feature development. Pin toolchain after resolving Iced's actual dependency MSRV. Use locked builds after the lockfile exists.
2. Contract tests with fake backend, deterministic clock, malformed upstream data, timeouts, cancellation, and feature failure isolation. No personal account credentials in CI.
3. Real Linux VM integration: clean install, existing daemon/account, no permission, stopped service, authorized/offline/revoked device, QR browser flow, approval pending, suspend/reboot, UI shutdown without disconnect. Explicit consent for state changes. Use isolated test tailnets and synthetic accounts; no production networks.
4. Multi-device topology with at least three peers; verify policy restrictions and no privileged GUI process.
5. Wayland visual/accessibility checks under KDE and GNOME, fractional scaling, keyboard navigation, dark/light, localization; record screenshots and versions.
6. Temporary mode only after tests show its advertised revocation properties, including UI exit/restart, active sessions, overlapping grants and coordination loss. If exact expiry cannot be enforced in a scenario, do not offer an unconditional deadline promise. Ensure unrelated devices and prior grants are unchanged. Report unsupported paths honestly.

CI should be separated into fast Rust checks and optional integration jobs. No release until tested.

## Additional acceptance cases

- Unknown fields and states, partial JSON, unsupported versions, command timeout, external changes, daemon restart, stale results and concurrent actions. Fixtures contain synthetic identifiers and no login links. Serialize mutations per active profile; ignore stale responses after profile changes.
- Permissions: existing different operator, non-admin user, denied Polkit prompt, managed/locked system, package manager failure. No implicit sudo or shell, no service restart to fix unknown errors.
- Enrollment: phone vs local browser, mismatched account, authorization pending, cancel before/after approval, expired challenge, no internet, revoke from admin console, active profile already connected. A cancelled local process does not prove a remote challenge is invalidated.
- Network: direct/DERP/peer relay, online but inaccessible service, offline vs unknown, restrictive policy, default policy warning, account switching, cached policy in control outage, retained connection on UI shutdown, deliberate disconnect survives restart.
- Real GUI: QR scan with an ordinary phone against test identity, keyboard focus, visible errors, contrast, scaling 100/125/150/200%, theme changes, software renderer without a GPU. Check screen-reader availability and record toolkit limitations separately. No mockup as evidence of real integration.
- Scale: synthetic inventories 1/10/100/1000 peers to detect UI churn, bounded polling and responsiveness; no live probing of all devices. These numbers are test cases, not plan guarantees.

## Compatibility evidence

Separate source review from tested support. Record distro, architecture, CLI and daemon versions, control-server type, renderer, test ID, actual outcome, and relevant redacted artifact. Proposed first reference: upstream stable Tailscale 1.104.7 (published 2026-11-12), plus preceding stable series, current distro package and an unsupported/unknown version fixture. Re-evaluate stable/security release at execution time. No minimum supported version until tests pass. No vulnerable or withdrawn versions in release recommendations. Headscale is a separate integration matrix and cannot substitute for SaaS identity/approval/QR tests. Personal plan test must not rely on a paid trial's capabilities. Test one actual authorized service connection between enrolled machines, not just a status screen.

## Hosted build and VM separation

GitHub Actions hosted Linux builds the Rust core without nested virtualization. Add a read-only KVM capability report to CI: distinguish absent device, inaccessible device and openable device. An openable /dev/kvm is not yet a guest boot test. Nested virtualization is not officially guaranteed on hosted runners (https://docs.github.com/en/actions/concepts/runners/github-hosted-runners). Future VM jobs must validate actual acceleration and guest boot; unavailable infrastructure is blocked, not a product failure. Keep real Wayland and multi-device integration separate from unit tests, no production credentials or secrets in public artifacts.

The KVM infrastructure workflow is independent of core tests. It attempts to grant only the current hosted runner user access to /dev/kvm via a temporary ACL, then boots a tiny synthetic BIOS guest with networking disabled and verifies its debug-exit status. No distribution, application, desktop or tailnet validation is implied by this infrastructure smoke test. Report missing/inaccessible KVM as BLOCKED rather than a product regression. No production permissions are changed.

KVM infrastructure evidence: run https://github.com/chmodmasx/EasyTailscale/actions/runs/46629946324 successfully executed the synthetic BIOS guest with explicit KVM acceleration on a hosted Ubuntu 24.04 runner. This is per-run evidence only; Linux guest and desktop validation are pending.

M1a closure evidence: https://github.com/chmodmasx/EasyTailscale/actions/runs/46631158174 — Rust 1.88.0, formatting/check/strict Clippy and 43 passing tests (11 connection, 6 enrollment composition, 5 session/inventory composition, 12 enrollment reducer, 9 inventory). All use local synthetic observations, no live daemon. Initial Iced software-renderer build resolved and compiled successfully under Rust 1.88.0 in run https://github.com/chmodmasx/EasyTailscale/actions/runs/46630884328; window startup failed on missing libxkbcommon-x11.so. CI dependency corrected in cdbe0b9; graphical capture, QR decoding and native Wayland remain pending verification. Candidate lockfile exists as CI artifact, not yet committed to the production workspace.

Graphical run https://github.com/chmodmasx/EasyTailscale/actions/runs/46631260270 produced four screenshots and a candidate lockfile (artifact 15479024163). Dark QR was inverted; zbar exit 4 is a functional QR failure, not an infrastructure failure. Fix via theme-independent QR styling and re-test both themes. Nested Weston with DISPLAY removed from the client is an intermediate native Wayland test, not evidence of KDE/GNOME or full guest boot. Production integration still requires stable locked dependencies and actual graphical checks.

Iced software evidence: https://github.com/chmodmasx/EasyTailscale/actions/runs/46633168127 — all eight screenshots, four exact QR payload decodes, native Wayland with X11 DISPLAY unset. Weston 13.0.0/Pixman, Ubuntu 24.04 hosted runner; not KDE/GNOME. Candidate lock SHA256 2db434d64494d184a3a0751491a0b2edfe8341e77c1d366863d6276febca9b97. Independent wgpu build must not be mistaken for physical GPU testing.

Modular preview evidence: https://github.com/chmodmasx/EasyTailscale/actions/runs/46634001958 — 3 reducer tests, 8 captures, 4 QR decodes, independent wgpu compilation; artifact 15480912347. Its verified 99,717-byte Cargo.lock supplied the registry graph for the root lockfile, replacing only local workspace package entries. Migrated optional GUI feature builds use --locked; normal startup must not show synthetic connectivity. Core CI checks the activated workspace-only graph, not an empty lockfile. Registry metadata may be required during resolution. Physical GPU runtime remains unverified.

M2a candidate uses a separate development branch to resolve and validate new optional JSON dependencies before committing the generated root lockfile and advancing main. CI tests bounded subprocess behavior and redacted DTO mapping. A second job pulls upstream v1.104.7, records its image digest, starts an unregistered userspace daemon with in-memory state, no networking, no added capabilities and no credentials, and decodes its actual NeedsLogin response. No raw payload is uploaded or logged. This is not real SaaS login or a test of the installed-path adapter against an enrolled host.

Run 46639863990 passed both candidate jobs: Rust core regression, strict adapter Clippy, five bounded-process tests, five synthetic decoder tests, and a separately executed live upstream NeedsLogin fixture. The upstream image digest is pinned in subsequent testing. Candidate lock resolution added itoa 1.0.19, serde_json 1.0.154 and zmij 1.0.23. The root lock retains all existing graph versions, with only the new dependencies and local wiring entries. The real GUI read worker remains under validation. The actual upstream test is now explicitly ignored by ordinary unit tests and required by the dedicated upstream job.

Candidate 9b9fcb6 validated in runs 46640433627 and 46640433376: 59 ordinary Rust tests plus the separate authentic fixture, eight GUI preview captures and four QR decodes. Installed-path integration gate now copies the digest-pinned upstream CLI/daemon into a disposable Ubuntu 24.04 container, mounts the compiled Rust test executable read-only, disables networking and runs adapter tests as nobody. No host socket or state is mounted. It checks daemon absent, NeedsLogin, daemon stopped, and reports whether a read-only profile list is available without changing operator permissions. Container runtime image digest is reported, not yet pinned. Actual installed-path results remain pending.

Installed-path run 46644815040 passed as nobody: status reports NeedsLogin; profile list unavailable without operator; absent and stopped daemon rejected. Upstream 1.104.7 and Ubuntu image digests recorded and pinned. No real tailnet or privileged adapter. Version discovery uses documented local `version --json` and `version --daemon --json`, with independent numeric release decoding tests and live assertions against the same binaries. No upstream update check or release action.
