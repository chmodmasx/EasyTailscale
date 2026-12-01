# Desktop GUI graphical regression tests

The isolated feasibility executable was validated in run 46634001958, then migrated into the original ui/design-system crates. The capture scripts now launch the workspace desktop executable with explicit --preview. Normal startup does not display synthetic peers or a working connection. Preview uses only example.invalid and synthetic devices; no real daemon calls.

X11 and native Wayland/Weston capture paths verify both themes and exact QR payloads. No desktop VM, real enrollment, physical GPU or accessibility certification is implied. wgpu build is a separate gate. Root Cargo.lock incorporates the validated candidate graph; builds use --locked.

Run from the repository root: cargo build --locked -p easy-tailscale-app --features desktop
