# M2b: interactive enrollment transport review

Scope: pinned official release v1.104.7 and documented QR enrollment; no live mutations enabled by this research.

## Evidence

- https://github.com/tailscale/tailscale/blob/v1.104.7/cmd/tailscale/cli/up.go — upOutputJSON, runUp, printDeviceApprovalInfo, printUpDoneJSON.
- https://github.com/tailscale/tailscale/blob/v1.104.7/ipn/localapi/localapi.go — serveLoginInteractive, serveStart, serveProfiles.
- https://tailscale.com/docs/reference/tailscale-cli/up
- https://tailscale.com/docs/features/access-control/device-management/how-to/set-up-qr-code
- https://tailscale.com/docs/reference/troubleshooting/linux/linux-operator-permission

## Findings and proposed acceptance gates

The CLI emits pretty-printed JSON objects, not JSON lines, including AuthURL and optional QR image, BackendState, and Error. The code can emit authorization, approval pending and final Running records; an error, cancellation, or timeout is not equivalent to a reverted registration. A replacement URL must supersede the previous challenge. A CLI watcher may be cancelled independently of the daemon. Use a fresh final status read, as already required by Enrollment. Never retain or log raw JSON or Error strings.

Iced can render a QR from the approved URL; the base64 image is unnecessary. Parser/transport tests must cover chunk boundaries, multiple records, duplicate fields, unexpected text or truncation, bounded messages/output, cancellation and stale callbacks. Do not treat an arbitrary status AuthURL as a challenge for our active operation. Approval pending must be distinct from connected.

The official QR journey authorizes the device in the user's browser, possibly selecting a tailnet and requiring administrator approval. No custom identity provider or per-peer pairing secret.

Both LocalAPI login-interactive and start require PermitWrite. Existing operator permissions are broad; no automatic permission grants, no sudo prompt hidden in background and no arbitrary command dispatch. A fresh preflight read alone cannot atomically bind a CLI mutation to an expected profile in the presence of an independent writer. Existing Session and ConnectionControl contracts must not be weakened to accommodate the CLI. Investigate profile-aware, narrow operations and explicit permission UX before activating a worker. No production authorization URL or credential is required in automated unit tests.

## Next work

Isolated tests can exercise the parser and reducer without SaaS accounts. A controlled official upstream interactive fixture may verify lifecycle handling but is not evidence of real SaaS sign-in. Real QR enrollment and persistence require an explicitly authorized test account/environment later. Keep test control-plane hooks entirely separate from the production client. No release or privilege changes.

Initial parser implemented in tailscale-client/enrollment_stream.rs. It bounds frames (64 KiB), aggregate bytes (256 KiB) and events (32), accepts multiple pretty-printed records across chunks, drops QR/error payloads, redacts challenge Debug and accepts only the literal official HTTPS login host/path with restricted opaque token characters. Custom providers and unrecognized URL variants deliberately unsupported pending evidence. RunningReported is not a successful enrollment; EOF validates framing only. Caller must clear displayed challenges on failure/cancel/exit. No command worker or GUI login action is enabled. Exact stream compatibility still needs real authorized enrollment evidence.

Internal process transport candidate uses a bounded nonblocking stdout stream and cancellation checks, discards stderr, distinguishes never-started, confirmed reaped and unconfirmed cleanup. Existing read-only commands reuse it. A later enrollment worker must never report completion for Unconfirmed; callback execution must be bounded and worker ownership maintained. No public arbitrary executable API or real enrollment spawn is exposed. See https://doc.rust-lang.org/std/process/struct.Child.html for the explicit wait/kill contract.

## Mutation boundary: additional source audit

