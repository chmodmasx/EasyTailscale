# Backend and state contract

Status: proposed implementation contract, audited 2026-12-01. No live tests performed.

## Authority and capability boundaries

The installed daemon is authoritative for local enrollment, profile and running state. Cloud coordination/admin state is separate; no admin credential is required for the MVP. Distinguish available/unsupported/permission denied/unknown; never infer capability from account type or a single command failure. Keep upstream DTOs inside tailscale-client. Use stable peer identifiers scoped by profile and coordination server, not display names or IPs, for local favorites. Never copy daemon state or secrets.

## First adapter

Prefer documented CLI status JSON, version discovery and ordinary connect/disconnect. Capture stdout/stderr separately using structured process arguments (not a shell), bounded output, timeouts and typed errors. Accept unknown JSON fields and map unknown enum values to Unknown; report malformed data, not invented defaults. Resolve a trusted installed executable and verify versions. Do not use debug commands as a required contract. The documented up --json format is explicitly subject to change; test version-specific login events before selecting an adapter. If needed, evaluate local daemon API separately with compatibility tests; do not expose it over a network or treat all endpoints as stable. Keep polling adaptive, cancellable, and pause when not needed; reconcile external changes and profile changes. Do not infer cancellation invalidates upstream login.

## State model

Separate availability (missing/permission denied/unavailable/ready), backend state (NoState/NeedsLogin/NeedsMachineAuth/Stopped/Starting/Running/unknown), health (healthy/degraded/unknown), and peer observations (online/offline/unknown, timestamp). An active profile can be running while coordination is degraded. A peer being online or a Tailscale ping succeeding does not establish access to a particular TCP service. Use explicit, user-initiated checks only for selected authorized peers; no automatic probing of every device. Never label a device revoked solely because it disappeared.

## Mutation semantics

Disconnect retains enrollment; sign out expires login; remote device removal is an administrative action. Closing EasyTailscale must not trigger any of these. Preserve daemon preference changes and existing routes, DNS, SSH, sharing and security settings. Use documented narrow preference operations rather than reset, forced reauth or broad up flags; do not bypass safety prompts. Serialize mutations by active profile and reconcile actual state after success, timeout or cancellation. Switch profiles only after confirmation of impact. Use typed operations, not arbitrary commands, across a privileged boundary.

## References

- https://tailscale.com/docs/reference/tailscale-cli
- https://tailscale.com/docs/reference/tailscale-cli/up
- https://github.com/tailscale/tailscale/blob/main/docs/cli.md
- https://github.com/tailscale/tailscale/blob/main/ipn/ipnstate/ipnstate.go
- https://github.com/tailscale/tailscale/issues/20406
- https://tailscale.com/docs/reference/connection-types
- https://tailscale.com/docs/reference/troubleshooting/network-configuration/tcp-connection-two-devices

## Additional adapter constraints (2026-12-01)

- Treat local CLI version, daemon version and control-plane identity as separate facts; a version string is not proof of a capability. Probe supported read-only operations first; do not change an existing custom socket or login server. If the host uses nonstandard daemon/service configuration, report it rather than repair automatically.
- Start with CLI-only status and enrollment; upstream source shows an AuthURL in structured status and up JSON notifications. Validate against a released tag and actual output before implementing either path. The latter is an event stream, not necessarily one JSON document; test partial chunks and multiple objects. Use a typed enrollment session with start/observe/cancel/reconcile, not an indefinite blocking GUI action. LocalAPI remains a separately tested alternative, not a mandatory second implementation.
- Never write raw status or enrollment stdout to logs: status may contain an active AuthURL. Keep account/profile data scoped to the current snapshot. A completed CLI command alone is insufficient to prove connected state; re-read authoritative status.
- Distinguish connect/disconnect from service start/stop and package install/uninstall. The latter belong to system-integration, not the networking feature. No admin API credential, OAuth app registration, or externally reachable management interface for MVP.
- Treat version or capability failures as actionable states. Do not perform an automatic downgrade or daemon upgrade. Consult ADR 0002 for support policy.

## Initial implementation (M1a)

