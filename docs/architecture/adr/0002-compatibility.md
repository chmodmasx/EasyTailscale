# ADR 0002: compatibility, capabilities and upstream release policy

Date: 2026-12-01. Status: proposed technical decision; no runtime support certified.

## Decision

Use the official installed CLI as the initial adapter and daemon as authority. Start with read-only status; validate enrollment events and narrow mutations later. LocalAPI is an optional independently tested adapter if CLI limitations materially affect UX. No custom tunnel, custom auth server, API tokens, or bundled upstream daemon for the MVP. Treat upstream version and feature availability separately, including distribution builds and custom coordination servers.

## Initial verification matrix (not a support promise)

| Case | Purpose |
| --- | --- |
| Official stable 1.104.7, published 2026-11-12 | First reference for source and integration; recheck latest security release before testing. |
| Previous stable series, patched release | Detect contract drift; select concrete version after security review. |
| Distro-provided version | Check packaging and actual feature availability, not just version number. |
| Unknown/newer or unsupported version | Verify graceful read-only fallback and disable unverified mutations. |
| Headscale | Separate future integration; preserve existing configuration, no automatic conversion. |

Do not infer support from a passing build or source review. Record exact upstream version, release tag, distro, daemon/CLI pairing and fixture provenance. Set a minimum supported version only once required flows are tested. Reject malformed or ambiguous responses without changing network configuration. Security updates take precedence over keeping an old test baseline; no automatic downgrade. A release may be withdrawn for a specific platform, so consult changelog and package availability.

## References

- https://tailscale.com/changelog
- https://tailscale.com/docs/reference/tailscale-client-versions
- https://pkgs.tailscale.com/stable/
- https://tailscale.com/docs/reference/tailscale-cli
- https://github.com/tailscale/tailscale/blob/main/docs/cli.md
- https://github.com/tailscale/tailscale/blob/main/cmd/tailscale/cli/up.go
- https://headscale.net/stable/about/features/
