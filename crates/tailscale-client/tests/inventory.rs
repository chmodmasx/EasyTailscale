#![cfg(all(feature = "cli", target_os = "linux"))]

use easy_tailscale_core::BackendError;
use easy_tailscale_tailscale_client::{ReportedPresence, decode_inventory};

fn response(peers: &str) -> String {
    format!(
        r#"{{"BackendState":"Running","CurrentTailnet":{{"StableID":"network-a"}},
        "Self":{{"ID":"local-a","HostName":"Local","InNetworkMap":true,"Online":true}},
        "AuthURL":"https://example.invalid/synthetic-secret","Peer":{peers}}}"#
    )
}

#[test]
fn current_netmap_only_and_no_inferred_reachability() {
    let json = response(
        r#"{"key-a":{"ID":"a","HostName":"Laptop","InNetworkMap":true,"Online":true},
        "key-b":{"ID":"b","HostName":"Laptop","InNetworkMap":true,"Online":false},
        "key-c":{"ID":"c","InNetworkMap":true},
        "stale":{"ID":"old","InNetworkMap":false,"Online":true},
        "shared":{"ID":"hidden","InNetworkMap":true,"ShareeNode":true}}"#,
    );
    let inventory = decode_inventory(json.as_bytes(), 42).unwrap().unwrap();
    assert_eq!(inventory.tailnet_id, "network-a");
    assert_eq!(inventory.local.id, "local-a");
    assert_eq!(inventory.observed_at, 42);
    assert_eq!(inventory.peers.len(), 3);
    assert_eq!(inventory.peers[0].presence, ReportedPresence::Online);
    assert_eq!(
        inventory.peers[1].presence,
        ReportedPresence::NotReportedOnline
    );
    assert_eq!(inventory.peers[2].presence, ReportedPresence::Unknown);
    assert_eq!(inventory.peers[2].name, "Unnamed device");
}

#[test]
fn unknown_scope_is_not_an_empty_network() {
    let json = response("null");
    for raw in [
        json.replace("network-a", ""),
        json.replace("local-a", ""),
        json.replace("\"Running\"", "\"Stopped\""),
        json.replace("\"Running\"", "\"NeedsLogin\""),
        json.replace("\"InNetworkMap\":true", "\"InNetworkMap\":false"),
        json.replace(
            "\"CurrentTailnet\":{\"StableID\":\"network-a\"}",
            "\"CurrentTailnet\":null",
        ),
    ] {
        assert!(decode_inventory(raw.as_bytes(), 1).unwrap().is_none());
    }
}

#[test]
fn explicit_empty_peer_map_is_valid() {
    for map in ["null", "{}"] {
        let inventory = decode_inventory(response(map).as_bytes(), 1)
            .unwrap()
            .unwrap();
        assert!(inventory.peers.is_empty());
    }
}

#[test]
fn absent_peer_field_is_not_empty() {
    let raw = response("null").replace(",\"Peer\":null", "");
    assert!(matches!(
        decode_inventory(raw.as_bytes(), 1),
        Err(BackendError::MalformedResponse)
    ));
}

#[test]
fn malformed_and_duplicate_identities_rejected() {
    for raw in [
        r#"{"x":{"ID":"local-a","InNetworkMap":true}}"#,
        r#"{"x":{"ID":"same","InNetworkMap":true},"y":{"ID":"same","InNetworkMap":true}}"#,
        r#"{"x":{"ID":"a","InNetworkMap":true},"x":{"ID":"b","InNetworkMap":true}}"#,
        r#"{"x":{"ID":" ","InNetworkMap":true}}"#,
        r#"{"x":{"InNetworkMap":true}}"#,
        r#"{"x":{"ID":"a","Online":"true","InNetworkMap":true}}"#,
        "[]",
    ] {
        assert!(matches!(
            decode_inventory(response(raw).as_bytes(), 1),
            Err(BackendError::MalformedResponse)
        ));
    }
}

#[test]
fn observed_names_are_bounded_and_control_characters_removed() {
    let json = response(r#"{"x":{"ID":"a","HostName":"lap\u000aname\u202e","InNetworkMap":true}}"#);
    let inv = decode_inventory(json.as_bytes(), 1).unwrap().unwrap();
    assert_eq!(inv.peers[0].name, "lapname");
}

#[test]
fn thousand_peers_and_independent_response_scopes() {
    let peers = (0..1000)
        .map(|i| format!(r#""key-{i}":{{"ID":"node-{i}","InNetworkMap":true}}"#))
        .collect::<Vec<_>>()
        .join(",");
    let json = response(&format!("{{{peers}}}"));
    let first = decode_inventory(json.as_bytes(), 1).unwrap().unwrap();
    assert_eq!(first.peers.len(), 1000);
    let second = decode_inventory(
        response("null")
            .replace("network-a", "network-b")
            .as_bytes(),
        2,
    )
    .unwrap()
    .unwrap();
    assert_ne!(first.tailnet_id, second.tailnet_id);
    assert!(second.peers.is_empty());
}

#[test]
fn output_and_peer_count_bounds() {
    assert!(matches!(
        decode_inventory(&vec![b' '; 8 * 1024 * 1024 + 1], 0),
        Err(BackendError::MalformedResponse)
    ));
    let peers = (0..4097)
        .map(|i| format!(r#""key-{i}":{{"ID":"node-{i}","InNetworkMap":true}}"#))
        .collect::<Vec<_>>()
        .join(",");
    assert!(matches!(
        decode_inventory(response(&format!("{{{peers}}}")).as_bytes(), 0),
        Err(BackendError::MalformedResponse)
    ));
}
