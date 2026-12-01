# User journeys and initial scope

Date: 2026-12-01. Proposed product acceptance scenarios. The aim is a native desktop experience that requires no terminal or documentation for normal use, not a full admin console.

## First device

1. Launch; inspect installed daemon and current state without mutation.
2. If already connected, show Devices. If missing, offer a supported installation path with explicit system authorization. If unavailable/unsupported, explain and link the official instructions.
3. If authorization is required, offer the official QR or browser. Let the provider handle identity and tailnet choice; display the confirmed account/network afterward. Handle pending approval distinctly.
4. Show current device and authorized peers, or an empty state with instructions to add another device.

## Device N

Install/open a compatible client on each additional computer. Authorize it into the intended tailnet. No designated master, no pairwise secrets, no assumption that all peers are visible or mutually authorized. For an existing enrolled device, reconnect without another QR while its identity is valid. Account mismatch must be visible; do not silently switch profiles.

## Access a device

Select an authorized peer; show name, address and observed availability. Offer copying the address, a user-initiated connectivity check, and later an explicitly configured service action (SSH/RDP/VNC/file manager). The MVP acceptance test includes a working connection to an existing authorized test service. The GUI must not imply a remote desktop session exists or silently enable a server, ports or unattended screen control. An integrated desktop viewer/host, if desired, is a separate product decision and module.

## Personal versus shared

- Personal enrollment is persistent while upstream policy permits.
- Cross-tailnet sharing, when supported, is explicitly 'shared until revoked'. A recipient does not automatically become a member of the entire network.
- Exact-duration sharing is a separate optional feature gated on plan, permissions, actual expiry and failure tests.
- Ephemeral membership is not a synonym for time-limited access.

## Experience acceptance

Test on a fresh host, an existing configured host, and a second/third device. Ordinary connect/disconnect, reconnect, and QR onboarding must not require a terminal. Prefer one primary action per screen, no repeated password prompts for ordinary reconnect, progressive disclosure, and actionable errors. Closing the window is not disconnecting. Do not require a tray to use the app. Keyboard, light/dark, fractional scale and native compositor behavior must be verified. No fabricated online or service-availability states.

## Non-goals for first release

Own identity provider, own coordination server, management API credentials, automatic policy edits, full remote desktop host/client, general VPN manager, file sync, and unconditional timed-access guarantees. Existing upstream tray/web UI, Trayscale, Alavai and TailScout are feature references, not assets or code to copy without license review.
