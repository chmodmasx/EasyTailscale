# Architecture

## Boundary rules

Rust workspace with separate feature crates. app is the composition root. core owns shared contracts and must not depend on presentation, platform or backend crates. UI and design-system own Iced types; no Iced dependency elsewhere. Feature crates depend on narrow contracts rather than other feature internals. Infrastructure implements contracts and translates upstream types into domain values. app wires implementations at startup; optional failures degrade individual features. No global mutable service locator; no circular dependency; no feature-to-feature direct calls by default.

```text
app -> ui -> design-system
app -> feature services -> core contracts
app -> infrastructure adapters -> core contracts
ui -> core view-facing models
```

Dependencies should be introduced only when used. Proposed Iced baseline 0.14.0 (official released version as of 2026-11-30); verify MSRV, native Wayland, fractional scaling, accessibility and rendering before committing to the lockfile. Rust edition 2024. Tokio, Serde, zbus, Fluent and QR library are candidates, not yet added.

## Tailscale boundary

Official daemon is source of truth for enrollment and connectivity. Prefer documented CLI operations; isolate any LocalAPI integration behind compatibility checks. Never parse human-readable output as a stable contract without versioned tests. No custom VPN protocol or control server in MVP. Preserve existing daemon state and administrator policy. No direct privilege escalation in UI.

## Storage and privileges

Application preferences may store non-secret local display preferences and stable device references; no copies of daemon keys, passwords, login URLs or auth keys in config or logs. Platform-specific storage should follow XDG conventions. Administrative operations require a narrow, explicit authorization boundary and least privilege; validate requested operations, never accept arbitrary shell commands. Do not automatically alter user operator settings or installed packages. No background service required solely to keep the official daemon connected.

## Repository layout

crates/ feature boundaries; docs/ decisions, research, product and testing; assets/ original visual material; locales/ translations; packaging/ distro integration; tests/ cross-crate and VM acceptance scenarios. Reserved directories are represented by README files until implementation exists.
