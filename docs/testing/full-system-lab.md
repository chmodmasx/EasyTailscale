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
