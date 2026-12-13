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
  source-review)
    # Export only committed public source, never runner files or binaries.
    git archive --format=zip --output="$out/source.zip" HEAD
    git ls-tree -r HEAD > "$out/source-tree.txt"
    sha256sum "$out/source.zip" > "$out/source.sha256"
    cargo +1.88.0 fmt --all
    git diff --binary -- '*.rs' > "$out/rustfmt.patch"
    cargo +1.88.0 fmt --all -- --check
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
    # Capture the original permissions, then finish package preparation.
    # Keep diagnostics, but use the existing owning group instead of an ACL.
    if [[ -c /dev/kvm ]]; then
      stat -c 'KVM before packages: inode=%i owner=%u group=%g mode=%a' /dev/kvm | tee "$out/kvm-access.txt"
    else
      echo 'KVM: BLOCKED (device absent before package preparation)' | tee "$out/kvm-access.txt"
      exit 1
    fi
    packages=(acl qemu-system-x86)
    if [[ "$1" == kvm-linux ]]; then
      packages+=(cloud-image-utils qemu-utils ubuntu-keyring curl gpgv)
    fi
    sudo bash tests/ci/install-apt.sh "${packages[@]}"
    bash -n tests/kvm/access.sh
    bash -n tests/kvm/linux-guest.sh
    if command -v udevadm >/dev/null; then sudo udevadm settle --timeout=30; fi
    bash tests/kvm/access.sh probe 2>&1 | tee "$out/kvm.txt"
    if [[ "$1" == kvm-linux ]]; then
      bash tests/kvm/linux-guest.sh "$out"
    fi
    ;;
  *) echo 'Unknown lab task' >&2; exit 2 ;;
esac
