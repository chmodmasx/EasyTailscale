# Progress and cancellation boundary

The pinned v1.106.4 CLI cmd/tailscale/cli/file.go watches OutgoingFile.Sent
through IPN, scoped to a peer and file name. Terminal progress is only painted
when stderr is a TTY. Local socket bytes can be ahead of actual peer I/O.
The typed Slot progress contract keeps a count separate from completion and
rejects stale or regressing events. The preview explicitly simulates it.

The reviewed mutation API does not atomically bind an expected profile or
operation-specific progress identifier. Do not implement a production send
by inferring authority from a name, IP, peer list, or pre/post status checks.
No production worker or external account changes are enabled. A real transport
needs a reviewed supported profile/operation binding and isolated cancellation
tests; cancel after possible effects is Unconfirmed, not rollback.

Source: https://github.com/tailscale/tailscale/blob/v1.106.4/cmd/tailscale/cli/file.go
