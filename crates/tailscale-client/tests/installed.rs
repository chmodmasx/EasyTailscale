#![cfg(all(feature = "cli", target_os = "linux"))]

use easy_tailscale_core::{BackendError, BackendState, Capability, StatusSource};
use easy_tailscale_tailscale_client::{CliStatus, IpnWatchEnd, Release, watch_ipn};

fn expected_release() -> Release {
    let (minor, patch) = match std::env::var("EASYTAILSCALE_FIXTURE_RELEASE").as_deref() {
        Ok("1.104.7") => (104, 7),
        Ok("1.106.4") => (106, 4),
        _ => panic!("explicit pinned fixture release required"),
    };
    Release {
        major: 1,
        minor,
        patch,
    }
}

// Dedicated CI only. Never require an installed daemon on a developer host.
#[test]
#[ignore = "requires isolated container with installed upstream CLI"]
fn installed_cli_without_daemon() {
    let versions = CliStatus.client_version().expect("installed CLI version");
    assert_eq!(versions.client, expected_release());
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
    assert_eq!(versions.client, expected_release());
    assert_eq!(versions.daemon, Some(expected_release()));
    assert_eq!(versions.same_release(), Some(true));
    assert!(!versions.client_development);
    assert!(!versions.client_unstable);
    if expected_release().minor != 104 {
        assert_eq!(
            watch_ipn(|| false, |_| panic!("unsupported release emitted a signal")),
            IpnWatchEnd::Failed(BackendError::Unsupported)
        );
        let after = CliStatus.observe().expect("polling after unsupported IPN");
        assert_eq!(after.status.state, BackendState::NeedsLogin);
        assert!(after.inventory.expect("unregistered inventory").is_none());
        println!("Unverified release: IPN rejected, ordinary polling remains available");
    }
    println!("Installed-path adapter: NeedsLogin, no profile or peers, versions verified");
}
