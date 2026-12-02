#![cfg(all(feature = "cli", target_os = "linux"))]

use easy_tailscale_core::{BackendError, BackendState, Capability, StatusSource};
use easy_tailscale_tailscale_client::{CliStatus, Release};

const EXPECTED: Release = Release {
    major: 1,
    minor: 104,
    patch: 7,
};

// Dedicated CI only. Never require an installed daemon on a developer host.
#[test]
#[ignore = "requires isolated container with installed upstream CLI"]
fn installed_cli_without_daemon() {
    let versions = CliStatus.client_version().expect("installed CLI version");
    assert_eq!(versions.client, EXPECTED);
    assert!(versions.daemon.is_none());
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
    assert!(
        CliStatus
            .pending_authorization()
            .expect("pending authorization read")
            .is_none()
    );
    assert_eq!(status.connection_control, Capability::Unknown);
    assert!(status.profile.is_none());
    assert!(status.peers.is_empty());
    let report = CliStatus.observe().expect("unregistered observation");
    assert_eq!(report.status.state, BackendState::NeedsLogin);
    assert!(report.inventory.expect("unregistered inventory").is_none());
    let versions = CliStatus
        .versions()
        .expect("real client and daemon versions");
    assert_eq!(versions.client, EXPECTED);
    assert_eq!(versions.daemon, Some(EXPECTED));
    assert_eq!(versions.same_release(), Some(true));
    println!("Installed-path adapter: NeedsLogin, no profile or peers, versions verified");
}
