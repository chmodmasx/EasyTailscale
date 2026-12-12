#!/usr/bin/env bash
# Build the existing transport test with the locked graph; never ship it.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]
[[ $# == 1 ]]
messages="$(mktemp)"
trap 'rm -f "$messages"' EXIT
cargo +1.88.0 test --locked -p easy-tailscale-system-integration --features session-dbus --test native_notification --no-run --message-format=json >"$messages"
mapfile -t binaries < <(jq -r 'select(.reason == "compiler-artifact" and .target.name == "native_notification" and .profile.test and .executable != null) | .executable' "$messages")
[[ "${#binaries[@]}" == 1 ]]
install -Dm755 "${binaries[0]}" "$1"
