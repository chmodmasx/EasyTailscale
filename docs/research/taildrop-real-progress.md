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
