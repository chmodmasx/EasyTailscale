#!/usr/bin/env bash
# First real guest gate. No guest networking, credentials, shared host paths,
# host daemon, or Tailscale application claim.
set -euo pipefail
script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
out="$(realpath "$1")"
mkdir -p "$out"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cd "$work"
base=https://cloud-images.ubuntu.com/releases/noble/release-20261017
image=ubuntu-24.04-server-cloudimg-amd64.img
for file in SHA256SUMS SHA256SUMS.gpg "$image"; do
  curl --fail --show-error --silent --location --proto '=https' --proto-redir '=https' \
    --retry 2 --connect-timeout 15 --max-time 240 "$base/$file" -o "$file"
done
# Trust the Ubuntu distribution keyring, not a key fetched beside the image.
gpgv --keyring /usr/share/keyrings/ubuntu-cloudimage-keyring.gpg SHA256SUMS.gpg SHA256SUMS
awk -v name="$image" '$2 == name || $2 == "*" name {print}' SHA256SUMS > image.sha256
[[ "$(wc -l < image.sha256)" == 1 ]]
sha256sum --check --strict image.sha256
cp image.sha256 "$out/linux-image.sha256"
printf '%s\n' "$base/$image" > "$out/linux-image-url.txt"
qemu-img create -f qcow2 -F qcow2 -b "$work/$image" guest.qcow2
qemu-img resize guest.qcow2 8G
cat > meta-data <<'META'
instance-id: easytailscale-kvm-linux-001
local-hostname: easytailscale-fixture
META
cat > network-config <<'NET'
version: 2
ethernets: {}
NET
cat > user-data <<'USER'
#cloud-config
users: []
ssh_pwauth: false
disable_root: true
package_update: false
package_upgrade: false
write_files:
  - path: /usr/local/sbin/easy-kvm-check
    permissions: '0755'
    content: |
      #!/bin/sh
      set -eu
      trap 'rc=$?; if [ "$rc" -ne 0 ]; then printf "EASY_KVM: FAIL\n" > /dev/ttyS0; fi; systemctl poweroff --no-block' EXIT
      test "$(cat /proc/1/comm)" = systemd
      test "$(systemd-detect-virt --vm)" = kvm
      printf 'EASY_KVM: systemd-kvm\n' > /dev/ttyS0
      modprobe tun
      test -c /dev/net/tun
      ip tuntap add dev easytest0 mode tun
      ip link set dev easytest0 up
      ip link show dev easytest0 >/dev/null
      ip tuntap del dev easytest0 mode tun
      if ip link show dev easytest0 >/dev/null 2>&1; then exit 1; fi
      printf 'EASY_KVM: tun-created-and-removed\n' > /dev/ttyS0
      printf 'EASY_KVM: PASS\n' > /dev/ttyS0
runcmd:
  - [ /usr/local/sbin/easy-kvm-check ]
USER
cloud-localds --network-config=network-config seed.img user-data meta-data
# No NIC or host filesystem share. Only the disposable disk overlay is writable.
# Serial evidence, no interactive login; poweroff must actually terminate QEMU.
bash "$script_dir/access.sh" before-linux 2>&1 | tee -a "$out/kvm-access.txt"
# Confirm real KVM execution again, after any permission repair. The probe
# is cheap and cannot silently succeed using TCG.
python3 "$script_dir/boot.py" | tee "$out/kvm-pre-linux.txt"
timeout --kill-after=10s 300s qemu-system-x86_64 \
  -accel kvm -cpu host -smp 2 -m 2048 \
  -drive file=guest.qcow2,format=qcow2,if=virtio \
  -drive file=seed.img,format=raw,if=virtio,readonly=on \
  -nic none -display none -monitor none -serial "file:$out/linux-serial.log" -no-reboot
tr -d '\r' < "$out/linux-serial.log" > "$work/serial-clean.txt"
grep -Fx 'EASY_KVM: systemd-kvm' "$work/serial-clean.txt"
grep -Fx 'EASY_KVM: tun-created-and-removed' "$work/serial-clean.txt"
grep -Fx 'EASY_KVM: PASS' "$work/serial-clean.txt"
if grep -Fxq 'EASY_KVM: FAIL' "$work/serial-clean.txt"; then exit 1; fi
echo 'KVM Linux: PASS (systemd and real kernel TUN verified)' | tee "$out/linux-result.txt"
