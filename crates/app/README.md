# app

Composition root for independent services. Session owns local connection, inventory and enrollment coordination. The optional desktop feature launches the native Iced UI, and gpu enables wgpu in addition to tiny-skia. Normal desktop launch reports pending backend integration. Explicit --preview enables synthetic UI cases only; no real Tailscale operations or worker implementation yet.
