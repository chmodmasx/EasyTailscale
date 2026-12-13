# file-transfer

M5 initial domain candidate. Explicit selection and confirmation bind a single file and recipient to an identified Running profile and an independently authoritative Taildrop eligibility catalog. No CLI calls, file reads, remote operations or UI wiring yet. The adapter must independently validate fresh identity/eligibility, regular file and permission checks, bounded execution and cancellation, and report uncertain outcomes without retries. Ordinary inventory is not permission. Receiving files and collision handling are separate gates.

Upstream: https://tailscale.com/docs/features/taildrop and https://tailscale.com/docs/reference/tailscale-cli. Taildrop is not arbitrary peer-to-peer file sharing. No change to tailnet policy.

Next candidate adds explicit inbox retrieval intent, absolute selected destination, profile/capability reconfirmation, Skip by default and optional Rename. No overwrite or auto-drain. Upstream CLI uses exclusive creation for skip/rename. The adapter and fixture separately validate the pinned real daemon; no send/receive UI is enabled until production profile binding and filesystem boundaries are proven.

Run 48987227250: actual CLI transfer/receive collision job 150673403834 passed; target adapter job 150673403504 reported Unsupported because the pinned fixture image is 1.104.7, not 1.106.4. The upstream release-tagged ipnstate.go and file.go in both versions use matching eligibility values (Available=1, Offline=5; offline not a reachability guarantee). Permit only either exact matching numeric client/daemon release, retain dev/unstable rejection, and rerun. Rust adapter tests and send/receive domain gates passed. No live product send or receive command; profile authority, regular-file/directory validation and consent remain mandatory.

Run 48987654778 passed both real Taildrop candidate discovery and actual CLI transport/collision gates on the pinned 1.104.7 fixture; run 48987654735 passed adapter checks, 48987654791 passed domain, 48987654716 passed desktop diagnostics. The separate synthetic UI branch f481abb passed run 48987881567.

### Production mutation boundary

Reviewed upstream v1.106.4 `ipn/localapi/localapi.go` (serveProfiles) and `feature/taildrop/localapi.go` (serveFilePut, serveFiles). Even GET current profile requires PermitWrite. file-put requires PermitWrite, resolves a stable node ID against the current FileTargets, and has no expected-profile precondition; file retrieval/deletion likewise has no expected-profile argument. Checking before dispatch cannot eliminate a concurrent external profile switch. IPN progress or a post-check does not establish an atomic profile binding. Do not enable product sends/receives by weakening the confirmed-profile contract. A stable upstream conditional operation or an explicitly reviewed different threat model is necessary. No sudo, operator changes or raw profile/credential logging.

New pure lifecycle slot consumes confirmed intents, serializes one operation, supports one cooperative cancellation request without claiming remote rollback, and ignores stale completions. Accepted means authoritative transport acknowledgement, not a human recipient reading a file; partial/uncertain results require user reconciliation. No automatic retry. No production worker is attached.

An isolated native Iced example exercises synthetic send/receive review and confirmation using the domain types; it never touches the filesystem or daemon. It is not the shipping transfer UI. The example is opt-in, independent of the ordinary desktop and built with the existing Wayland-only Iced graph.

The preview composes the tested lifecycle Slot with synthetic manual worker completions. While running/cancelling, selection and review are disabled; cancellation does not release the slot. Completion buttons are fixture-only and never report an actual file transfer. No production transport or automatic retry.

The combined preview now uses native file/folder selection instead of fixed paths, invalidates review before each chooser request, and rejects stale picker results. Only synthetic recipient and simulated transfer events are permitted; a selection never opens or reads a file. Explicit real-dialog validation remains separate.

A pure outgoing-event binding now consumes a confirmed send Work and binds its local job and recipient to a caller-generated multipart operation ID. Foreign, stale and regressing byte events are rejected; full byte count and cancellation still cannot manufacture acknowledgement. This is not a transport adapter and no API call, file read or product dispatch is enabled. The caller must create a fresh ID for each request and establish atomic profile authority before dispatch.

### Frontend-first cleanup (2026-12-13)

ADR 0003 selects the official Taildrop CLI for the existing integration. The isolated unprivileged roundtrip (run 49073631012) verified skip/rename and exact received bytes. The experimental local-fs implementation and its exclusive tests are removed from the active tree; the previous candidate f8402d9639632eb7ccbcb08cebcc0849a37688f2 preserves them in Git history. Neither was used by the installed desktop. Keep native selectors, intent/lifecycle handling and relevant tests. The official CLI may have partial local effects if interrupted; do not claim anonymous atomic staging, verified durability or rollback. The GUI still does not dispatch transfers; profile scope and actual UI wiring remain open. No private runner or host change.
