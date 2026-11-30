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
- Native JIT access is documented as an Enterprise feature; evaluate plan and administrative constraints. Do not promise identical capability to personal/free accounts.
- Exact expiration is a release gate for any advertised timed mode: prove authoritative expiry, resource scope, revocation, failure handling and no impact on pre-existing access. A local timer is insufficient.

Sources: https://tailscale.com/docs/features/ephemeral-nodes ; https://tailscale.com/docs/features/sharing ; https://tailscale.com/blog/jit-access-ga ; https://tailscale.com/docs/use-cases/infrastructure-access/manage-least-privileged-and-jit-access

## Open investigations

Version compatibility of local adapter, minimum supported Tailscale release, official plan limits, Headscale capability differences, and whether temporary sharing can be safely delivered without an extra service for personal accounts. Distinguish machine ownership, account identity, and actual resource permissions in UI.
