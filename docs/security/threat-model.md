# Security and privacy boundaries

Status: initial threat model, not a security certification.

| Risk | Required control |
| --- | --- |
| Unauthorized enrollment | Explicit official browser/QR flow, show account and approval status, no secret sharing or authentication bypass. |
| Login URL leakage | Treat as sensitive; memory only, no logs, crash exports or persistent QR cache; no automatic clipboard copying. Clear UI on completion/cancel; remote validity may persist until upstream expiry. |
| Excessive privileges | Unprivileged GUI, reuse existing permission; operator is broad daemon management, not app-only. No replacing other operator, unrestricted helper or arbitrary shell. Explicit administrator consent for any change. |
| Supply chain | Signed distro/official packages; trusted executable and dependency lockfile; review third-party licenses, no download-and-execute onboarding. |
| Unexpected connectivity loss | Do not reset preferences, force reauth or change routes/firewall automatically. Confirm disruptive actions and respect managed policies. |
| Guest access beyond intent | Distinguish device sharing and membership. Never modify ACLs/grants automatically; overlapping grants are additive. Verify scope and expiry before offering timed access. |
| Control outage | Cached policy and connectivity can survive; no claim that remote policy changes take effect instantly when offline. |
| Sensitive diagnostics | Redact auth URLs, tokens, identifiers and addresses as appropriate; opt-in export, no application telemetry by default; distinguish upstream daemon telemetry. |
| Local profile mixing | Scope local preferences and pending operations by active profile; clear stale snapshots when switching. |

Polkit integration is a design candidate, not an implemented feature. Prefer existing Tailscale operator permission when appropriate; if an elevation path is necessary, authenticate the requester and restrict operations to a reviewed allowlist. The helper is not an additional VPN daemon. Never change operator on launch.

References: https://tailscale.com/docs/reference/troubleshooting/linux/linux-operator-permission ; https://tailscale.com/docs/reference/key-secret-management ; https://tailscale.com/docs/reference/coordination-server-down ; https://tailscale.com/docs/features/access-control/grants/grants-explained ; https://tailscale.com/docs/reference/examples/acls

## Follow-up controls

Raw daemon status may contain an authorization URL; redact before any logging, including errors and crash reporting. QR is only displayed for an explicit active onboarding session; open the upstream authorization URL through the user's browser after validating the expected scheme and provider context. Do not implement a custom credential form or embed a shared OAuth secret. No management socket listener on the tailnet, no remote control interface, and no automatic guest invite in the MVP. An existing custom control server must not be silently replaced. For later guest/file features, require explicit recipient selection and a scoped authorization; no implicit broad sharing.
