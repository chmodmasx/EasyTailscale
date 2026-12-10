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
   harmless local preference retained after a second cold boot on the
   same disk, service stop/start, and package removal. No account, login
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
