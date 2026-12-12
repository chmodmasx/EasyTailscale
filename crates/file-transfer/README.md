# file-transfer

M5 initial domain candidate. Explicit selection and confirmation bind a single file and recipient to an identified Running profile and an independently authoritative Taildrop eligibility catalog. No CLI calls, file reads, remote operations or UI wiring yet. The adapter must independently validate fresh identity/eligibility, regular file and permission checks, bounded execution and cancellation, and report uncertain outcomes without retries. Ordinary inventory is not permission. Receiving files and collision handling are separate gates.

Upstream: https://tailscale.com/docs/features/taildrop and https://tailscale.com/docs/reference/tailscale-cli. Taildrop is not arbitrary peer-to-peer file sharing. No change to tailnet policy.

Next candidate adds explicit inbox retrieval intent, absolute selected destination, profile/capability reconfirmation, Skip by default and optional Rename. No overwrite or auto-drain. Upstream CLI uses exclusive creation for skip/rename. The adapter and fixture separately validate the pinned real daemon; no send/receive UI is enabled until production profile binding and filesystem boundaries are proven.
