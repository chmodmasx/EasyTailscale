# ADR 0001: Rust, Iced and official Tailscale daemon

Status: accepted product direction, implementation pending.

Use a Cargo workspace, native Iced frontend and the official daemon instead of reimplementing Tailscale. Isolate backend, presentation, privileges and features so the UI can be replaced and feature failures cannot silently change networking. Treat Iced 0.14 as candidate baseline pending tests. No third-party account service, custom tunnel, global API credential or proprietary visual assets in MVP.

References: https://iced.rs/ ; https://github.com/iced-rs/iced/releases ; https://tailscale.com/docs/reference/tailscaled
