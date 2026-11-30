# Product requirements

Status: accepted direction; individual capabilities require verification.

## Core experience

Install a native Linux application, authorize this device with a QR or browser, and discover authorized peers automatically. Support N devices without assuming a designated desktop or server. Discovery is limited to the devices visible under the current tailnet policy; access is not implied by visibility. Do not expose ports or change routes by default.

### Personal device

Default: persistent enrollment using official daemon state. Closing the UI must not disconnect the device. Restarting Linux must preserve enrollment when the daemon is configured to run and policy permits. Show expiry and pending approval as distinct states. No new QR on ordinary reconnects. An optional administrator-controlled no-expiry setting is a separate security choice; never change expiry silently.

### Temporary access

Two separate use cases: temporary membership of a guest device and time-limited access to a selected resource for an authorized person. Candidate presets: 15 min, 1 h, 8 h; durations are proposals, not currently supported. Do not claim a duration unless expiry is enforced outside the GUI, survives UI failure/reboot, and is verified by authoritative state. Existing access and other devices must remain unaffected. If unavailable, explain why and offer the official administrative workflow. No unattended remote control in the initial scope; network access is not remote desktop.

## MVP acceptance

- Onboarding, reconnect, explicit disconnect, device list, browser fallback, and actionable errors without terminal.
- Preserve an existing installation and account; require explicit consent for changes.
- Support approval pending, offline, daemon unavailable, authorization required, revoked, and unsupported capability states.
- Multiple authorized devices, including mixed operating systems with their official clients.
- Light/dark mode, keyboard navigation, localized text, HiDPI, Wayland validation, accessible labels.

## Later features

File transfer, tray, advanced routes, diagnostics, Headscale and service integrations. Prioritize the QR/reconnect experience before these. No promise of feature availability until acceptance tests pass.
