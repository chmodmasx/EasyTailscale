#![cfg(all(feature = "cli", target_os = "linux"))]

use easy_tailscale_core::{BackendError, BackendState, Capability, StatusSource};
use easy_tailscale_tailscale_client::CliStatus;

/// Two real official daemons under a test-only local coordination fixture.
#[test]
#[ignore = "requires isolated two-daemon testcontrol fixture"]
fn enrolled_inventory() {
    let report = match CliStatus.observe() {
        Ok(report) => report,
        Err(_) => panic!("FIXTURE_CHECK: observation-error"),
    };
    let snapshot = report.status;
    assert!(
        snapshot.state == BackendState::Running,
        "FIXTURE_CHECK: state-not-running"
    );
    assert!(
        snapshot.connection_control == Capability::Unknown && snapshot.profile.is_none(),
        "FIXTURE_CHECK: unexpected-mutation-authority"
    );
    let inventory = match report.inventory {
        Ok(Some(inventory)) => inventory,
        Ok(None) => panic!("FIXTURE_CHECK: unidentified-network"),
        Err(_) => panic!("FIXTURE_CHECK: inventory-error"),
    };
    assert!(
        snapshot.observed_at == inventory.observed_at,
        "FIXTURE_CHECK: timestamp-mismatch"
    );
    assert!(
        inventory.tailnet_id == "synthetic-network-a",
        "FIXTURE_CHECK: unexpected-network"
    );
    assert!(
        inventory.local.name == "fixture-a",
        "FIXTURE_CHECK: unexpected-local-name"
    );
    assert!(
        inventory.peers.len() == 1,
        "FIXTURE_CHECK: unexpected-peer-count"
    );
    assert!(
        inventory.peers[0].name == "fixture-b",
        "FIXTURE_CHECK: unexpected-peer-name"
    );
    assert!(
        inventory.local.id != inventory.peers[0].id,
        "FIXTURE_CHECK: duplicate-identity"
    );
    println!("Two real daemons: scoped inventory verified");
}

#[test]
#[ignore = "requires isolated pending interactive fixture"]
fn pending_custom_provider_rejected() {
    let status = CliStatus.status().expect("pending daemon status");
    assert_eq!(status.state, BackendState::NeedsLogin);
    assert!(matches!(
        CliStatus.pending_authorization(),
        Err(BackendError::Unsupported)
    ));
    println!("Pending authorization on real daemon: unsupported provider rejected");
}
