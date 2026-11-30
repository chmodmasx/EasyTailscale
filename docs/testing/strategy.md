# Verification strategy

No test has run against real Tailscale or Iced yet. The initial workspace is scaffolding, not an application release.

## Gates

1. Cargo fmt, check, clippy, unit tests; add lockfile and CI after baseline is verified.
2. Contract tests with fake backend, deterministic clock, malformed upstream data, timeouts, cancellation, and feature failure isolation. No personal account credentials in CI.
3. Real Linux VM integration: clean install, existing daemon/account, no permission, stopped service, authorized/offline/revoked device, QR browser flow, approval pending, suspend/reboot, UI shutdown without disconnect. Explicit consent for state changes. Use isolated test tailnets and synthetic accounts; no production networks.
4. Multi-device topology with at least three peers; verify policy restrictions and no privileged GUI process.
5. Wayland visual/accessibility checks under KDE and GNOME, fractional scaling, keyboard navigation, dark/light, localization; record screenshots and versions.
6. Temporary mode only after tests show authoritative revocation at deadline even if UI exits, client restarts or network is unavailable; ensure unrelated devices and prior grants are unchanged. Report unsupported paths honestly.

CI should be separated into fast Rust checks and optional integration jobs. No release until tested.
