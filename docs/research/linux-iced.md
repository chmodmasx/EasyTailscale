# Linux and Iced feasibility

Date: 2026-12-01. Documentation review only.

- Iced 0.14.0 package declares Rust 1.88 and edition 2024. The full dependency graph may raise the practical MSRV. Pin a tested compiler and application Cargo.lock, not an arbitrary nightly.
- Native features include qr_code, linux-theme-detection, Wayland, X11, wgpu and tiny-skia. Use native QR widget and theme detection first. Validate software renderer and minimal features before adding dependencies. Iced types stay in UI/design-system.
- Accessibility is a known risk: upstream accessibility work remains a draft in the 0.15 milestone. Implement keyboard/focus, contrast and text labels; do not claim screen-reader compatibility until verified. Retain toolkit independence.
- Linux tray is optional: Tailscale's own tray is beta and GNOME lacks a built-in tray; main window must remain a fully functional entry point. Avoid duplicate tray UX and don't stop the official tray automatically.
- Onboarding: native package manager, explicit privilege consent, no bundled root process in an AppImage. Start an existing service only after approval when needed. Detect existing daemon/operator and do not override admin-managed state.
- Wayland is primary for testing; retain X11 compatibility as a proposed Linux distribution choice until requirements change. Native decorations, clipboard, opening browser, desktop notifications, window lifecycle and fractional scaling need real compositor tests.

Sources:
https://docs.rs/crate/iced/0.14.0/source/Cargo.toml
https://docs.rs/iced/0.14.0/iced/widget/qr_code/
https://github.com/iced-rs/iced/milestone/26
https://github.com/iced-rs/iced/issues/552
https://tailscale.com/docs/features/client/linux-systray
https://tailscale.com/docs/install/linux
