# Tailscale enrollment and temporary access

Research date: 2026-11-30. Documentation review only; no live tailnet tests yet.

## QR

Official Linux CLI documents QR output for the web login URL. Official QR onboarding uses an identity-provider login on a trusted phone/browser; it can require tailnet selection or separate device approval. QR is a login challenge, not a direct device-to-device trust token. The UX can present a QR or open a browser, track pending authorization and confirm the daemon state. Never store or log the challenge. Test cancellation, expired challenge, incorrect account, approval pending, existing session and reconnection. The adapter's machine-readable event mechanism is still to be selected and verified.

Sources: https://tailscale.com/docs/reference/tailscale-cli/up ; https://tailscale.com/docs/features/access-control/device-management/how-to/set-up-qr-code

## Persistent enrollment

Linux daemon runs independently of the GUI. Standard device key expiry is 180 days by default; admins can configure 1–180 days, or disable device key expiry when appropriate. Device removal revokes its identity. Keeping a device remembered is not equivalent to bypassing authentication policy. Avoid forcing reauthentication over the only available remote connection. Notify before expiry where upstream data is available.

Sources: https://tailscale.com/docs/features/access-control/key-expiry ; https://tailscale.com/docs/how-to/run-unattended ; https://tailscale.com/docs/concepts/node-keys

## Temporary access research

- Ephemeral nodes are short-lived memberships, generally removed after inactivity (documented normally 30–60 min), not a strict wall-clock access grant. Official docs distinguish ephemeral auth keys or memory-only daemon state from standard login. Do not change the host's existing daemon to ephemeral mode.
- Node sharing can restrict a recipient to a particular machine and is subject to access policy; link expiry is not expiry of the accepted share. Admin role is required for sharing/revocation; link-based sharing is beta per upstream docs.
- JIT is a family of mechanisms, not a universal client feature. The documented custom device posture expiry mechanism is available on Premium and Enterprise as of 2026-12-01. Other approaches require separate evaluation; do not infer availability on Personal.
- Exact expiration is a release gate for any advertised timed mode: prove authoritative expiry, resource scope, revocation, failure handling and no impact on pre-existing access. An overlapping allow rule can keep access available; cached policy during a coordination outage may delay changes. No guaranteed timed mode until these limitations are handled and verified. A local timer is insufficient.

Sources: https://tailscale.com/docs/features/ephemeral-nodes ; https://tailscale.com/docs/features/sharing ; https://tailscale.com/blog/jit-access-ga ; https://tailscale.com/docs/use-cases/infrastructure-access/manage-least-privileged-and-jit-access

## Open investigations

Version compatibility of local adapter, minimum supported Tailscale release, official plan limits, Headscale capability differences, and whether temporary sharing can be safely delivered without an extra service for personal accounts. Distinguish machine ownership, account identity, and actual resource permissions in UI.

## Follow-up, 2026-12-01

The QR login URL authorizes the new device into a tailnet via the official browser flow. It is not an invitation to the first computer, a reusable pairing secret, or proof that a peer's service is accessible. Use the native Iced QR renderer for the actual upstream URL; don't parse terminal art. The documented up --json explicitly warns about format changes, even though upstream CLI design guidance favors compatible GA JSON. Do not assume a stable login-event schema: test actual versioned output and cancel/reconcile state. The browser route stays available. Read-only status JSON is the first integration candidate. No access tokens needed for routine enrollment. 

Node-share links: unused links expire in 30 days; accepted shares persist until revoked or otherwise invalidated. Role and tailnet restrictions apply. The sharing invite is not the same as inviting a user into the tailnet. New tailnets can use default allow-all access policies. Do not silently change those policies or grant guest membership as a shortcut for sharing.

As of 2026-12-01, Personal pricing lists up to six users and unlimited user devices for non-commercial use; tagged and ephemeral resources have separate quotas. This is an upstream entitlement, not a promise of unlimited EasyTailscale capacity or perpetual terms. Verify current entitlements before advertising limits. Existing device communication can often continue using cached policy during coordination outage; enrollment and policy updates may be unavailable. A trusted device is not necessarily reachable or a remote desktop server.

Sources: https://tailscale.com/docs/reference/tailscale-cli/up ; https://github.com/tailscale/tailscale/blob/main/docs/cli.md ; https://tailscale.com/docs/features/sharing ; https://tailscale.com/docs/reference/inviting-vs-sharing ; https://tailscale.com/docs/reference/examples/acls ; https://tailscale.com/docs/features/access-control/just-in-time-access ; https://tailscale.com/docs/account/manage-plans/free-plans-discounts ; https://tailscale.com/docs/reference/coordination-server-down


## Clarifications: auth key versus access lifetime

An auth key's expiry limits future enrollment with that key, not the lifetime of an already enrolled node. Ephemeral removal is activity-based, not an exact timer. An accepted share persists beyond the unused invitation's expiry. Use the labels 'shared until revoked' and 'timed access' only for their distinct verified semantics. OAuth Apps (GA Oct 27, 2026) are scoped to one tailnet and require administrator registration; their documented provisioning flow uses a secret, so they are not a universal desktop login replacement. Do not embed OAuth or API credentials. See upstream-capabilities.md for dated sources and the plan matrix.
