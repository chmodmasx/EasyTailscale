#!/usr/bin/env bash
# Fixed CI-only KVM launches. Use the device's normal owning group without
# changing ACLs, global membership, device modes, or running QEMU as root.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true && "$(id -u)" != 0 ]] || {
  echo "KVM helper is restricted to an unprivileged CI runner" >&2
  exit 2
}
script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
case "${1:-}" in
  probe)
    [[ "$#" == 1 ]] || exit 2
    ;;
  linux)
    [[ "$#" == 2 ]] || exit 2
    [[ -f guest.qcow2 && -f seed.img ]] || exit 2
    serial="$(realpath -m "$2")"
    [[ "$serial" == "${RUNNER_TEMP:?}/development-lab/linux-serial.log" ]] || exit 2
    ;;
  *) exit 2 ;;
esac
[[ -c /dev/kvm ]] || { echo "KVM: BLOCKED (device absent)" >&2; exit 1; }
uid="$(id -u)"
gid="$(getent group kvm | cut -d: -f3)"
[[ "$gid" =~ ^[0-9]+$ && "$gid" != 0 && "$(stat -c %g /dev/kvm)" == "$gid" ]] || {
  echo "KVM: BLOCKED (unexpected device group)" >&2
  exit 1
}
echo "KVM access phase: $1"
stat -c 'KVM device: inode=%i owner=%u group=%g mode=%a' /dev/kvm
getfacl -cpn /dev/kvm
id
# sudo's run-as user is the existing non-root UID. The normal device group
# is assigned to this invocation only; no usermod or chmod is performed.
as_kvm=(sudo -n -u "#$uid" -g "#$gid" --)
"${as_kvm[@]}" /usr/bin/python3 -c '
import os, sys
uid, gid = map(int, sys.argv[1:])
assert uid != 0 and os.getuid() == os.geteuid() == uid
assert os.getgid() == os.getegid() == gid
os.close(os.open("/dev/kvm", os.O_RDWR))
print(f"KVM access: PASS (uid={uid}, gid={gid})", flush=True)
' "$uid" "$gid"
case "$1" in
  probe)
    exec "${as_kvm[@]}" /usr/bin/python3 "$script_dir/boot.py"
    ;;
  linux)
    # The same scoped group is active during the real QEMU launch. No TCG.
    exec "${as_kvm[@]}" /usr/bin/timeout --kill-after=10s 300s /usr/bin/qemu-system-x86_64 \
      -accel kvm -cpu host -smp 2 -m 2048 \
      -drive file=guest.qcow2,format=qcow2,if=virtio \
      -drive file=seed.img,format=raw,if=virtio,readonly=on \
      -nic none -display none -monitor none -serial "file:$serial" -no-reboot
    ;;
esac