The core crate exposes independent status and connection-control ports, typed errors, separate daemon availability/state/health/capability and scoped peer observations. The network controller serializes synchronous calls through exclusive mutable ownership, checks the current profile and capability again before mutation, and reconciles after command success or failure. A failed observation invalidates the current snapshot. This is a worker-facing initial contract, not an async runtime or live Tailscale adapter. A real adapter must enforce the expected-profile contract; the preflight check alone is not an atomic upstream guarantee. Enrollment lifecycle is now modeled in authentication; adapter composition, real cancellation and read-only CLI decoding remain pending. No authorization URLs or upstream JSON are included in the snapshot.

## Enrollment reducer

The authentication crate owns a single active local operation with monotonic correlation IDs. It only starts from a ready NeedsLogin observation with explicitly available capability. It does not force reauthentication of a running profile. A worker must validate current state and provider before obtaining a challenge, keep the URL outside the reducer, stop on cancellation, and obtain a fresh authoritative status before reporting completion. Cancellation hides the challenge and blocks overlapping starts until the worker is finished. It does not revoke or undo an upstream authorization; the observed status may be Running. Old callbacks are rejected, a changed known profile requires review, and a successful command without confirmed Running and an identified profile is not treated as connected. No actual CLI or QR implementation yet. One owner must persist until callbacks from its workers have drained; cross-owner generation handling belongs to application composition. ApprovalPending after worker exit is an upstream state, not an active local operation.

## Peer inventory and composition

The devices crate replaces observations atomically at the feature boundary, keyed by stable peer ID within the identified control-server/profile pair. Duplicate or blank IDs invalidate the inventory, without invalidating independent connection status. Only Running snapshots expose peers; stale and unavailable status clear the inventory. No disappearance is labeled revocation. App Session owns the serialized connection controller and updates inventory after refresh, successful commands and rejected commands with fresh observations. It does not expose arbitrary commands or permit mutations through the inventory. Asynchronous event ordering and enrollment worker integration remain future composition work.

## Application operation boundary

Session owns the enrollment reducer, network controller and inventory. An explicit enrollment request re-reads status before issuing a local operation ID. During the active operation, ordinary reads and connection mutations are blocked and the prior inventory hidden; only matching worker events are accepted. Cancellation is local intent, not proof of worker exit or upstream revocation. After matching completion (worker stopped), Session itself reads authoritative status and then releases the gate. An unexpected known profile gates mutations and inventory until explicitly acknowledged against a fresh identified profile. Real worker cancellation, provider capability checks and adapter atomicity remain M2 obligations. Synchronous methods must execute outside the GUI event loop. No challenge URL is accepted by Session.

Connection intents in Session carry the profile identity displayed when the intent was created. Stale UI actions cannot silently target a newly observed profile. If a previously identified enrollment profile cannot be confirmed at final reconciliation (including an unavailable or failed read), keep the review gate until explicit acknowledgement of a fresh profile. Raw snapshots are worker-facing; presentation must use the gated inventory, not snapshot.peers.

## M2a initial read-only boundary

Release-tagged v1.104.7 source confirms status --json supports --peers=false, with BackendState, Health and AuthURL fields. switch --list --json includes id, nickname, tailnet, account and selected, but not the coordination server URL. Do not infer control-server identity from a nickname, DNS suffix or official defaults. The first adapter reads only state and coarse health, discards unknown fields, publishes no peer/profile data and marks mutation capability Unknown. Missing executable and spawn permission errors are distinct; nonzero exits are conservatively Unavailable (no stderr parsing or leakage). Standard /usr/bin/tailscale must be root-owned and not group/world writable. The worker has bounded output and a five-second deadline, no shell, no inherited environment and no privilege escalation. Killing a process is not an absolute OS-level deadline guarantee. Actual LocalAPI provider/profile evidence and consistency checks are a later narrow read-only gate before exposing peers.

Sources: https://github.com/tailscale/tailscale/blob/v1.104.7/cmd/tailscale/cli/status.go ; https://github.com/tailscale/tailscale/blob/v1.104.7/cmd/tailscale/cli/switch.go ; https://github.com/tailscale/tailscale/blob/v1.104.7/ipn/ipnstate/ipnstate.go

