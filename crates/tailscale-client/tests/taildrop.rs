#![cfg(all(feature = "cli", target_os = "linux"))]

use easy_tailscale_tailscale_client::{CliStatus, decode_taildrop_candidates};

#[test]
fn only_explicit_known_eligibility_in_current_inventory() {
    let bytes = br#"{"BackendState":"Running","CurrentTailnet":{"StableID":"fixture"},
      "Self":{"ID":"self","InNetworkMap":true},
      "Peer":{
        "a":{"ID":"a","InNetworkMap":true,"TaildropTarget":1},
        "b":{"ID":"b","InNetworkMap":true,"TaildropTarget":5},
        "c":{"ID":"c","InNetworkMap":true,"TaildropTarget":9},
        "d":{"ID":"d","InNetworkMap":true,"TaildropTarget":99},
        "e":{"ID":"e","InNetworkMap":true},
        "f":{"ID":"f","InNetworkMap":true,"TaildropTarget":1,"ShareeNode":true},
        "g":{"ID":"g","InNetworkMap":true,"TaildropTarget":"available"}
      }}"#;
    let candidates = decode_taildrop_candidates(bytes, 1).unwrap().unwrap();
    let ids: Vec<_> = candidates.iter().map(|peer| peer.id.as_str()).collect();
    assert_eq!(ids, ["a", "b"]);
}

#[test]
fn stopped_is_not_empty_authoritative_catalog() {
    let bytes = br#"{"BackendState":"Stopped","Peer":null}"#;
    assert!(decode_taildrop_candidates(bytes, 1).unwrap().is_none());
}

#[test]
#[ignore = "requires disposable isolated two-daemon fixture"]
fn actual_taildrop_candidate() {
    assert_eq!(
        std::env::var("EASY_FIXTURE_MODE").as_deref(),
        Ok("taildrop-targets")
    );
    let candidates = CliStatus
        .taildrop_candidates()
        .expect("candidate discovery")
        .expect("identified running inventory");
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].name, "fixture-b");
    println!("Real daemon Taildrop candidate: PASS");
}
