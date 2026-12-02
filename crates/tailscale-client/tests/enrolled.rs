#![cfg(all(feature = "cli", target_os = "linux"))]

use easy_tailscale_core::{BackendError, BackendState, Capability, StatusSource};
use easy_tailscale_tailscale_client::{
    CliStatus, LocalIntent, LocalIntentError, request_local_intent,
};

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

fn wait_for(expected: BackendState) {
    let start = std::time::Instant::now();
    while start.elapsed() < std::time::Duration::from_secs(15) {
        if CliStatus
            .status()
            .is_ok_and(|status| status.state == expected)
        {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    panic!("FIXTURE_CHECK: state-transition-timeout");
}

#[test]
#[ignore = "requires isolated enrolled fixture without operator"]
fn local_intent_denied() {
    assert_eq!(
        request_local_intent(LocalIntent::Disable, BackendState::Running),
        Err(LocalIntentError::AccessUnverified)
    );
    wait_for(BackendState::Running);
    println!("Local intent without operator: rejected, daemon remains Running");
}

#[test]
#[ignore = "requires isolated enrolled fixture with explicit operator"]
fn local_intent_roundtrip() {
    let before = CliStatus.inventory().unwrap().unwrap();
    request_local_intent(LocalIntent::Disable, BackendState::Running).expect("disable request");
    wait_for(BackendState::Stopped);
    assert!(CliStatus.inventory().unwrap().is_none());
    request_local_intent(LocalIntent::Enable, BackendState::Stopped).expect("enable request");
    wait_for(BackendState::Running);
    let after = CliStatus.inventory().unwrap().unwrap();
    assert!(before.local.id == after.local.id && before.tailnet_id == after.tailnet_id);
    assert_eq!(after.peers.len(), 1);
    println!("Local intent: disconnected and reconnected without reenrollment");
}

#[test]
#[ignore = "requires isolated initial configured daemon with explicit operator"]
fn initial_enable_request() {
    request_local_intent(LocalIntent::Enable, BackendState::NeedsLogin).expect("enable request");
    let start = std::time::Instant::now();
    while start.elapsed() < std::time::Duration::from_secs(15) {
        if matches!(
            CliStatus.pending_authorization(),
            Err(BackendError::Unsupported)
        ) {
            println!("Initial enable: actual pending challenge from isolated provider");
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    panic!("FIXTURE_CHECK: initial-enable-no-challenge");
}

#[test]
#[ignore = "requires isolated initial configured daemon before sign-in"]
fn initial_no_pending_challenge() {
    let status = CliStatus.status().expect("initial daemon status");
    assert_eq!(status.state, BackendState::NeedsLogin);
    assert!(matches!(CliStatus.pending_authorization(), Ok(None)));
    println!("Initial fixture: no pending challenge before consent");
}
