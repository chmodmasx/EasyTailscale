#!/usr/bin/env bash
# Temporary migration-only lockfile generation. Preserve existing versions.
# Remove this step once the reviewed Cargo.lock is committed.
set -euo pipefail
[[ "${GITHUB_REF_NAME:-}" == development/wayland-only ]] || exit 0
cargo +1.88.0 update --workspace
git diff --stat -- Cargo.lock
