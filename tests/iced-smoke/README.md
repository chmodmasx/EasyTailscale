# Native Wayland GUI smoke

Run on Ubuntu 24.04 with sway, grim, jq, imagemagick, zbar-tools and fonts-dejavu-core. Run as an ordinary user; no hardware GPU or X server is needed. The private Sway compositor uses headless/Pixman and disables XWayland. The script checks an actual xdg_shell surface and decodes the synthetic QR in both themes. Live daemon interaction uses the separate isolated enrolled fixture with the same compositor module. Historical X11 captures are not part of the target.

```sh
cargo +1.88.0 build --locked -p easy-tailscale-app --features desktop
bash tests/iced-smoke/capture-wayland.sh target/debug/easy-tailscale-app /tmp/easy-wayland-evidence
```
