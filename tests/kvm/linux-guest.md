# KVM Linux guest — first infrastructure gate

The synthetic BIOS boot passed on job 147683353056. The next gate uses an official Ubuntu 24.04 amd64 cloud image from the dated 20261017 release, verifies its signed checksum with the Ubuntu distribution cloud-image keyring, records the image URL and digest, and boots a disposable qcow2 overlay under explicit KVM. No NIC, shared directory, host daemon or credentials. Cloud-init NoCloud seed runs a fixed check inside the guest: PID 1 is systemd, KVM detected, real /dev/net/tun, create/bring up/delete a TUN interface with iproute2, emit fixed serial markers, power off. The host requires QEMU success and the three markers. Timeout is five minutes; serial diagnostics are retained. No application or Tailscale installation is claimed. Ubuntu 24.04 is the first guest, not a decision to exclude 26.04 or other distributions. The cloud image is downloaded per run; if the dated image disappears, fail rather than silently switch. No guest disk published.

Sources:
- https://cloud-images.ubuntu.com/releases/noble/release-20261017/
- https://ubuntu.com/docs/public-images/public-images-reference/artifacts/
- https://docs.cloud-init.io/en/latest/reference/datasources/nocloud.html
- https://ubuntu.com/docs/public-images/public-images-how-to/use-local-cloud-init-ds/

Next gate after success: install the exact official Tailscale binaries and service in a separate guest image, verify local CLI under ordinary UID and real TUN, then isolated synthetic control and GUI integration. Never connect a real tailnet during CI.

## First Linux attempt and permission correction

Commit 0a69a7f, run 48142646214, job 147748191206: synthetic BIOS KVM probe passed. The subsequent APT preparation, Ubuntu signing key verification and SHA256 check passed. QCOW2 creation and resize succeeded. Linux QEMU exited before guest execution with KVM Permission denied. This establishes an infrastructure failure, not a Linux, systemd or TUN result. The exact ACL change was not logged; package/udev permission reset is a hypothesis. Known runner issue: https://github.com/actions/runner-images/issues/8542. The new lab installs all required packages before access setup, waits for udev, logs inode/owner/mode and ACL, grants only the runner UID if needed, and verifies actual device access. Immediately before Linux boot it repeats access verification and the synthetic KVM execution probe. No root QEMU, broad device permission, persistent udev rule or TCG fallback. Same signed dated image and guest assertions. Pending CI.
