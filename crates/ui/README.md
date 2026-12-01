# ui

Iced presentation and application-local view model. Feature `desktop` activates Iced; `gpu` adds wgpu. Normal startup requests a read-only daemon observation, without fake network state. Explicit preview only exposes the synthetic inventory and QR. No daemon or privileged operations in this crate.

Normal desktop mode consumes a presentation-only report with current device rows, no provider IDs, keys or addresses. The report hides inventory on non-running or failed reads. No live connection toggle or enrollment is enabled.
