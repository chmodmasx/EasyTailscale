# Development lab

The GitHub-hosted Ubuntu 24.04 runner is an ephemeral development environment, not an interactive remote shell. The lab is separate from the required CI workflows; its result never replaces their gates.

On development/wayland-only or development/integration-candidate, change request.txt to one of the fixed modes to trigger a lab push. To repeat the same mode, change only request.txt (for example add a trailing blank line). The workflow strips trailing newlines and validates the complete mode. The connector does not currently expose workflow dispatch, and GitHub requires the workflow definition on the default branch for manual dispatch; do not merge to main just to enable that button.

| Mode | Purpose |
| --- | --- |
| format | Apply pinned rustfmt in the checkout and export a patch, without pushing |
| source-review | Export the exact committed public source tree and a pinned rustfmt patch; no binaries or repository writes |
| core | Format, check, Clippy and tests without desktop features |
| desktop | Native Wayland dependency check, desktop tests, lint and CPU build |
| recovery | Existing isolated, real-daemon native Wayland recovery scenario and screenshots |
| benchmark | Two paired 120-second idle comparisons, real visual transition latency and clean close |
| benchmark-reverse | Independent BAAB replication, three transition rounds with varied delays per trial |
| kvm | Check actual KVM access and execute existing synthetic BIOS guest; not a Linux application VM |
| kvm-linux | Boot a verified Ubuntu 24.04 cloud image offline, check systemd and real kernel TUN creation/deletion |

All steps use fixed tasks, read-only repository permissions, pinned actions/toolchains and finite job deadlines. No host daemon or tailnet access. The recovery mode reuses the existing network-disabled fixture. Cache public Cargo dependency downloads only; compiled target caching is deferred until size and benefit are measured. No binaries are distributed. Evidence is retained for seven days. A KVM unavailable result fails explicitly.

The existing Rust core and M2a workflows still run on every development push, even a lab-only push. Other workflows use their existing path filters. No required workflow is weakened. The benchmark is a measurement, not a performance acceptance gate. See tests/tailscale/desktop-benchmark.md for methodology and limits.

The integration candidate can now use the same hosted development lab without installing a compiler locally. The source-review artifact contains only the tracked public tree at the tested SHA, its manifest and format evidence; never private lab source, secrets, build products or runner-local files. Keep actual system guest acceptance in DevelopmentLab.
