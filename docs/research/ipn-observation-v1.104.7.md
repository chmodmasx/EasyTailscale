# Native IPN observation research — pinned Tailscale v1.104.7

## Verified source findings

- [client/local/local.go](https://github.com/tailscale/tailscale/blob/v1.104.7/client/local/local.go): WatchIPNBus opens a context-bound GET on the local socket and decodes a stream of JSON Notify objects; Close closes the response body. This API is explicitly not stable between releases.
- [ipn/localapi/localapi.go](https://github.com/tailscale/tailscale/blob/v1.104.7/ipn/localapi/localapi.go): serveWatchIPNBus requires PermitRead, validates the mask, and flushes JSON notifications. It does not require PermitWrite.
- [ipn/backend.go](https://github.com/tailscale/tailscale/blob/v1.104.7/ipn/backend.go): NotifyInitialState (1<<1) requests state, session ID and a possible BrowseToURL. State values are numeric in this release; do not infer support for other releases. NotifyNoPrivateKeys and NotifyNoNetMap are legacy no-ops here. Notify itself is not a stable API.
- [ipn/ipnlocal/local.go](https://github.com/tailscale/tailscale/blob/v1.104.7/ipn/ipnlocal/local.go): initial state can include the pending URL, subscriptions use bounded queues and a slow consumer can be disconnected.
- [cmd/tailscale/cli/debug.go](https://github.com/tailscale/tailscale/blob/v1.104.7/cmd/tailscale/cli/debug.go): debug watch-ipn uses pretty-printed JSON, --initial also asks for preferences, and peer changes/patches default on. It is not an ideal minimal production transport. The debug localapi bridge can stream HTTP body bytes but its compatibility and process lifetime need separate gates.

## Candidate test, not production transport

The existing pinned upstream Go fixture gains a read-only WatchIPNBus test client, invoked as nobody without operator privileges. It uses the official client, a fixed local socket, NotifyInitialState only and a 75-second context. The isolated root fixture performs explicit stop and reconnect only after the watcher emits the relevant previous state marker. The watcher must observe Running, Stopped, Running on one subscription, then stream termination when the daemon is independently stopped, before the context expires. The final adapter inventory check is independent. Only fixed markers are emitted. No new listener, credentials, dependencies, host mounts or capability additions. The Go client exists only in the CI binary. Pending CI.

## Product architecture and acceptance gates

Keep the current five-second polling fallback until an event path is independently certified. Notifications should invalidate an observation and schedule a fresh bounded status read, not serve as authoritative inventory, authorization or mutation confirmation. Avoid copying full notifications or URLs into UI messages. Never log raw JSON, session IDs, prefs or challenge contents. Maintain one read gate, generation-aware cancellation, event coalescing, bounded reconnect with backoff, daemon loss and recovery, and a low-frequency safety refresh. A notification must never initiate login, elevate permissions or retry a write. Preserve explicit QR URL comparison from a fresh single response.

Evaluate a fixed local CLI stream versus a minimal audited native Unix-socket HTTP transport, considering version compatibility, frame and aggregate bounds, HTTP framing, process cleanup, idle CPU/wakeups, permission failures and reconnects. The current finite process transport wakes every 5 ms; running it indefinitely without measurement could be worse than polling. Do not add a permanent Go sidecar or async runtime as an incidental dependency. Validate the exact chosen Rust transport, not just the upstream Go oracle, before enabling it in normal mode. Real device approval with SaaS, profile identity atomicity, and full Linux sessions remain separate gates.
