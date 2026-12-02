#![cfg(all(feature = "cli", target_os = "linux"))]

use easy_tailscale_core::BackendError;
use easy_tailscale_tailscale_client::decode_pending_authorization;

#[test]
fn official_pending_url_and_redacted_debug() {
    let challenge = decode_pending_authorization(
        br#"{"BackendState":"NeedsLogin","AuthURL":"https://login.tailscale.com/a/synthetic-pending"}"#,
    )
    .unwrap()
    .unwrap();
    assert!(challenge.url().ends_with("synthetic-pending"));
    assert!(!format!("{challenge:?}").contains("synthetic-pending"));
}

#[test]
fn no_pending_url_or_wrong_state_is_not_authorization() {
    for data in [
        r#"{"BackendState":"NeedsLogin"}"#,
        r#"{"BackendState":"NeedsLogin","AuthURL":""}"#,
        r#"{"BackendState":"NeedsLogin","AuthURL":null}"#,
        r#"{"BackendState":"Running","AuthURL":"https://login.tailscale.com/a/stale"}"#,
        r#"{"BackendState":"NeedsMachineAuth","AuthURL":"https://login.tailscale.com/a/stale"}"#,
    ] {
        assert!(
            decode_pending_authorization(data.as_bytes())
                .unwrap()
                .is_none()
        );
    }
}

#[test]
fn custom_and_malformed_challenges_are_not_displayable() {
    assert!(matches!(
        decode_pending_authorization(
            br#"{"BackendState":"NeedsLogin","AuthURL":"https://example.invalid/auth/test"}"#
        ),
        Err(BackendError::Unsupported)
    ));
    for data in [
        r#"{"BackendState":"NeedsLogin","AuthURL":42}"#,
        r#"{"BackendState":"NeedsLogin","AuthURL":"https://login.tailscale.com/a/a","AuthURL":"https://login.tailscale.com/a/b"}"#,
        r#"{"BackendState":"NeedsLogin","BackendState":"Running"}"#,
    ] {
        assert!(matches!(
            decode_pending_authorization(data.as_bytes()),
            Err(BackendError::MalformedResponse)
        ));
    }
}
