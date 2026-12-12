# Packaging

Plan: native DEB first, then RPM, Arch and AppImage; assess Flatpak host integration separately. No package scripts or privileged installation until reviewed and tested.

## Installation boundary

Reuse a compatible installed daemon. Prefer the distribution's signed package or documented official signed repository; verify distro support, package provenance and explicit admin consent. Do not pipe network content into a shell, bundle a second daemon, change repository trust or remove an existing installation silently. AppImage is a UI distribution format, not a substitute for installing tailscaled; the host service remains separate. Do not remove Tailscale, its state or account when uninstalling EasyTailscale by default. DEB first is a proposed sequencing choice; confirm supported distro matrix with tests. See docs/security/threat-model.md.

## Updates and host variants

EasyTailscale and Tailscale have independent release lifecycles. Never pin the host daemon to an obsolete security release, downgrade it, or change its package repository as an automatic repair. The official Linux documentation supports distribution-specific package managers. First native packaging target is a proposed DEB on Ubuntu/Debian-family systemd hosts; verify specific distributions and architecture before declaring support. Keep root-managed files separate from user preferences; installing/removing the UI must not unexpectedly stop, enable, reset, or uninstall an existing VPN. Non-systemd hosts, custom sockets and immutable distributions require capability-based handling; no blanket Linux support claim.

## Internal Ubuntu 24.04 amd64 candidate (2026-12-10)

The `deb/` directory now contains a development-only binary package builder,
launcher and hosted CI acceptance test. The builder derives linked library
relationships with dpkg-shlibdeps and explicitly adds Wayland/font runtime
libraries. It uses the workspace version translated to Debian pre-release
ordering (0.1.0~alpha.0), and packages only the native software-rendered
GUI, desktop launcher and README. Tailscale is suggested, not required or
installed automatically: the UI must also handle a missing daemon.
No maintainer scripts, privileged helper, daemon, repository configuration,
setuid files or automatic service operations are included. The placeholder
maintainer address is intentionally non-deliverable; replace it and complete
license/copyright, naming, icon and release review before distribution.

CI builds on Ubuntu 24.04 with Rust 1.88.0 and the existing locked graph,
checks package contents and ownership, installs the package in a disposable
hosted runner, launches the installed binary as an ordinary user on headless
native Wayland, validates preview QR decoding, removes the package and
compares Tailscale package/service status before and after. This is not
full-desktop or existing-enrolled-state acceptance. No binary artifacts
are published; only test evidence is retained. Pending CI; no support or
release claim. A separate private full-system install/removal gate remains
required.

References: [Debian package relationships](https://www.debian.org/doc/debian-policy/ch-relationships.html),
[desktop entries](https://www.debian.org/doc/debian-policy/ch-opersys.html).

### Internal package evidence

Commit `a37f0d55b3c327536a85c69390addc61e9dd8552` passed the hosted
[DEB acceptance job](https://github.com/chmodmasx/EasyTailscale/actions/runs/48633298056),
including dpkg installation, root-owned non-setuid executable, all four
native Wayland preview surfaces, both QR decodes, removal and identical
before/after Tailscale service/package observations. Artifact 16450157194
retains evidence. The ELF executable was 32,587,304 bytes; libc6 >= 2.39
is required by this build. This is not a release, not a full desktop or
existing-enrolled-state test, and does not imply compatibility with older
Ubuntu/Debian distributions. All five additional core/adapter jobs passed.

### Managed desktop package candidate (2026-12-11)

The next internal package builds the already locked experimental-tray
feature (including desktop), checks its active graph for X11 dependencies,
and stages the exact binary before packaging. The desktop entry explicitly
uses --desktop-settings; bare invocation, preview and IPN behavior are
unchanged. The package still contains only the UI, launcher and README,
suggests rather than installs Tailscale, and has no maintainer scripts.
Session D-Bus is optional at runtime: the transport talks directly to the
existing session bus, not a package-spawned service. The hosted test installs
the package, verifies the exact launcher and installed executable, runs
the original preview/QR regression and the existing private-bus managed
window lifecycle from the installed binary, then removes the package and
compares daemon observations. No binary artifact is published.
Pending CI. This does not yet prove enrolled-state preservation in a full
system or visual notification delivery on Plasma/GNOME.

### Ubuntu 26.04 and Plasma 6 candidate

Commit 17003fc completed all 29 jobs after retrying the five transient
Docker Hub failures. The DEB installed/previewed/removed successfully,
including actual pointer-driven Dark, Save and rendered tray restoration
(run 48863899230). Candidate a78c9f5 passed all 23 triggered jobs, including
real daemon Stopped notification after managed preference Save and restart
(run 48872293314, job 150291718017).

Build the same locked source independently on Ubuntu 24.04 and 26.04
hosted runners; do not imply that the two ELF builds are byte-identical or
that a 26.04 build supports 24.04. Retain OS and package version evidence.
On 26.04 additionally start actual KWin 6 and Plasma shell on a private
virtual Wayland display with a private session bus and isolated home.
Require the real watcher/host, actual notification service discovery,
exact application PID/item registration, a rendered native frame,
KWin close, process retention and SNI activation followed by a new frame.
The notification discovery is not proof of app notification delivery;
activation is direct D-Bus, not a physical panel click. This is not a
complete login-manager/session or pixel/DPI acceptance test. No test
changes the host daemon or publishes a binary. Pending CI.

### Ubuntu 26.04 first acceptance result

Run 48905114279: Ubuntu 24.04 fully passed. Ubuntu 26.04 compiled the
locked graph, built a 6,672,612-byte DEB (libc6 >= 2.43), installed it,
passed all four native previews, both QR decodes, and the private-bus
managed preference and tray lifecycle. Cleanup removed the package.
The actual Plasma fixture failed before compositor startup because
plasmashell --version initializes Qt's Wayland client platform and the
Wayland socket did not yet exist (job 150405895192, exit 134, artifact
16586671196). Move that invocation after KWin readiness and scope the
Qt client platform to the clients, not the virtual compositor. No product
changes or weakened assertions. Real Plasma integration remains pending.

### Plasma session activation follow-up

Run 48905870104: the 24.04 job passed; 26.04 again passed build,
installation, QR and private-bus lifecycle. KWin and plasmashell 6.6.7
started, but the shell aborted desktop loading because ActivityManager
failed to initialize its Qt platform (artifact 16585243433). The private
session bus was created before the fixture exported its isolated runtime
and display; activated services likely inherited stale values. Update
only the private bus activation environment after KWin readiness, set
standard Plasma session/menu variables, explicitly require the genuine
ActivityManager name owner before loading Plasma, and retain bounded
failure diagnostics. No systemd user-manager environment changes or
product changes. Pending CI.

### Plasma native integration verified; native notification candidate

Commit c3c3984 passed all seven workflows, including both DEB matrix jobs
(run 48908715490). Job 150418240135 verified genuine Plasma 6.6.7 watcher,
notification server availability, native app registration and frame, KWin
close retaining process, activation restoring a new frame and package
removal. The next job builds an isolated ignored Rust transport test and
sends one synthetic typed notice to the actual server. Server acceptance
is not a claim of visible notification rendering or a full login session.
A separate GNOME Shell workflow checks no host discovery, native frame and
real notification transport, without a tray extension. Pending CI.

Commit 243d528: all 32 M4 jobs passed, including both DEB variants and native notification server acceptance on Plasma 6.6.7 and GNOME 50.1. Full graphical login, screenshot verification, physical GPU, screen reader and enrolled full-system lifecycle remain separate.
