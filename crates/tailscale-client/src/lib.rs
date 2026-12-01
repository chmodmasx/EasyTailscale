//! Local read-only adapter; no mutation or privileged operations.

#[cfg(all(feature = "cli", target_os = "linux"))]
mod command;
#[cfg(all(feature = "cli", target_os = "linux"))]
mod status;

#[cfg(all(feature = "cli", target_os = "linux"))]
pub use status::{CliStatus, decode_status};

#[cfg(all(feature = "cli", target_os = "linux"))]
mod version;
#[cfg(all(feature = "cli", target_os = "linux"))]
pub use version::{Release, VersionReport};
