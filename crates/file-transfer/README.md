# file-transfer

M5 initial domain candidate. Explicit selection and confirmation bind a single file and recipient to an identified Running profile and an independently authoritative Taildrop eligibility catalog. No CLI calls, file reads, remote operations or UI wiring yet. The adapter must independently validate fresh identity/eligibility, regular file and permission checks, bounded execution and cancellation, and report uncertain outcomes without retries. Ordinary inventory is not permission. Receiving files and collision handling are separate gates.

Upstream: https://tailscale.com/docs/features/taildrop and https://tailscale.com/docs/reference/tailscale-cli. Taildrop is not arbitrary peer-to-peer file sharing. No change to tailnet policy.

Next candidate adds explicit inbox retrieval intent, absolute selected destination, profile/capability reconfirmation, Skip by default and optional Rename. No overwrite or auto-drain. Upstream CLI uses exclusive creation for skip/rename. The adapter and fixture separately validate the pinned real daemon; no send/receive UI is enabled until production profile binding and filesystem boundaries are proven.

Run 48987227250: actual CLI transfer/receive collision job 150673403834 passed; target adapter job 150673403504 reported Unsupported because the pinned fixture image is 1.104.7, not 1.106.4. The upstream release-tagged ipnstate.go and file.go in both versions use matching eligibility values (Available=1, Offline=5; offline not a reachability guarantee). Permit only either exact matching numeric client/daemon release, retain dev/unstable rejection, and rerun. Rust adapter tests and send/receive domain gates passed. No live product send or receive command; profile authority, regular-file/directory validation and consent remain mandatory.

An isolated native Iced example exercises synthetic send/receive review and confirmation using the domain types; it never touches the filesystem or daemon. It is not the shipping transfer UI. The example is opt-in, independent of the ordinary desktop and built with the existing Wayland-only Iced graph.
