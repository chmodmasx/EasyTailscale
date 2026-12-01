use easy_tailscale_core::{
    Availability, BackendState, Capability, Health, Observation, Peer, PeerPresence, Profile,
    Snapshot,
};
use easy_tailscale_devices::{Inventory, InventoryError};

fn profile(id: &str) -> Profile {
    Profile {
        control_server: "synthetic-control".into(),
        id: id.into(),
    }
}

fn peer(id: &str, name: &str, presence: PeerPresence) -> Peer {
    Peer {
        id: id.into(),
        display_name: name.into(),
        observation: Observation {
            unix_seconds: 1,
            presence,
        },
    }
}

fn status(id: &str, peers: Vec<Peer>) -> Snapshot {
    Snapshot {
        availability: Availability::Ready,
        state: BackendState::Running,
        health: Health::Healthy,
        profile: Some(profile(id)),
        connection_control: Capability::Available,
        observed_at: 2,
        peers,
    }
}

#[test]
fn distinct_ids_can_have_identical_display_names() {
    let mut inventory = Inventory::default();
    inventory
        .replace(&status(
            "a",
            vec![
                peer("b", "Laptop", PeerPresence::Offline),
                peer("a", "Laptop", PeerPresence::Online),
            ],
        ))
        .unwrap();
    assert_eq!(inventory.len(), 2);
    assert_eq!(
        inventory.peers().map(|p| p.id.as_str()).collect::<Vec<_>>(),
        vec!["a", "b"]
    );
    assert_eq!(inventory.observed_at(), Some(2));
}

#[test]
fn profile_change_replaces_every_peer() {
    let mut inventory = Inventory::default();
    inventory
        .replace(&status("a", vec![peer("p", "A", PeerPresence::Online)]))
        .unwrap();
    inventory
        .replace(&status("b", vec![peer("p", "B", PeerPresence::Unknown)]))
        .unwrap();
    assert!(inventory.get(&profile("a"), "p").is_none());
    let current = inventory.get(&profile("b"), "p").unwrap();
    assert_eq!(current.display_name, "B");
    assert_eq!(current.observation.presence, PeerPresence::Unknown);
}

#[test]
fn control_server_is_part_of_identity() {
    let mut inventory = Inventory::default();
    inventory
        .replace(&status("a", vec![peer("p", "A", PeerPresence::Online)]))
        .unwrap();
    let mut other = profile("a");
    other.control_server = "other-control".into();
    assert!(inventory.get(&other, "p").is_none());
}

#[test]
fn missing_peer_is_removed_from_observation() {
    let mut inventory = Inventory::default();
    inventory
        .replace(&status("a", vec![peer("p", "A", PeerPresence::Online)]))
        .unwrap();
    inventory.replace(&status("a", Vec::new())).unwrap();
    assert!(inventory.is_empty());
    assert!(inventory.profile().is_some());
}

#[test]
fn duplicate_id_invalidates_entire_inventory() {
    let mut inventory = Inventory::default();
    inventory
        .replace(&status("a", vec![peer("p", "A", PeerPresence::Online)]))
        .unwrap();
    assert_eq!(
        inventory.replace(&status(
            "b",
            vec![
                peer("p", "B", PeerPresence::Online),
                peer("p", "C", PeerPresence::Offline),
            ],
        )),
        Err(InventoryError::DuplicatePeerId)
    );
    assert!(inventory.is_empty());
    assert!(inventory.profile().is_none());
}

#[test]
fn whitespace_id_invalidates_observation() {
    let mut inventory = Inventory::default();
    assert_eq!(
        inventory.replace(&status("a", vec![peer(" ", "A", PeerPresence::Online)])),
        Err(InventoryError::EmptyPeerId)
    );
    assert!(inventory.observed_at().is_none());
}

#[test]
fn stopped_or_unidentified_backend_exposes_no_peers() {
    let mut inventory = Inventory::default();
    let mut snapshot = status("a", vec![peer("p", "A", PeerPresence::Online)]);
    inventory.replace(&snapshot).unwrap();
    snapshot.state = BackendState::Stopped;
    inventory.replace(&snapshot).unwrap();
    assert!(inventory.is_empty());
    snapshot.state = BackendState::Running;
    snapshot.profile = None;
    inventory.replace(&snapshot).unwrap();
    assert!(inventory.profile().is_none());
}

#[test]
fn unavailable_daemon_clears_observations() {
    let mut inventory = Inventory::default();
    let mut snapshot = status("a", vec![peer("p", "A", PeerPresence::Online)]);
    inventory.replace(&snapshot).unwrap();
    snapshot.availability = Availability::Unavailable;
    inventory.replace(&snapshot).unwrap();
    assert!(inventory.is_empty());
    assert!(inventory.observed_at().is_none());
}

#[test]
fn thousand_synthetic_peers_remain_distinct() {
    let mut inventory = Inventory::default();
    let peers = (0..1000)
        .map(|i| peer(&format!("peer-{i:04}"), "Device", PeerPresence::Unknown))
        .collect();
    inventory.replace(&status("a", peers)).unwrap();
    assert_eq!(inventory.len(), 1000);
    assert!(inventory.get(&profile("a"), "peer-0999").is_some());
}
