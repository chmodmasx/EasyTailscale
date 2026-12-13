# Architecture

## Boundary rules

Rust workspace with separate feature crates. app is the composition root. core owns shared contracts and must not depend on presentation, platform or backend crates. UI and design-system own Iced types; no Iced dependency elsewhere. Feature crates depend on narrow contracts rather than other feature internals. Infrastructure implements contracts and translates upstream types into domain values. app wires implementations at startup; optional failures degrade individual features. No global mutable service locator; no circular dependency; no feature-to-feature direct calls by default.

```text
app -> ui -> design-system
app -> feature services -> core contracts
app -> infrastructure adapters -> core contracts
ui -> core view-facing models
```

Dependencies should be introduced only when used. Proposed Iced baseline 0.14.0 (official released version as of 2026-11-30); verify MSRV, native Wayland, fractional scaling, accessibility and rendering before committing to the lockfile. Rust edition 2024. Iced declares Rust 1.88 as its minimum; the resolved dependency graph may require a newer compiler. Use its built-in QR widget and theme detection before adding separate QR or theme dependencies. Tokio, Serde, zbus and Fluent are candidates, not yet added.

## Tailscale boundary

**Frontend first is the binding rule.** See [ADR 0003](adr/0003-frontend-first.md). Consume existing official capabilities instead of duplicating them; justify custom code by a concrete unmet desktop UX or integration need. The official client remains the authority, and the GUI must not imply guarantees it cannot enforce.

Official daemon is source of truth for enrollment and connectivity. Prefer documented CLI operations; isolate any LocalAPI integration behind compatibility checks. Never parse human-readable output as a stable contract without versioned tests. No custom VPN protocol or control server in MVP. Preserve existing daemon state and administrator policy. No direct privilege escalation in UI.

## Storage and privileges

Application preferences may store non-secret local display preferences and stable device references; no copies of daemon keys, passwords, login URLs or auth keys in config or logs. Platform-specific storage should follow XDG conventions. Administrative operations require a narrow, explicit authorization boundary and least privilege; validate requested operations, never accept arbitrary shell commands. Do not automatically alter user operator settings or installed packages. No background service required solely to keep the official daemon connected. Operator permission is host-level, not an application-specific grant; reuse an existing permission and never replace another operator automatically. See the threat model and backend contract.

## Repository layout

crates/ feature boundaries; docs/ decisions, research, product and testing; assets/ original visual material; locales/ translations; packaging/ distro integration; tests/ cross-crate and VM acceptance scenarios. Reserved directories are represented by README files until implementation exists.

## Compatibility and ownership

See ADR 0002 for version/feature support. System-integration owns discovery and service/package abstractions; tailscale-client owns local daemon protocol and version translation; authentication owns enrollment lifecycle; network owns connect/disconnect; devices owns peer inventory. Future sharing/admin or service integrations must be separate modules when implemented, not additional responsibilities in authentication or core. Do not create empty crates for speculative features. Keep core small and avoid a universal backend trait that forces every optional feature into every adapter. App composes capability-specific interfaces and supplies an unavailable implementation where appropriate.

## Desktop feature boundary

The original ui and design-system crates now contain the Iced implementation, activated only by the app desktop feature. The gpu feature adds wgpu while retaining tiny-skia. No Iced dependency is active in core/default builds. A single committed Cargo.lock covers the optional graph; CI uses --locked. The app's explicit --preview flag enables the synthetic presentation scenario; normal startup does not invent a daemon observation. Graphical types stay outside domain contracts. A read-only status worker now reports typed daemon state and health. Profile-scoped inventory and mutation wiring remain pending.
