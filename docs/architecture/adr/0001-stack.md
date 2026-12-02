# ADR 0001: Rust, Iced and official Tailscale daemon

Status: accepted product direction, implementation pending.

Use a Cargo workspace, native Iced frontend and the official daemon instead of reimplementing Tailscale. Isolate backend, presentation, privileges and features so the UI can be replaced and feature failures cannot silently change networking. Treat Iced 0.14 as candidate baseline pending tests. No third-party account service, custom tunnel, global API credential or proprietary visual assets in MVP.

References: https://iced.rs/ ; https://github.com/iced-rs/iced/releases ; https://tailscale.com/docs/reference/tailscaled

## Audit amendment (2026-12-01)

Retain Iced 0.14.0 as candidate; built-in qr_code, linux-theme-detection, Wayland/X11 and software renderer are available. Upstream accessibility integration remains incomplete; do not claim full screen reader support. Validate actual dependency MSRV, renderer fallback and compositor integration. See ../backend-contract.md and ../../research/linux-iced.md.

## Accepted amendment (2026-12-02): native Wayland only

The project owner approved dropping X11. Keep Rust + Iced 0.14, Tiny Skia and optional WGPU. Remove the X11 feature at the workspace boundary and verify activated Linux feature graphs rather than assuming all transitive X11-related libraries disappear. XWayland is not required by the application. CI uses a private headless Sway compositor with Pixman, Grim captures and a persistent test-only Wayland virtual pointer. Sway is not a product dependency. Preserve the real daemon integration gates and continue independent KDE/GNOME testing. The validated dual-backend baseline remains on development/m2a-readonly at 259b0ed; migration is on development/wayland-only. Lockfile regeneration is a temporary CI step until its reviewed artifact is committed.

Migration validation: d614dbd passed all 14 jobs. Software and GPU feature checks passed; two independently generated lockfile artifacts were byte-identical, with 10 packages removed and no version upgrades. Commit the reviewed lockfile and restore exclusively locked CI. Real Wayland pointer interaction and QR preview passed; native KDE/GNOME and GPU runtime remain separate.
