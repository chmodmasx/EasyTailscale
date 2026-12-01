# Automation

Rust core workflow runs formatting, check, Clippy and tests using Rust 1.88.0 and the committed dependency-free lockfile. The toolchain is an initial core baseline, not the validated Iced MSRV. GUI/integration jobs remain separate future gates; no credentials or releases.

Independent KVM infrastructure workflow probes the hosted runner and boots a synthetic guest when possible; no application test or distro VM is implied. Core CI does not require KVM.