The pinned CLI login command invokes SwitchToEmptyProfile before runUp, so it is not interchangeable with enrolling the currently selected NeedsLogin profile. runUp can pass a full UpdatePrefs object to Start; its bare-up shortcut and down command use masked WantRunning changes, but neither carries a compare-and-set expected profile. LocalAPI PATCH prefs likewise accepts MaskedPrefs without an expected profile precondition. GET prefs needs PermitRead, while profile enumeration/current identity needs PermitWrite; separate reads do not establish an atomic identity. No evidence of a profile-bound conditional mutation in these examined paths. Keep mutation capability Unknown/Unsupported until a safe product contract is established. Do not auto-switch or create profiles, modify defaults, or pretend a preflight check is atomic. Consider explicit current-daemon intent as a separate product decision, not a silent weakening of the existing profile-bound contract.

Sources: https://github.com/tailscale/tailscale/blob/v1.104.7/cmd/tailscale/cli/login.go ; https://github.com/tailscale/tailscale/blob/v1.104.7/cmd/tailscale/cli/up.go ; https://github.com/tailscale/tailscale/blob/v1.104.7/cmd/tailscale/cli/down.go ; https://github.com/tailscale/tailscale/blob/v1.104.7/ipn/localapi/localapi.go .

WorkerExit is now explicit at the app lifecycle boundary. Unconfirmed cleanup retains the active gate and rejects late chunks; a later confirmed reaped result from the same worker owner is required for reconciliation. This remains a producer contract, not proof from the type alone. Production worker wiring and permission semantics remain pending. No command activation.

## Explicit read-only pending authorization

Pinned LocalBackend.updateStatusLocked sets AuthURL from b.authURL when not Running; status JSON exposes it to readers. This permits a distinct user-requested passive lookup (NeedsLogin only, official URL validated by shared AuthChallenge constructor). Do not confuse an existing authorization with an operation-scoped enrollment challenge. No start, login, profile write, or automatic open. Desktop receives a redacted payload only for the explicit request, turns it into a QR, and locally hides it after 45 seconds or on leaving the page. A local display timeout does not revoke the remote URL or confirm its validity. Custom provider URLs are rejected. This is a useful partial path, not a first-time zero-terminal enrollment solution. Existing Session mutation contract remains unchanged. Sources: https://github.com/tailscale/tailscale/blob/v1.104.7/ipn/ipnlocal/local.go ; https://tailscale.com/docs/features/access-control/device-management/how-to/set-up-qr-code .

## Official Linux GUI comparison

Pinned client/systray/systray.go uses LocalAPI EditPrefs with only WantRunningSet and WantRunning for the Connect/Disconnect menu and opens BrowseToURL in a non-root session. It separately switches profiles and reports missing operator permissions. This is daemon-current intent, not an atomic expected-profile operation. The documented systray is beta; the official web interface also has management authentication and may expose a listener. Neither changes the existing EasyTailscale profile-bound mutation contract. Candidate product direction: a separately named, explicitly confirmed *local daemon sign-in* intent, only if a narrower authorization and clear concurrent-profile semantics are approved. Do not describe that as profile-bound compare-and-set; do not start a management listener or change operator automatically. Existing pending QR remains read-only. Sources: https://github.com/tailscale/tailscale/blob/v1.104.7/client/systray/systray.go ; https://tailscale.com/docs/features/client/linux-systray ; https://tailscale.com/docs/features/client/device-web-interface .

## Narrow device-scoped intent implementation

The official systray's masked WantRunning operation is now implemented in local_intent.rs, separate from ConnectionControl. It accepts explicit local daemon intent only, requires matching numeric v1.104.7 client/daemon and nondevelopment client, verifies existing write-access via the upstream profile-list read, rechecks allowed current backend state, and invokes only the fixed CLI debug LocalAPI PATCH prefs mask. This uses the official CLI transport instead of a handwritten HTTP stack. The debug bridge is release-specific; the numeric gate is not provenance. Nonzero permission probe does not prove 403. A rejected or interrupted write is unconfirmed, never retried automatically. No identity CAS is claimed. Existing preferences and configured provider are not replaced by the app. No GUI action until real gates pass. Initial enable may not generate an interactive challenge if the current preferences/control state do not permit it; test separately. See upstream cmd/tailscale/cli/debug.go, ipn/ipnlocal/local.go setPrefsLocked and client/systray/systray.go.
