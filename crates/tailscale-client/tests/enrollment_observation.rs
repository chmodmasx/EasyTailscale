#![cfg(all(feature = "cli", target_os = "linux"))]

use easy_tailscale_core::{BackendError, BackendState};
use easy_tailscale_tailscale_client::decode_enrollment_observation;

const EXPECTED: &str = "https://login.tailscale.com/a/synthetic-a";

#[test]
fn same_challenge_is_current_only_during_needs_login() {
    let (report, same) = decode_enrollment_observation(
        br#"{"BackendState":"NeedsLogin","AuthURL":"https://login.tailscale.com/a/synthetic-a"}"#,
        42,
        EXPECTED,
    )
    .unwrap();
    assert!(same);
    assert_eq!(report.status.observed_at, 42);
    assert_eq!(report.status.state, BackendState::NeedsLogin);
}

#[test]
fn replacement_missing_and_unsupported_urls_are_not_current() {
    for bytes in [
        br#"{"BackendState":"NeedsLogin","AuthURL":"https://login.tailscale.com/a/synthetic-b"}"#.as_slice(),
        br#"{"BackendState":"NeedsLogin"}"#.as_slice(),
        br#"{"BackendState":"NeedsLogin","AuthURL":""}"#.as_slice(),
        br#"{"BackendState":"NeedsLogin","AuthURL":"https://example.invalid/a/synthetic-a"}"#.as_slice(),
    ] {
        let (report, same) = decode_enrollment_observation(bytes, 1, EXPECTED).unwrap();
        assert!(!same);
        assert_eq!(report.status.state, BackendState::NeedsLogin);
    }
}

#[test]
fn terminal_state_overrides_even_a_matching_url() {
    for (state, expected) in [
        ("Running", BackendState::Running),
        ("NeedsMachineAuth", BackendState::NeedsMachineAuth),
        ("Starting", BackendState::Starting),
        ("Stopped", BackendState::Stopped),
    ] {
        let json = format!(r#"{{"BackendState":"{state}","AuthURL":"{EXPECTED}"}}"#);
        let (report, same) = decode_enrollment_observation(json.as_bytes(), 2, EXPECTED).unwrap();
        assert!(!same);
        assert_eq!(report.status.state, expected);
    }
}

#[test]
fn malformed_challenge_cannot_keep_code_visible() {
    assert!(matches!(
        decode_enrollment_observation(
            br#"{"BackendState":"NeedsLogin","AuthURL":7}"#,
            1,
            EXPECTED,
        ),
        Err(BackendError::MalformedResponse)
    ));
}
