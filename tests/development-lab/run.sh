#!/usr/bin/env bash
# Fixed tasks only; never accept shell fragments as workflow inputs.
set -euo pipefail
out="${RUNNER_TEMP:?}/development-lab"
mkdir -p "$out"
case "${1:-}" in
  format)
    cargo +1.88.0 fmt --all
    git diff --binary -- '*.rs' > "$out/rustfmt.patch"
    cargo +1.88.0 fmt --all -- --check
    if [[ -s "$out/rustfmt.patch" ]]; then
      echo "Formatting patch available; no repository write performed."
    else
      echo "Already formatted."
    fi
    ;;
  core)
    cargo +1.88.0 fmt --all -- --check
    cargo +1.88.0 check --workspace --all-targets --locked --no-default-features
    cargo +1.88.0 clippy --workspace --all-targets --locked --no-default-features -- -D warnings
    cargo +1.88.0 test --workspace --locked --no-default-features
    ;;
  desktop)
    bash tests/ci/check-wayland-features.sh desktop "$out/wayland-features.txt"
    cargo +1.88.0 test --locked -p easy-tailscale-ui --features desktop
    cargo +1.88.0 test --locked -p easy-tailscale-app --features desktop
    cargo +1.88.0 clippy --locked -p easy-tailscale-app -p easy-tailscale-ui --features easy-tailscale-app/desktop --all-targets -- -D warnings
    cargo +1.88.0 build --locked -p easy-tailscale-app --features desktop
    ;;
  recovery)
    for script in tests/tailscale/*.sh tests/wayland/*.sh; do
      bash -n "$script"
    done
    bash tests/tailscale/enrolled-status.sh "$RUNNER_TEMP/easy-fixture" desktop-ipn-recovery
    ;;
  benchmark|benchmark-reverse)
    bash -n tests/tailscale/enrolled-status.sh
    bash -n tests/tailscale/desktop-benchmark.sh
    python3 -m py_compile tests/tailscale/benchmark-sample.py
    order=abba
    if [[ "$1" == benchmark-reverse ]]; then order=baab; fi
    bash tests/tailscale/enrolled-status.sh "$RUNNER_TEMP/easy-fixture" desktop-benchmark "$order"
    ;;
  kvm|kvm-linux)
    if [[ ! -c /dev/kvm ]]; then
      echo 'KVM: BLOCKED (device absent)' | tee "$out/kvm.txt"
      exit 1
    fi
    if ! python3 -c 'import os; os.close(os.open("/dev/kvm", os.O_RDWR))'; then
      if ! command -v setfacl >/dev/null; then
        sudo bash tests/ci/install-apt.sh acl
      fi
      sudo setfacl -m "u:$(id -un):rw" /dev/kvm
    fi
    python3 -c 'import os; os.close(os.open("/dev/kvm", os.O_RDWR))'
    if ! command -v qemu-system-x86_64 >/dev/null; then
      sudo bash tests/ci/install-apt.sh qemu-system-x86
    fi
    python3 tests/kvm/boot.py | tee "$out/kvm.txt"
    if [[ "$1" == kvm-linux ]]; then
      sudo bash tests/ci/install-apt.sh cloud-image-utils qemu-utils ubuntu-keyring curl gpgv
      bash tests/kvm/linux-guest.sh "$out"
    fi
    ;;
  *) echo 'Unknown lab task' >&2; exit 2 ;;
esac
