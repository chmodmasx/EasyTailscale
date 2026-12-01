#![cfg(all(feature = "cli", target_os = "linux"))]

use easy_tailscale_core::{BackendError, BackendState, Capability, Health};
use easy_tailscale_tailscale_client::decode_observation;

const PREFIX: &str = r#"{"BackendState":"Running","Health":[],
    "CurrentTailnet":{"StableID":"network-a"},
    "Self":{"ID":"local-a","HostName":"Local","InNetworkMap":true},"Peer":"#;

#[test]
fn status_and_inventory_share_one_observation() {
    let json = format!("{PREFIX}null}}");
    let report = decode_observation(json.as_bytes(), 42).unwrap();
    let inventory = report.inventory.unwrap().unwrap();
    assert_eq!(report.status.state, BackendState::Running);
    assert_eq!(report.status.observed_at, inventory.observed_at);
    assert_eq!(report.status.health, Health::Healthy);
    assert!(report.status.profile.is_none());
    assert!(report.status.peers.is_empty());
    assert_eq!(report.status.connection_control, Capability::Unknown);
    assert!(inventory.peers.is_empty());
}

#[test]
fn malformed_inventory_does_not_erase_independent_status() {
    let json = format!("{PREFIX}[]}}");
    let report = decode_observation(json.as_bytes(), 2).unwrap();
    assert_eq!(report.status.state, BackendState::Running);
    assert!(matches!(
        report.inventory,
        Err(BackendError::MalformedResponse)
    ));
}

#[test]
fn malformed_status_never_exposes_inventory() {
    let json = format!("{PREFIX}null}}").replace("\"Health\":[]", "\"Health\":123");
    assert!(matches!(
        decode_observation(json.as_bytes(), 2),
        Err(BackendError::MalformedResponse)
    ));
}

#[test]
fn nonrunning_status_does_not_expose_previous_netmap() {
    let json = format!("{PREFIX}null}}").replace("\"Running\"", "\"Stopped\"");
    let report = decode_observation(json.as_bytes(), 2).unwrap();
    assert_eq!(report.status.state, BackendState::Stopped);
    assert!(report.inventory.unwrap().is_none());
}

#[test]
fn complete_response_uses_full_response_bound_not_minimal_bound() {
    let padding = "a".repeat(1024 * 1024);
    let json = format!("{PREFIX}null,\"Ignored\":\"{padding}\"}}");
    let report = decode_observation(json.as_bytes(), 2).unwrap();
    assert_eq!(report.status.state, BackendState::Running);
    assert!(report.inventory.unwrap().is_some());
}
