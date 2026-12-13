# Product requirements

Status: accepted direction; individual capabilities require verification.

## Core experience

Install a native Linux application, authorize this device with a QR or browser, and discover authorized peers automatically. Support N devices without assuming a designated desktop or server. Discovery is limited to the devices visible under the current tailnet policy; access is not implied by visibility. Do not expose ports or change routes by default. New tailnets can have a permissive default policy; do not equate joining a tailnet with granting access only to a single machine. Show the current account/network before changing an existing enrollment. During first enrollment, account and tailnet selection are handled by the official browser flow; show the confirmed account/network after authorization. Do not claim that local UI can predict the selected account before login. The first device needs an account and each additional device needs authorization; the QR is not offline or peer-to-peer authentication.

### Personal device

Default: persistent enrollment using official daemon state. Closing the UI must not disconnect the device. Restarting Linux must preserve enrollment when the daemon is configured to run and policy permits. Show expiry and pending approval as distinct states. No new QR on ordinary reconnects. An optional administrator-controlled no-expiry setting is a separate security choice; never change expiry silently.

### Temporary access

Three separate use cases: manually revocable cross-tailnet sharing, temporary membership of a guest device, and time-limited access to a selected resource for an authorized person. A manually revoked share is labeled 'shared until revoked', not a guaranteed timed session. Candidate presets: 15 min, 1 h, 8 h; durations are proposals, not currently supported. Do not claim a duration unless expiry is enforced outside the GUI, survives UI failure/reboot, and is verified by authoritative state. Existing access and other devices must remain unaffected. If unavailable, explain why and offer the official administrative workflow. No unattended remote control in the initial scope; network access is not remote desktop. Separate guest enrollment, cross-tailnet device sharing, and timed resource grants. Never show a time selector for a backend that cannot enforce it. Do not promise immediate distributed revocation during control-plane outages.

## MVP acceptance

- Onboarding, reconnect, explicit disconnect, device list, browser fallback, and actionable errors without terminal.
- Preserve an existing installation and account; require explicit consent for changes.
- Support approval pending, starting, stopped, unknown, offline, daemon unavailable, authorization required, revoked (only when confirmed), and unsupported capability states. Distinguish host connected, peer reported online, peer reachable, and specific service available.
- Multiple authorized devices, including mixed operating systems with their official clients.
- Light/dark mode, keyboard navigation, localized text, HiDPI, Wayland validation, accessible labels.

## Later features

Tray and basic diagnostics are early integration features; file transfer, advanced routes, Headscale and service integrations are optional. The core QR/reconnect experience remains the product priority. The owner approved finishing the already-started Taildrop integration first, without expanding its scope, then returning to the core backlog. All features must follow [ADR 0003: frontend first](../architecture/adr/0003-frontend-first.md), reusing official Tailscale operations rather than duplicating them. No promise of feature availability until acceptance tests pass.

## User flows and terminology

- First launch: discover daemon and current profile without mutation; if already connected, go straight to Devices. Otherwise offer install/start/authorize as applicable.
- Add my device: display the official login QR on the new device, browser fallback, pending state, and confirmed network/account. Show a short instruction for adding a second device; no master machine, no per-pair handshake.
- Disconnect is reversible and retains enrollment; reconnect uses the existing profile when valid. Sign out invalidates login and requires reauthorization; remove a device is an administrative action, not a local favorite deletion. Explicitly distinguish hide/forget local display preference.
- Close window never changes connectivity. After reboot respect the last daemon configuration; do not override a deliberate disconnect. Switching profiles is explicit and can interrupt all active connections.
- Use plain language and progressive disclosure: show device name, type if known, availability with freshness, copy address, and optional on-demand connectivity test. Avoid an automatic full-mesh probe or unsupported remote service claims.
- Free personal, non-commercial use is the target baseline, not an entitlement promise. Plan limits and role restrictions are external; do not hardcode numbers or require an admin API token for basic onboarding.

The initial usable release must demonstrate an actual authorized application-level connection between at least two devices (for example an already configured test service), not only device discovery. This is not a promise to install a remote desktop server. See [user journeys](user-journeys.md).
