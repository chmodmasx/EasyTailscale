#!/usr/bin/env bash
# Grant only the current UID access to KVM on a disposable GitHub runner.
# No world-writable device, group/session changes or root QEMU execution.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true && "$(id -u)" != 0 ]] || {
  echo "KVM access helper is restricted to an unprivileged CI runner" >&2
  exit 2
}
case "${1:-}" in
  after-packages|before-linux) ;;
  *) exit 2 ;;
esac
echo "KVM access phase: $1"
if command -v udevadm >/dev/null; then
  sudo udevadm settle --timeout=30
fi
[[ -c /dev/kvm ]] || { echo "KVM: BLOCKED (device absent)" >&2; exit 1; }
show_access() {
  stat -c 'KVM device: inode=%i owner=%u group=%g mode=%a' /dev/kvm
  getfacl -cpn /dev/kvm
  id
}
check_access() {
  python3 -c 'import os; os.close(os.open("/dev/kvm", os.O_RDWR))'
}
show_access
if ! check_access; then
  echo "KVM: applying runner-UID ACL"
  sudo setfacl -m "u:$(id -u):rw" /dev/kvm
fi
show_access
check_access || { echo "KVM: BLOCKED (device inaccessible)" >&2; exit 1; }
echo "KVM access: PASS ($1)"
