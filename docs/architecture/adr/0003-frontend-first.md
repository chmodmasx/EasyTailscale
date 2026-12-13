# ADR 0003: Frontend first — reuse before reimplementation

Date: 2026-12-13. Status: accepted by the project owner; implementation review pending.

## Purpose

EasyTailscale is an independent, unofficial native Linux graphical frontend for the official Tailscale client. Its purpose is to make private networking between N authorized devices as easy to use as pairing Bluetooth devices, without a terminal for ordinary tasks. The analogy concerns ease of use, not the authentication protocol.

## Binding architectural rule

**If Tailscale already provides a capability, consume it rather than reimplement it. Develop our own components only where necessary for the graphical experience, safe orchestration, or Linux desktop integration.**

- Tailscale owns the tunnel, encryption, connectivity, discovery, identity, authentication, policy enforcement, persistent enrollment and Taildrop transport.
- EasyTailscale owns the native Rust/Iced Wayland interface, onboarding and QR presentation, explicit user intent, device presentation, selectors, progress and error presentation, local display preferences, tray, notifications and desktop integration.
- Prefer documented official CLI interfaces and structured output. Use LocalAPI only when the official CLI cannot deliver a required experience, behind a narrow, tested compatibility adapter. Do not treat debug commands or unstable output as a public stable API.
- Do not introduce a custom VPN protocol, identity provider, control server, privileged daemon, or redundant file transfer/storage engine. An additional component needs a concrete unmet user need, a documented upstream limitation, and a proportional, maintainable design.
- Expand compatibility through verified capabilities and supported versions. Keep existing guards until replacements have passed relevant tests; never downgrade the installed client to accommodate our adapter.
- Preserve modularity; simplify overlapping implementations and speculative abstractions rather than multiplying layers. Keep historical work and evidence in Git; remove redundant active code only after reviewing its callers and validating the replacement.
- Preserve essential security: official authorization and policy, unprivileged GUI, explicit consent, correct target/account context, no silent elevation or changes to the host, no leaking credentials, no overwriting without consent, and truthful outcomes. Never promise atomic profile binding, successful delivery, or rollback unless the interface actually provides it. Revisit excessive guarantees explicitly with their tradeoffs; do not silently remove existing security gates.

## Immediate priority: finish existing Taildrop work

Complete the existing M5 feature before returning to the core backlog. This is a sequencing decision, not permission to expand M5 or make optional transfers a prerequisite for core networking.

Reuse the existing native selectors, transfer UI work, intent/lifecycle handling, and real isolated transfer evidence where useful. Prefer the official file send/receive operations and collision behavior. Do not maintain an independent file engine merely because one was prototyped. Evaluate official progress and cancellation capabilities; report indeterminate progress or uncertain completion when appropriate. Do not claim a simulated preview is a working product feature.

Acceptance: from the actual application, select an authorized recipient and local file, send through the official client, receive into an explicitly selected destination, respect supported collision handling, show truthful errors/progress/cancellation, and verify bytes in an isolated end-to-end test. Missing or unsupported capabilities must degrade cleanly. Keep account/profile safety explicit; the previously identified atomic-profile limitation remains open until a justified design is accepted and tested. No use of real accounts or host configuration changes is authorized by this ADR.

## Next priority: the original product

After closing M5, review the existing implementation against this rule, then prioritize:

1. Simplify the Tailscale adapter and validate broader compatibility.
2. Finish first-launch guidance, official QR/browser authorization, account/network presentation, connect/disconnect/reconnect.
3. Complete device selection, addresses, copying, and user-initiated connectivity checks using official capabilities.
4. Validate ordinary workflows without a terminal on native Wayland, including installation, restart and removal. Finish distribution preparation without publishing until explicitly authorized.

Continue independent changes and CI jobs in parallel when they serve the current priority. Prefer end-to-end acceptance over repeated isolated gates that do not reduce a concrete risk; retain necessary unit, regression, compatibility and isolated integration tests. Reuse approved fixtures and the private KVM lab with its existing trust boundary.

## Scope and precedence

This ADR clarifies the original frontend direction in ADR 0001 and the interface preference in ADR 0002. It supersedes conflicting implementation priorities, not the security boundary, Rust/Iced/Wayland decision, release authorization, or historical test evidence. It does not certify Taildrop, broaden supported versions, select a license, or authorize a release. No runtime changes are made by documenting this decision.
