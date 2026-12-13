# Real Taildrop progress and cancellation fixture

The pinned upstream client uses a single-file PushFile request and subscribes
to actual OutgoingFiles events from the IPN bus. In the disposable two-daemon
network-none fixture, exactly one synthetic target and unique fixed filenames
are required before dispatch. The test observes a nonterminal positive byte
count and stable operation ID, checks actual successful HTTP acknowledgement
and byte-for-byte inbox contents, then interrupts a second paced transfer and
checks that its request returns without acknowledgement and its inbox has no
completed file. No claim that partial bytes were rolled back.

Both reviewed daemon versions resolve the current FileTargets inside the
mutation handler, without an expected-profile parameter. Multipart requests
can carry a client-created operation identifier, but do not establish atomic
profile identity. Further, the reviewed singleFilePut implementation publishes
Finished/Succeeded after serving the reverse proxy, so that bit alone is not
proof of HTTP success or received bytes.

This is a test-only official transport oracle, not a production Rust worker.
It does not waive the existing profile-identity requirement. Production
dispatch remains disabled; actual receive/download safety is a separate
gate. The fixture cannot use arbitrary user paths or destinations.

## Frontend-first correction (ADR 0003)

Reuse the existing official CLI roundtrip rather than building a second transfer
or filesystem engine. The previous CLI roundtrip ran as root; the revised
gate runs the same send, collision skip, rename and exact-byte checks as the
unprivileged fixture operator on both disposable daemons. The setup-only
operator grants remain confined to the existing network-none container; the
product must not grant operator permission itself. Results are pending CI.

The documented CLI supports explicit file send, one inbox-batch receive into
a chosen directory, and skip/rename collision handling. A successful receive
command does not mean a particular file was present. A failed or cancelled
batch may have partial local effects; no automatic retry or rollback claim.
The CLI's terminal progress output is not a stable structured API. Use an
indeterminate progress indicator unless an authoritative, correlated count
is available. The official CLI does not establish atomic profile binding.
Do not silently relax the existing profile requirement, and do not expose
live transfer controls until their actual scope and authorization are resolved.
See [ADR 0003](../architecture/adr/0003-frontend-first.md).
