#![cfg(all(feature = "cli", target_os = "linux"))]

use easy_tailscale_core::{BackendState, Capability, StatusSource};
use easy_tailscale_tailscale_client::CliStatus;

/// Two real official daemons, test-only local upstream coordination fixture.
/// No production tailnet or credentials. Fixture presence is synthetic.
#[test]
#[ignore = "requires isolated two-daemon testcontrol fixture"]
fn enrolled_inventory() {
    let snapshot = CliStatus.status().expect("running daemon status");
    assert_eq!(snapshot.state, BackendState::Running);
    assert_eq!(snapshot.connection_control, Capability::Unknown);
    assert!(snapshot.profile.is_none());
    let inventory = CliStatus
        .inventory()
        .expect("read-only live inventory")
        .expect("identified observation");
    assert_eq!(inventory.tailnet_id, "synthetic-network-a");
    assert_eq!(inventory.local.name, "fixture-a");
    assert_eq!(inventory.peers.len(), 1);
    assert_eq!(inventory.peers[0].name, "fixture-b");
    assert_ne!(inventory.local.id, inventory.peers[0].id);
    println!("Two real daemons: scoped inventory verified");
}
