# ui

Iced presentation and application-local view model. Feature `desktop` activates Iced; `gpu` adds wgpu. Normal startup requests a read-only daemon observation, without fake network state. Explicit preview only exposes the synthetic inventory and QR. No daemon or privileged operations in this crate.