The release-tagged LocalAPI profiles handler requires PermitWrite even for GET /profiles/current. A read-only intent does not mean read-only permission is sufficient upstream. Do not automatically grant operator privileges; investigate this gate separately. Normal GUI accepts a narrow typed state/health report from app composition, on a single dedicated worker per explicit read. No adapter dependency in UI, no fake peers or mutations. Preview does not launch the reader.

Upstream v1.104.7 serveStatus requires PermitRead; serveProfiles requires PermitWrite even on GET. The profile list JSON lacks ControlURL; LoginProfile itself includes ControlURL, and Prefs.ControlURLOrDefault may consult system policy. Do not combine uncorrelated profile/prefs/status reads into a supposedly atomic identity. Installed-path integration tests exercise the fixed CLI path as a non-root user and do not change daemon operator rights. Sources: https://github.com/tailscale/tailscale/blob/v1.104.7/ipn/prefs.go and https://github.com/tailscale/tailscale/blob/v1.104.7/ipn/localapi/localapi.go .

Version metadata is an independent diagnostic, not a connectivity gate. The v1.104.7 version.Meta fields majorMinorPatch, daemonLong, isDev and unstableBranch are decoded into bounded numeric release components, never used to infer capabilities or trusted provenance. Separate version queries must not be treated as an atomic status snapshot. Sources: https://github.com/tailscale/tailscale/blob/v1.104.7/version/prop.go and https://github.com/tailscale/tailscale/blob/v1.104.7/cmd/tailscale/cli/version.go .

Next read-only inventory design: investigate a single status response's CurrentTailnet.StableID and Self.ID as an observation scope, distinct from local profile/control-server identity used to authorize changes. Stable IDs must not be interpreted as global across providers, and no observations can authorize mutations. Never merge peer lists across refreshes or persist such a scope as a verified profile. Validate against an enrolled, isolated test network before enabling UI. Upstream LocalBackend.updateStatusLocked populates netmap-related metadata under its lock but engine status is collected earlier; this is not an atomic global observation. Source: https://github.com/tailscale/tailscale/blob/v1.104.7/ipn/ipnlocal/local.go .

The read-only inventory is a new adapter type, not a Profile or the mutation-authorizing Snapshot. It is a complete single-response observation, never merged/persisted. It accepts only Running with nonempty CurrentTailnet.StableID and Self.ID in the current netmap; explicit Peer:null means no peers, absent Peer is malformed. Filters InNetworkMap=false and ShareeNode=true. The latter follows upstream CLI visibility intent. Duplicate wire keys/stable IDs, invalid identities, oversized data and excessive peer count are rejected. Online=false means not reported online, not confirmed unreachable. No service probing or IP/key/account/AuthURL output. The input cap (8 MiB) and peer cap (4096) are initial resource limits, not tailnet quotas. The upstream stable tailnet ID field is newer (capability 148); older/nonconforming control planes may not provide it. Do not synthesize a substitute from DNS name. No GUI activation until enrolled test evidence.

For UI integration, use ReadObservation rather than separately querying status and inventory. Both are decoded from the same bounded response, and neither is used as a mutation-authorizing profile. A failed full command may fall back to a fresh minimal status with inventory error; no peers can be retained from previous reads. A malformed inventory field cannot prevent a valid status report. The full and fallback queries each have a five-second deadline; worst-case read time can approach ten seconds, excluding OS process cleanup. The GUI must keep this off its event loop.

The app now projects ReadObservation into a narrow UI DaemonReport, dropping backend IDs and scope before presentation. A non-running report cannot expose a device list; refreshing clears the previous report. Inventory errors do not hide valid daemon status. Debug output redacts device names. No connection-control capability is activated.

M2b release-specific interactive enrollment transport findings and unresolved mutation identity/permission gates: [enrollment transport review](../research/enrollment-transport-v1.104.7.md). No mutative adapter enabled.

Separate local-daemon intent is deliberately distinct from ConnectionControl. The desktop confirms the current-daemon scope, serializes read/QR/action work, clears stale status, invokes a fixed release-gated mask in the existing unprivileged process and reconciles every outcome. Independent writers can change the current profile; no profile identity CAS or per-device mutation is promised. Existing operator authorization is required and never set by the GUI. No automatic retry or rollback on ambiguous writes.
