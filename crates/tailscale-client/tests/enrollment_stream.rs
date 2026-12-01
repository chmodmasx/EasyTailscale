#![cfg(all(feature = "cli", target_os = "linux"))]

use easy_tailscale_tailscale_client::{EnrollmentEvent, EnrollmentStream, StreamError};

const CHALLENGE: &str = r#"{
    "AuthURL": "https://login.tailscale.com/a/synthetic-123",
    "QR": "ignored-synthetic-image",
    "BackendState": "NeedsLogin"
}"#;
const APPROVAL: &str = r#"{"BackendState":"NeedsMachineAuth"}"#;
const RUNNING: &str = r#"{"BackendState":"Running"}"#;

#[test]
fn every_chunk_boundary_is_supported() {
    let source = format!("{CHALLENGE}\n{APPROVAL}\n{RUNNING}\n");
    for split in 0..=source.len() {
        let mut parser = EnrollmentStream::default();
        let mut events = parser.push(&source.as_bytes()[..split]).unwrap();
        events.extend(parser.push(&source.as_bytes()[split..]).unwrap());
        assert_eq!(events.len(), 3);
        assert!(
            matches!(&events[0], EnrollmentEvent::Challenge(value) if value.url().ends_with("synthetic-123"))
        );
        assert!(matches!(events[1], EnrollmentEvent::ApprovalPending));
        assert!(matches!(events[2], EnrollmentEvent::RunningReported));
        assert!(!format!("{events:?}").contains("synthetic-123"));
        parser.finish().unwrap();
    }
}

#[test]
fn byte_at_a_time_and_replacement_challenges() {
    let source = format!(
        "{CHALLENGE}{}",
        CHALLENGE.replace("synthetic-123", "synthetic-456")
    );
    let mut parser = EnrollmentStream::default();
    let mut count = 0;
    for byte in source.bytes() {
        count += parser.push(&[byte]).unwrap().len();
    }
    assert_eq!(count, 2);
    parser.finish().unwrap();
}

#[test]
fn rejects_nonofficial_or_ambiguous_urls() {
    for url in [
        "http://login.tailscale.com/a/test",
        "https://login.tailscale.com.evil.invalid/a/test",
        "https://login.tailscale.com/a/test?redirect=evil",
        "https://login.tailscale.com/a/test#fragment",
        "https://login.tailscale.com/a/",
        "https://login.tailscale.com/a/%2e%2e",
        "https://login.tailscale.com@evil.invalid/a/test",
        "https://login.tailscale.com/a/test/other",
    ] {
        let mut parser = EnrollmentStream::default();
        let data = CHALLENGE.replace("https://login.tailscale.com/a/synthetic-123", url);
        assert_eq!(
            parser.push(data.as_bytes()).unwrap_err(),
            StreamError::Unsupported
        );
        assert_eq!(
            parser.push(RUNNING.as_bytes()).unwrap_err(),
            StreamError::Closed
        );
    }
}

#[test]
fn malformed_duplicate_and_nonobject_records_fail_closed() {
    for input in [
        r#"{"BackendState":"Running","BackendState":"NeedsLogin"}"#,
        r#"{"BackendState":"NeedsLogin","AuthURL":123}"#,
        r#"["Running"]"#,
        "unexpected text",
        r#"{"BackendState":"FutureState"}"#,
    ] {
        let mut parser = EnrollmentStream::default();
        assert!(parser.push(input.as_bytes()).is_err());
        assert_eq!(parser.finish(), Err(StreamError::Closed));
    }
}

#[test]
fn truncated_record_and_eof_without_running_are_distinct() {
    let mut parser = EnrollmentStream::default();
    assert!(parser.push(b"{\"BackendState\":").unwrap().is_empty());
    assert_eq!(parser.finish(), Err(StreamError::Truncated));
    let mut parser = EnrollmentStream::default();
    assert_eq!(parser.push(CHALLENGE.as_bytes()).unwrap().len(), 1);
    // Framing success is not an enrollment success.
    assert_eq!(parser.finish(), Ok(()));
}

#[test]
fn terminal_event_does_not_allow_later_challenge() {
    let mut parser = EnrollmentStream::default();
    assert_eq!(parser.push(RUNNING.as_bytes()).unwrap().len(), 1);
    assert!(parser.push(b" \n").unwrap().is_empty());
    assert_eq!(
        parser.push(CHALLENGE.as_bytes()).unwrap_err(),
        StreamError::Malformed
    );
}

#[test]
fn error_details_are_discarded() {
    let mut parser = EnrollmentStream::default();
    let events = parser.push(br#"{"Error":"private-error-detail"}"#).unwrap();
    assert!(matches!(events[0], EnrollmentEvent::CommandError));
    assert!(!format!("{events:?}").contains("private-error-detail"));
}

#[test]
fn frame_total_and_event_limits_are_enforced() {
    let mut parser = EnrollmentStream::default();
    assert_eq!(
        parser.push(&vec![b' '; 256 * 1024 + 1]).unwrap_err(),
        StreamError::Limit
    );
    let mut parser = EnrollmentStream::default();
    let large = format!("{{\"QR\":\"{}", "x".repeat(64 * 1024));
    assert_eq!(
        parser.push(large.as_bytes()).unwrap_err(),
        StreamError::Limit
    );
    let mut parser = EnrollmentStream::default();
    for _ in 0..32 {
        assert_eq!(parser.push(APPROVAL.as_bytes()).unwrap().len(), 1);
    }
    assert_eq!(
        parser.push(APPROVAL.as_bytes()).unwrap_err(),
        StreamError::Limit
    );
}
