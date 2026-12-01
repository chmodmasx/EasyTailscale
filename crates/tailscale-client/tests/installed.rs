#![cfg(all(feature = "cli", target_os = "linux"))]

use easy_tailscale_core::{BackendError, BackendState, Capability, StatusSource};
use easy_tailscale_tailscale_client::CliStatus;

// Dedicated CI only. Never require an installed daemon on a developer host.
#[test]
#[ignore = "requires isolated container with installed upstream CLI"]
fn installed_cli_without_daemon() {
    assert!(matches!(
        CliStatus.status(),
        Err(BackendError::Unavailable | BackendError::Timeout)
    ));
}

#[test]
#[ignore = "requires isolated container with unregistered upstream daemon"]
fn installed_cli_unregistered_daemon() {
    let status = CliStatus.status().expect("real installed CLI status");
    assert_eq!(status.state, BackendState::NeedsLogin);
    assert_eq!(status.connection_control, Capability::Unknown);
    assert!(status.profile.is_none());
    assert!(status.peers.is_empty());
    println!("Installed-path adapter: NeedsLogin, no profile or peers");
}
