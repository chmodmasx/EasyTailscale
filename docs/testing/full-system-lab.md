# Full-system Linux acceptance gates

Status: 2026-12-10. Development branch only; not a release declaration.

## Verified baseline

Commit `5510451bc8868971b78665050320fe558f72f618`: all 26 triggered
jobs succeeded (Rust core, M2a adapter, desktop GUI, enrolled fixture
and native Wayland compositors). Public CI remains unchanged.

A maintainer-operated private self-hosted lab has independently verified
real nested KVM execution as a non-root runner with the normal KVM group.
The disposable Ubuntu 24.04 cloud guest was booted under explicit KVM
acceleration, with no network adapter, host filesystem mounts or
production credentials. The official Ubuntu image signature and SHA-256
were verified, PID 1 was systemd, a real kernel TUN device was created and
removed, and the guest powered off. Private run evidence was inspected
by the maintainer; it is not a publicly reproducible CI result by itself.
The public source fixture is `tests/kvm/linux-guest.sh`.

This resolves the lab infrastructure prerequisite. It does not certify
the EasyTailscale application on a full Linux desktop, a real tailnet,
or persistence of an enrolled daemon across an OS reboot.

## Next gates

1. Offline distro package lifecycle: official Tailscale 1.106.4 amd64,
   signed APT metadata, exact package version, normal systemd service,
   package, enabled service and state file retained after a second cold
   boot on the same disk; unregistered profile resets as specified by
   upstream; service stop/start and package removal. No account, login
   command, operator grant or production endpoint. This gate is staged
   in the private lab and is not yet a passing result.
2. Separately test enrolled persistence and authorized traffic using only
   disposable synthetic control infrastructure, never a production
   tailnet. A successful unregistered service test does not close this.
3. Package EasyTailscale and verify unprivileged desktop startup,
   missing/disabled daemon feedback, and uninstall behavior on a
   supported full Linux installation. Keep package and application
   lifecycle assertions separate.
4. Retain native Wayland, consent, permission denial, normal polling,
   and experimental IPN regression gates; do not change production
   behavior or version support merely because lab infrastructure works.

## Runner boundary

The self-hosted runner is registered only to a private repository. Do
not attach it to this public repository or execute arbitrary PR code,
shell fragments supplied as workflow inputs, or production secrets.
Use fixed reviewed tasks and pinned source revisions. The runner stays
unprivileged; root operations are limited to disposable guest OSes.
Existing hosted CI remains the publicly inspectable source of product
regression evidence. Record exact commits, versions, outcome and
redacted evidence for each private full-system gate.

## Service lifecycle attempt (2026-12-10)

The first private service lifecycle run successfully obtained the exact
Tailscale 1.106.4 amd64 package from signed APT metadata and verified the
Ubuntu cloud image. QEMU then timed out after 360 seconds on the first
boot (exit 124). The uploaded install serial log was zero bytes; no
installation, systemd, persistence, or removal assertion was reached.
This is an infrastructure/fixture failure, not evidence of a product
regression. The previously passing Linux/systemd/TUN gate remains valid.

The candidate explicitly marks the Ubuntu disk as the only boot target
using virtio-blk-pci bootindex and strict firmware boot order, retains
read-only seed and package disks, and adds firmware debug output and
bounded failure diagnostics. Incorrect boot order is a hypothesis, not
a confirmed root cause. The corrected run is pending; no acceptance gate
is promoted until its actual evidence is inspected. The private lab's
network boundary and the public hosted workflows are unchanged.

### Second attempt: first boot passes; second-boot ordering correction

Private lab commit `dfa328c5b6b9450f022b932245dd9d2f5fc70aaf` passed signed
package preparation, installation of Tailscale 1.106.4, service activation,
and setting and reading back the local hostname preference. The first
guest powered off with INSTALL_PASS. The second boot started tailscaled
successfully, but systemd explicitly removed easy-service-check.service
from the transaction to break an ordering cycle involving multi-user.target
and cloud-final.service. Both serial logs were inspected from the retained
artifact. This establishes a fixture ordering defect; the second-boot
preference, stop/start and removal checks have not yet passed.

Private lab candidate `52caaaa20efd4750cf5045a2b61f0da6bf27be99` removes
After=cloud-final.service from the second-boot test unit, retaining
After=tailscaled.service and the existing bounded assertions. No product
code, daemon package, privilege, networking or timeout change. Pending CI.

### Third attempt: unregistered profile semantics verified upstream

Private run 48623801990 at lab commit `52caaaa` passed INSTALL_PASS and
completed the second boot. The second-boot unit ran, but the assertion
that the unregistered hostname preference survived the reboot failed
(AssertionError, SECOND_BOOT_FAIL). The guest powered off; no stop/start
or removal assertion was reached. Inspected artifact 16445262327.

