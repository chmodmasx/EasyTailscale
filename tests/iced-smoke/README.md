# Isolated Iced 0.14 feasibility spike

This nested Cargo workspace is an experiment, not the production GUI. It uses synthetic devices and a reserved .invalid QR URL; it does not link to the core, invoke Tailscale or require privileges.

The initial CI resolves a candidate dependency graph, records its lockfile, then builds using that lockfile. Production GUI dependencies and lockfile integration require successful validation and review. Rust 1.88 is a candidate, not confirmed GUI MSRV. Software renderer is the first target, GPU feature is reserved for subsequent tests. Screenshots from Xvfb exercise an actual X11 window; they do not certify native Wayland. No release or distribution.

The design module contains initial light/dark tokens based on the selected visual reference. The sidebar, connection card and device list are preliminary; final responsive behavior, accessibility, system theme integration, original iconography and native Wayland require further testing.

Sources: https://docs.rs/iced/0.14.0/iced/ ; https://docs.rs/iced/0.14.0/iced/widget/qr_code/struct.QRCode.html
