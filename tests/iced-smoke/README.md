# Isolated Iced 0.14 feasibility spike

This nested Cargo workspace is an experiment, not the production GUI. It uses synthetic devices and a reserved .invalid QR URL; it does not link to the core, invoke Tailscale or require privileges.

The initial CI resolves a candidate dependency graph, records its lockfile, then builds using that lockfile. Production GUI dependencies and lockfile integration require successful validation and review. Rust 1.88 is a candidate, not confirmed GUI MSRV. Software renderer is the first target, GPU feature is reserved for subsequent tests. Screenshots from Xvfb exercise an actual X11 window; they do not certify native Wayland. No release or distribution.

The design module contains initial light/dark tokens based on the selected visual reference. The sidebar, connection card and device list are preliminary; final responsive behavior, accessibility, system theme integration, original iconography and native Wayland require further testing.

Sources: https://docs.rs/iced/0.14.0/iced/ ; https://docs.rs/iced/0.14.0/iced/widget/qr_code/struct.QRCode.html

## Second X11 run and native Wayland gate

Run 46631260270 compiled and captured four actual windows. QR decoding failed in dark theme (zbar exit 4); inspection of qr-dark.png shows inverted QR cells/background because the widget follows the theme independently of its white container. Explicit black cells and white background now use the public qr_code::Style API; the existing 24px outer padding and 5px cells remain. Both theme decodes must match the exact synthetic URL. Capture all cases even if a QR fails.

A nested Weston X11-backend/Pixman compositor is an efficient native Wayland client gate before full desktop VMs. Client DISPLAY is unset, XWayland is not enabled, and protocol trace must show xdg_surface acknowledgement and wl_surface buffer attachment; screenshot uses the host Xvfb root solely as capture transport. This is not KDE/GNOME or DRM/physical display validation. The test is independent of the X11 capture result and publishes synthetic screenshots and compositor/protocol logs. No credentials or real login links.

Sources: https://docs.rs/iced/0.14.0/iced/widget/qr_code/struct.Style.html ; https://manpages.ubuntu.com/manpages/noble/man1/weston.1.html ; https://manpages.debian.org/bookworm/zbar-tools/zbarimg.1.en.html