The pinned upstream implementation explains the invalid expectation:
[v1.106.4 profiles.go](https://github.com/tailscale/tailscale/blob/v1.106.4/ipn/ipnlocal/profiles.go#L350-L356)
requires a known node/user for a persistent profile; its
[storage condition](https://github.com/tailscale/tailscale/blob/v1.106.4/ipn/ipnlocal/profiles.go#L546-L554)
only writes preferences when the profile has a key, and
[SwitchToNewProfile](https://github.com/tailscale/tailscale/blob/v1.106.4/ipn/ipnlocal/profiles.go#L835-L848)
explicitly documents that a new profile remains unpersisted until login.

Lab candidate `cfd8895f49f7a5acb2804dc7d359d4c34df323c8` replaces the
incorrect assertion with two distinct assertions: the installed service
and state file survive a cold boot, and the unregistered profile is
logged out with default hostname and no running intent. Stop/start must
also return a readable logged-out profile. Enrolled identity and
preference persistence remain a separate mandatory acceptance gate, not
waived or counted as passing. No production behavior or timeout changes.
Pending CI.

### Fourth and fifth attempts: service lifecycle partially verified

Private runs 48627224177 and 48633013123 both passed INSTALL_PASS,
SERVICE_REBOOT_PASS, UNREGISTERED_PROFILE_RESET_PASS and STOP_START_PASS.
The latter also passed PRE_REMOVE_STOP_PASS. Package removal remains
unverified: the second boot emitted SECOND_BOOT_FAIL after the pre-removal
marker, but the serial artifact lacks dpkg output. No claim about the
cause is justified. The next candidate uses synchronous console redirection
instead of asynchronous tee, adds explicit removal start/error markers and
bounds dpkg execution. The same package, guest isolation and assertions
are preserved. Enrolled persistence remains pending.

### Dedicated serial evidence and removal oracle correction

Private run 48872663185: both boots completed; the timer-based check
reached CHECK_BEGIN, SERVICE_REBOOT_PASS, UNREGISTERED_PROFILE_RESET_PASS,
STOP_START_PASS and PRE_REMOVE_STOP_PASS. Artifact 16568891851 dedicated
probe log then records REMOVE_BEGIN, dpkg Removing tailscale (1.106.4),
Removal command completed, REMOVE_FAIL: CLI still present, and
SECOND_BOOT_FAIL. This is evidence of successful dpkg execution but not
of the complete removal postconditions. Bash command hashing is a
reproduced likely explanation for the false positive: command -v retains
a cached executable location even after the file is deleted. Private
candidate 41d734d clears the command hash and checks package status,
fresh CLI/daemon resolution and physical package executable paths.
No changes to official package scripts or timeouts. Pending private CI.

### Offline service lifecycle verified

Private commit 41d734d passed run 48904800827 (job 150404827466).
Signed package/image verification, install, cold reboot, unregistered
profile reset, stop/start, pre-removal stop, fresh command lookup and
physical executable absence all passed, including REMOVE_PASS.
Evidence artifact 16585981754. This closes the offline package lifecycle
only; enrolled identity and traffic across a full OS reboot remain open.

### Installed UI and visual notification in complete live Plasma session

Private run 49005169271 (lab commit ef2595f, guest job 150731806965, artifact 16630387019) booted verified Kubuntu 26.04.1 under KVM, without a NIC or host share. The pinned application source d1639fd was built on a hosted Ubuntu 26.04 runner, packed into a private one-day read-only payload, verified on the private runner and installed only inside the disposable live guest. The actual 192-byte serial log contained exactly SESSION_PASS, INSTALL_PASS, NATIVE_FRAME_PASS, SNI_PASS, NOTICE_BEFORE, NOTICE_ACCEPTED, REMOVE_PASS, COMPLETE in that order, each terminated by CRLF. The job returned failure because the host's grep -Fx expected LF; all guest assertions actually completed. Inspected notification-before.ppm, notification-after.ppm and notification-after-2.ppm: the last frame visibly shows the native Plasma popup, EasyTailscale / Tailscale reports Stopped. This was a synthetic typed Rust notification probe, not a real daemon transition, and the app correctly reported the absent CLI. The guest package was removed; no daemon was installed. No release publication.

Private follow-up commit 56bddb0 adds exact ordered marker parsing with CRLF/LF unit tests, real KWin close/SNI restore in the full live session, unchanged preferences and capture evidence. The expanded test is pending; do not report its result based on the earlier artifact. Enrolled reboot, real daemon transitions in the same desktop guest, explicit GUI Quit and physical-device validation remain distinct.
