# Follow-up research: upstream capabilities

Date: 2026-12-01. Desk review; no test tailnet or runtime evidence. Complements the first audit rather than superseding established product requirements.

## Findings

| Area | Upstream evidence | Project decision |
| --- | --- | --- |
| Personal | Pricing lists six users, unlimited user devices, separate tagged and ephemeral resource quotas; Personal is non-commercial. | Core must work without a paid trial; do not hardcode entitlements. |
| Timed access | Custom posture expiry JIT is Premium/Enterprise. Auth key expiry and idle-based ephemeral removal do not expire an enrolled device at an arbitrary deadline. | Keep timed mode separate and gated; manual sharing is not timed. |
| OAuth Apps | GA 2026-10-27; per-tailnet admin registration and secret-based documented flow, same-tailnet users. | Not universal consumer authentication. Keep official login QR/browser. |
| CLI | Source shows AuthURL and BackendState in up JSON notifications, and AuthURL in status. Upstream CLI design favors compatible GA JSON, but up JSON warns of changes. | Read-only first; test released-tag schema and stream framing. No terminal-art parsing or raw output logs. |
| Stable releases | 1.104.7 was published 2026-11-12 and present on stable packages page. | Proposed first reference, not minimum or tested support. Recheck security advisories. |
| Existing Linux apps | Trayscale, Alavai (direct LocalAPI), TailScout; official device web UI and tray. | Differentiate through onboarding and failure recovery, not feature count. No enabling remote web management for the GUI. |
| Taildrop | Public alpha; same-user devices only. | Optional file-transfer feature; do not promise transfer to a guest or another user. |
| Taildrive | Alpha; server support on Linux/macOS/Windows, mobile clients can access. | Separate directory-sharing feature, not Taildrop or automatic remote filesystem access. |
| Headscale | Self-hosted alternative with base networking, registration, DNS, ephemeral nodes, policy and file features. | Separate future capability matrix; never assume cloud-specific features or identical QR/roles. |
| Community projects | Tailscale catalog accepts OSI-licensed maintained projects at its discretion. | License and name clearance still pending; listing is not endorsement. |

## Primary sources (reviewed 2026-12-01)

- https://tailscale.com/pricing
- https://tailscale.com/docs/features/tailscale-accessbot-jit
- https://tailscale.com/docs/features/access-control/auth-keys
- https://tailscale.com/docs/features/ephemeral-nodes
- https://tailscale.com/docs/features/sharing
- https://tailscale.com/docs/features/oauth-apps
- https://tailscale.com/docs/features/oauth-apps/device-provisioning
- https://tailscale.com/changelog
- https://dl.tailscale.com/stable/
- https://tailscale.com/docs/reference/tailscale-cli/up
- https://github.com/tailscale/tailscale/blob/main/cmd/tailscale/cli/up.go
- https://github.com/tailscale/tailscale/blob/main/docs/cli.md
- https://tailscale.com/docs/features/client/device-web-interface
- https://github.com/DeedleFake/trayscale
- https://github.com/alex-poor/alavai
- https://github.com/shreyam1008/tailScout
- https://tailscale.com/docs/features/taildrop
- https://tailscale.com/docs/features/taildrive
- https://headscale.net/stable/about/features/
- https://tailscale.com/docs/reference/tailscale-community-projects

## Remaining evidence gaps

No live enrollment, real QR scan, compatibility test, permissions test, install test, or expiry test has been performed. No minimum Tailscale version established. No specific Polkit helper implementation chosen. Brand clearance and license selection remain open; no code reused from reference apps. Begin core/contracts and CI next rather than repeating unbounded desk audits.
