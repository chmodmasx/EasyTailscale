#![cfg(all(feature = "cli", target_os = "linux"))]

use easy_tailscale_core::{Availability, BackendError, BackendState, Capability, Health};
use easy_tailscale_tailscale_client::decode_status;

#[test]
fn documented_states_and_future_states() {
    for (wire, expected) in [
        ("NoState", BackendState::NoState),
        ("NeedsLogin", BackendState::NeedsLogin),
        ("NeedsMachineAuth", BackendState::NeedsMachineAuth),
        ("Stopped", BackendState::Stopped),
        ("Starting", BackendState::Starting),
        ("Running", BackendState::Running),
        ("FutureState", BackendState::Unknown),
    ] {
        let json = format!(r#"{{"BackendState":"{wire}","Health":[]}}"#);
        let snapshot = decode_status(json.as_bytes(), 42).unwrap();
        assert_eq!(snapshot.state, expected);
        assert_eq!(snapshot.availability, Availability::Ready);
        assert_eq!(snapshot.observed_at, 42);
    }
}

#[test]
fn sensitive_and_unscoped_fields_are_not_exported() {
    let snapshot = decode_status(
        br#"{"BackendState":"Running","AuthURL":"https://example.invalid/secret",
        "Self":{"ID":"node-a"},"CurrentTailnet":{"Name":"example"},
        "Peer":{"key":{"ID":"peer-a","HostName":"laptop","Online":true}},
        "User":{"1":{"LoginName":"synthetic"}}}"#,
        1,
    )
    .unwrap();
    assert!(snapshot.profile.is_none());
    assert!(snapshot.peers.is_empty());
    assert_eq!(snapshot.connection_control, Capability::Unknown);
}

#[test]
fn malformed_or_ambiguous_status_is_rejected() {
    for raw in [
        "{}",
        "[]",
        r#"["Running",null]"#,
        r#"{"BackendState":null}"#,
        r#"{"BackendState":""}"#,
        r#"{"BackendState":" "}"#,
        r#"{"BackendState":"Running","BackendState":"Stopped"}"#,
        r#"{"BackendState":"Running","Health":123}"#,
        r#"{"BackendState":"Running"} trailing"#,
        r#"{"BackendState":"Running""#,
    ] {
        assert!(matches!(
            decode_status(raw.as_bytes(), 0),
            Err(BackendError::MalformedResponse)
        ));
    }
}

#[test]
fn health_is_conservative() {
    for (raw, health) in [
        (r#"{"BackendState":"Running","Health":[]}"#, Health::Healthy),
        (
            r#"{"BackendState":"Running","Health":["problem"]}"#,
            Health::Degraded,
        ),
        (
            r#"{"BackendState":"Running","Health":null}"#,
            Health::Unknown,
        ),
        (r#"{"BackendState":"Running"}"#, Health::Unknown),
    ] {
        assert_eq!(decode_status(raw.as_bytes(), 0).unwrap().health, health);
    }
}

#[test]
fn oversized_json_rejected() {
    assert!(matches!(
        decode_status(&vec![b' '; 1024 * 1024 + 1], 0),
        Err(BackendError::MalformedResponse)
    ));
}

/// CI supplies the real response of an unregistered, isolated upstream daemon.
/// No fixture generated from a private tailnet is accepted here.
#[test]
#[ignore = "requires isolated upstream daemon fixture"]
fn isolated_daemon_status() {
    let path = std::env::var("EASYTAILSCALE_LIVE_STATUS_FILE").expect("isolated fixture required");
    let bytes = std::fs::read(path).unwrap();
    let status = decode_status(&bytes, 1).unwrap();
    assert_eq!(status.state, BackendState::NeedsLogin);
    assert!(status.profile.is_none());
    assert!(status.peers.is_empty());
    println!("isolated upstream daemon: NeedsLogin verified");
}
