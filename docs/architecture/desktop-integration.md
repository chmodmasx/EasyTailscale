# Desktop integration: tray and notifications

2026-12-10 — candidate policy, not a desktop integration release.

## Decision

Use session D-Bus StatusNotifierItem for the native Wayland tray and
freedesktop desktop notifications for notices. KDE supplies a host;
GNOME must be checked for a compatible host (often an extension).
Do not fall back to an X11 tray or require GTK/Qt for the Iced window.
See [SNI specification](https://specifications.freedesktop.org/status-notifier-item/latest-single/),
[KDE implementation](https://api.kde.org/kstatusnotifieritem.html),
and [Iced 0.14 close requests](https://docs.rs/iced/0.14.0/iced/window/struct.Settings.html).

## Implemented policy

The notifications crate has opt-in, typed redacted notices, first-sample
suppression, unknown-state baseline reset, duplicate suppression,
30-second burst suppression and a no-op sink. No GUI, D-Bus, dependency
or service operation is included. The system-integration crate has an
independent close/restore policy: only explicit opt-in and a confirmed
registered tray host/item permit hiding the window. Loss of registration
while hidden must restore it; explicit Quit always exits only the UI.
These are deterministic policy tests, not runtime proof.

## Next acceptance gate

Select and pin a Rust D-Bus transport after evaluating the locked graph,
Rust 1.88 MSRV, native Wayland and cancellation behavior. Test registration,
watcher loss, host loss, activation and unregister against a private
session bus, then actual KDE and GNOME environments. Notification delivery
must be asynchronous/bounded, with no account names, peers, addresses,
keys or authorization URLs; a transport error must not change VPN state.
No background autostart, persistent worker, implicit login, or mutation
from a tray icon until independently reviewed. Closing the window continues
to exit normally until a usable tray is implemented. A daemon Running
state is not a guarantee of peer reachability.

No new dependencies or changes to normal GUI startup in this candidate.

## Optional session-bus candidate (2026-12-10)

Reuse the already locked zbus 5.19.0, async-io 2.6.0 and futures-lite
2.6.1 in a single optional system-integration feature. No default/core
feature graph change. Notifications contain only the typed Notice text;
unique owner lookup avoids autostart of missing services. The asynchronous
three-second deadline includes session connection and request; a missing
server, unknown outcome and accepted request are distinct. No retry or
claim that the notification was displayed. KDE-compatible watcher discovery
checks the host property, not just the watcher's existence. Discovery alone
never permits hiding the window. No tray item is registered yet.
A private dbus-run-session integration test checks the real notification
method payload and watcher host transitions without invoking a real desktop.
Rust 1.88 locked build, strict lint and actual private bus evidence pending.
No Iced wiring, app behavior or package changes in this candidate.

## Tray registration candidate

The previous private-bus notification and discovery test passed, as did all
17 enrolled jobs, both GUI builds and both compositor jobs. Three jobs
failed only on a shared rustfmt hunk, corrected in this candidate.

A dedicated session connection now exports org.kde.StatusNotifierItem at
/StatusNotifierItem, with a system-theme network-vpn icon. Register only
with an already-owned watcher reporting a host; verify the exact item ID
in the registered-items list. A fresh bounded check detects host loss,
watcher replacement and missing registration. Activate coalesces into a
single local request; secondary activation, scroll and context menu do
nothing. Explicit close closes the dedicated connection. No icon status
updates, menu, window hiding, automatic re-registration or Iced wiring yet.
A private-bus fixture tests registration, actual activation, host/item loss
and connection close. No real KDE/GNOME rendering or focus guarantee.
References: https://specifications.freedesktop.org/status-notifier-item/latest-single/
and KDE plasma-workspace StatusNotifierWatcher/SNI source. Pending CI.

## Experimental native window lifecycle

The preceding private bus registration, activation, host/item loss and
connection-close test passed. Three jobs failed on one rustfmt hunk;
the exact formatter change is included here. No claim of actual KDE tray
rendering yet.

Winit's Wayland visibility and unminimize operations are unsupported:
https://docs.rs/winit/latest/winit/window/struct.Window.html . Iced 0.14
provides a daemon program which survives zero windows:
https://docs.rs/iced/0.14.0/iced/fn.daemon.html . Use explicit window
close/recreation instead of pretending hidden mode works. The opt-in
`experimental-tray` Cargo feature plus `--experimental-tray` argument
wraps the existing GUI model in a separate Iced daemon shell. The default
application, package, preview and experimental IPN path are unchanged.
Only an observed registered host permits closing to tray, and only on
Devices without a pending action/confirmation. Activation recreates a
missing surface, not guaranteed compositor focus. One serial paced
registration check detects loss (1-second pacing plus up to 3-second
request deadline); on loss, drop the item and restore any missing window.
No auto-registration retry, background autostart, notifications or tray
VPN controls. Explicit Quit exits only the UI. A distinct hosted test
uses private D-Bus and headless Sway with a synthetic watcher, checking
no-host exit, surface destruction with live process, activation, host-loss
restore, and normal exit afterwards. All new behavior is pending CI.

## Experimental notification composition (2026-12-11)

Previous candidate c6d6fa9: the native Wayland tray lifecycle job passed
all five scenarios; all 17 enrolled, GUI and compositor jobs passed.
Three jobs failed only on shared rustfmt hunks. These exact changes are
applied in the new candidate. No complete desktop-session claim.

The experimental shell now offers a session-local notification toggle,
disabled by default. The explicit --experimental-tray-notifications launch
argument is an opt-in for the experimental build and repeatable testing.
Only status reads and action reconciliation accepted by the existing model
enter the notification coordinator; stale results do not. QR comparison
reports are deliberately not a direct notification source. The coordinator
maps to fixed typed notices, resets on unknown/transitional observations,
uses monotonic elapsed time, allows one in-flight asynchronous delivery,
suppresses bursts, and never queues or retries old events. Disabling stops
new dispatch but cannot recall a request already sent. No automatic login,
network mutation, new polling timer, background autostart or persistence of
the preference. Default desktop and DEB launcher remain unchanged.

Three deterministic composition tests and a separate desktop-notifications
matrix scenario are staged. The latter reuses the two official enrolled
daemons and synthetic control server in the existing network-none container,
adds a private session bus with two synthetic desktop services, and checks
that actual disconnect/reconnect transitions remain silent by default,
that explicit opt-in delivers the exact fixed Stopped notice while the
window is absent, that repeated reads do not duplicate it, and that UI
exit preserves the actual Running state. Synthetic notification receipt is
not evidence of visual rendering on a physical KDE/GNOME session. Pending CI.

### Notification integration fixture correction (2026-12-11)

Candidate 8e3f8a8 completed 27/28 jobs. All 42 experimental UI unit tests,
all five tray lifecycle markers, core/format/lint, default GUI and compositor
checks passed. The new enrolled notification case failed immediately after
private Wayland startup: the client PID disappeared before its surface
mapped. The two daemons and notification mock were ready. No transition
or delivery check was reached. Raw client diagnostics were not retained.

The harness built experimental-tray, then ran cargo test --features desktop
--test live_desktop before staging target/debug/easy-tailscale-app. Cargo
builds binary targets for integration tests (see
https://doc.rust-lang.org/cargo/commands/cargo-test.html), so this can
replace the experimental executable with the default one, which rejects
the experimental command line. This is a strong fixture hypothesis, not
a confirmed runtime error. Stage the exact built executable immediately,
record its SHA-256 and compile tests with the same selected feature. Add
ldd checks and stage-specific fixed-category diagnostics. The product
code, daemon isolation, assertion criteria and timeouts are unchanged.
Pending corrected run.

## Persistent preferences candidate (2026-12-11)

The corrected 1f9e9b1 candidate passed all 23 jobs, including actual daemon
transitions with notifications off, one Stopped notice while no surface
was mapped, no duplicate, and UI exit preserving Running
(run 48781460572, job 149970685895). This validates synthetic private bus
receipt, not visual display in a physical desktop session.

New managed desktop mode --desktop-settings (experimental-tray feature)
loads versioned non-secret preferences from the XDG configuration base
(absolute XDG_CONFIG_HOME or absolute HOME/.config), at
easy-tailscale/preferences.conf. Only theme, close_to_tray and
notifications are stored. Missing file uses System/false/false; invalid,
future-version or unreadable input is preserved and disables writes.
The app never saves implicitly. An explicit Save preferences operation
writes on one worker with a private temporary file, sync and same-directory
atomic rename. Existing directory permissions are not changed. An ordinary
external edit since load prevents overwrite; simultaneous multi-instance
writes are not transactionally coordinated. Atomic replacement is not a
claim of power-loss durability. Changes are session-local until saved.
The managed mode registers a tray item when available, but closing to tray
requires explicit preference plus the established host/action guards.
Ordinary desktop, preview, IPN and previous tray arguments remain unchanged.
No system configuration or daemon state is read/written by this module.
Five storage tests and two managed desktop startup cases are staged.
The hosted fixture verifies default close, absence of implicit creation,
loaded close-to-tray behavior and no file rewrite. Real user interaction
with Save and full Plasma/GNOME sessions remain separate gates. Pending CI.
Reference: https://specifications.freedesktop.org/basedir/latest/ .

### Actual Save interaction gate (2026-12-11)

Candidate 3e1a416: 26/29 jobs passed; three failed exclusively on the same
four rustfmt hunks. Experimental tray job 149991853694 passed 42 UI tests,
all five tray scenarios, fresh preference defaults and loaded close behavior.
All 18 enrolled jobs passed. The exact four formatter hunks are applied.

The managed preferences controls now use a compact, consistently aligned
toolbar with save feedback on its own row. Existing ordinary/experimental
tray paths are unchanged. The private Sway test reuses the existing
virtual pointer and performs actual toggles and Save on a fresh XDG base,
asserts no implicit write, exact contents and 0600 permissions, restarts,
closes to tray, activates a new native surface, and explicitly Quits
while the watcher is still present. Retains actual before/after screenshots.
This checks close-to-tray and notification selection; theme storage remains
covered by storage tests (not theme mouse interaction in this gate).
No production test hooks, new dependencies, daemon writes or package
publication. Pending hosted CI. Full-session Plasma/GNOME and package
acceptance remain distinct.

### Verified Save candidate and managed package follow-up (2026-12-11)

Commit a938816 passed all 28 jobs: core 48797202872, adapter 48797202926
(four), GUI 48797202931 (two), compositor 48797202944 (two), tray
48797202893 and enrolled 48797202889 (18). The optional session-bus
workflow was not triggered by that commit. Tray job 150025399694 passed
the actual pointer Save, restart and Quit test. Artifact 16528458995 was
downloaded and visually inspected: the initial, dirty and saved captures
show actual content, with a clipped Save preferences label. The reopened
capture is an empty compositor background despite the surface lifecycle
test passing. This is a capture timing deficiency, not proof of a product
rendering failure.

Widen the Save button, keep the explicit-save semantics and use a bounded
rendered-content check in the fixed-size fixture. Select Dark through the
actual sidebar and assert the persisted theme and a dark sidebar sample
both before and after restart; this is a narrow visual regression, not
a full layout or DPI audit. The managed DEB candidate reuses this fixture
with the installed binary and explicit launcher flag. Default preferences,
normal CLI startup, IPN opt-in and daemon permissions are unchanged.
Pending CI for the follow-up. Persisted notification delivery after
restart and complete real desktop acceptance remain separate gates.

### Persistent notification acceptance follow-up

Candidate 17003fc: the integrated DEB and standalone tray acceptance jobs
passed, including real Dark selection, persisted theme, rendered restoration,
preview QR and package removal. Five unrelated jobs stopped during Docker
Hub pulls (HTTP 500 or authentication timeout), before testing product code.
Failed jobs were requested again without repeating successful jobs.

Extend the existing enrolled notification fixture, retaining both original
experimental-mode cases. Reset its private oracle, use a fresh XDG directory,
save notification and tray opt-in via real pointer input, exit, restart the
managed entrypoint without a notification flag, then verify no startup
notice and exactly one Stopped notice from a real daemon transition while
hidden. Restore, explicitly Quit, compare preferences, and confirm the
daemon is Running. This adds no product hooks or production changes.
Pending CI; private bus receipt is not proof of visual desktop delivery.

### Verified managed notifications and package acceptance

Commit 17003fc: all 29 jobs passed after retrying five infrastructure
failures caused by Docker Hub 500/authentication timeouts. Installed DEB
and tray evidence passed. Commit a78c9f5: 23/23 jobs passed; job 150291718017
verified opt-in by native GUI, actual Stopped delivered exactly once while
hidden after restart, and unchanged preferences and Running daemon after
explicit Quit. This closes the persisted notification functional gate in
the isolated fixture. Real visual notification delivery remains separate.

Next candidate uses actual Plasma 6 components on Ubuntu 26.04 hosted CI
in addition to the existing Sway/mock regression. Its virtual compositor
and real shell do not substitute for a full login session or visual
notification and tray-panel verification. Pending CI.

### Parallel development gates

c3c3984 completed all seven workflows; 48908715490 includes genuine
Plasma 6.6.7 SNI registration, KWin close and activation restoration on
Ubuntu 26.04. Add real desktop notification transport acceptance using a
synthetic typed notice, separate from the already verified real-daemon
transition with a private notification oracle. Run a distinct GNOME Shell
headless job without tray extensions, validating native frames and
notification acceptance; no full login session or visible popup claim.
The optional M5 domain is developed in its own branch; no M5 dependency
on the unfinished M4 visual/session gates and no product release implied.

### Independent usability and visual gates

Commit 243d528 completed 32/32 M4 jobs. Ubuntu 26.04 Plasma 6.6.7 and GNOME 50.1 accepted the real typed Rust notification transport. Separate scale matrix checks actual Sway output scale 100/125/150/200%, native logical surface, screenshot dimensions and QR decoding; keyboard-only navigation is its own job and is not screen-reader certification. Separate Plasma visual workflow uses the official Spectacle client without policy overrides, captures before and after one synthetic notification, and retains screenshots for visual review. A changed screenshot is not proof of notification presentation. No existing DEB gate depends on this opt-in capture. Pending CI.

Run 48987410043: all four actual Sway scale jobs passed (100/125/150/200%), QR decode included. Keyboard job failed to navigate despite native Wayland readiness. Iced 0.14 release button.rs handles mouse/touch, not keyboard focus. Add explicit sidebar-only focus traversal (Tab, Shift+Tab, Enter/Space, Escape), visible focus outline, and reuse existing navigation/theme messages; no connection/consent mutation through this new focus path. This is not full keyboard accessibility or screen reader support. Correct Ubuntu package name to kde-spectacle for independent visual capture. Pending CI.

### Second usability/visual follow-up

Commit c42569d passed native compositor, desktop, tray, GNOME, both DEB jobs and enrolled regression workflows; core/adapter formatting required ordering sidebar_focus before views. All four scale jobs passed again. Keyboard artifact 16622826716 contains thirteen byte-identical frames; repeated short-lived wtype processes are not evidence of keyboard delivery on a headless seat. Keep one virtual keyboard alive, require focused surface and wl_keyboard enter/key trace, then require the synthetic QR. Spectacle artifact 16622746794 has no capture; Plasma logged missing PipeWire client.conf/context and volume module. Add actual private PipeWire/WirePlumber to the visual-only fixture, bounded capture logs, no screenshot privilege changes. PipeWire is a likely contributor, not a proven sole cause of the timeout. No product dependency on these test tools.

### Full-session visual evidence (KVM)

The separate private KVM run 49005169271, artifact 16630387019, contains a real native Plasma notification popup after the pinned Rust transport acknowledgement. Captures were inspected directly; notification-after-2.ppm shows the exact synthetic notice and native EasyTailscale settings window. The hosted Spectacle capture experiment remains failed, not a product delivery failure. Full guest serial evidence confirms installation, native frame, tray registration and removal, but the overall job failed on CRLF vs LF marker comparison. Follow-up 56bddb0 retains the raw evidence, adds a strict parser and full-session close/restore tests. This is synthetic notification visual validation, not proof of production opt-in across actual daemon transitions on a full desktop. Existing enrolled mock/private bus tests cover that separate behavior.

### Live transfer page

The ordinary desktop and installed settings shell share a read-only Transfers page. It uses the existing redacted status lifecycle and explicitly reports the profile-bound transport blocker, including when the daemon is Running. No synthetic recipient, file selection, success claim or daemon mutation is exposed. Preview QR keyboard order is unchanged; live sidebar includes Transfers. This is the shipping navigation/status shell, not the production transfer worker.
