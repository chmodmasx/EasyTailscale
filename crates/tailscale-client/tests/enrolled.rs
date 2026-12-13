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
    // Fixture-only read of existing preferences. Do not print raw values.
    fn preferences() -> serde_json::Value {
        let output = std::process::Command::new("/usr/bin/tailscale")
            .args(["debug", "localapi", "GET", "prefs"])
            .output()
            .expect("fixture preferences");
        assert!(output.status.success(), "fixture preference read");
        serde_json::from_slice(&output.stdout).expect("fixture preference JSON")
    }
    let before_prefs = preferences();
    let before = CliStatus.inventory().unwrap().unwrap();
    request_local_intent(LocalIntent::Disable, BackendState::Running).expect("disable request");
    wait_for(BackendState::Stopped);
    assert!(CliStatus.inventory().unwrap().is_none());
    request_local_intent(LocalIntent::Enable, BackendState::Stopped).expect("enable request");
    wait_for(BackendState::Running);
    let after = CliStatus.inventory().unwrap().unwrap();
    assert!(before.local.id == after.local.id && before.tailnet_id == after.tailnet_id);
    assert_eq!(after.peers.len(), 1);
    let after_prefs = preferences();
    for key in [
        "ControlURL",
        "Hostname",
        "OperatorUser",
        "CorpDNS",
        "RouteAll",
        "RunSSH",
        "AdvertiseRoutes",
        "AdvertiseTags",
        "ExitNodeID",
        "ExitNodeIP",
        "NetfilterMode",
        "ProfileName",
    ] {
        assert!(before_prefs[key] == after_prefs[key], "preference changed: {key}");
    }
    println!("Local intent: disconnected and reconnected without reenrollment");
    println!("Existing connection preferences preserved: PASS");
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

#[test]
#[ignore = "requires isolated four-daemon testcontrol fixture"]
fn four_node_inventory() {
    let observation = CliStatus.observe().expect("four-node observation");
    assert_eq!(observation.status.state, BackendState::Running);
    let inventory = observation.inventory.unwrap().unwrap();
    assert_eq!(inventory.tailnet_id, "synthetic-network-a");
    assert_eq!(inventory.local.name, "fixture-a");
    assert_eq!(inventory.peers.len(), 3);
    assert_eq!(inventory.observed_at, observation.status.observed_at);
    let mut names = Vec::new();
    for peer in &inventory.peers {
        assert!(peer.id != inventory.local.id, "duplicate local identity");
        names.push(peer.name.as_str());
    }
    names.sort_unstable();
    assert_eq!(names, ["fixture-b", "fixture-c", "fixture-d"]);
    for (index, peer) in inventory.peers.iter().enumerate() {
        assert!(
            inventory.peers[index + 1..]
                .iter()
                .all(|other| other.id != peer.id),
            "duplicate peer identity"
        );
    }
    println!("Four real daemons: three distinct peers verified");
}

#[test]
#[ignore = "requires isolated enrolled fixture with explicit operator"]
fn service_disconnect() {
    request_local_intent(LocalIntent::Disable, BackendState::Running).expect("disable request");
    wait_for(BackendState::Stopped);
    println!("Service gate: actual daemon Stopped");
}

#[test]
#[ignore = "requires isolated stopped fixture with explicit operator"]
fn service_reconnect() {
    request_local_intent(LocalIntent::Enable, BackendState::Stopped).expect("enable request");
    wait_for(BackendState::Running);
    println!("Service gate: actual daemon Running");
}

#[test]
#[ignore = "requires isolated fixture restarted after explicit disconnect"]
fn stopped_after_restart() {
    // Startup may be temporarily unavailable; a Running observation is
    // already a failure, not something to wait away.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    loop {
        match CliStatus.status() {
            Ok(status) if status.state == BackendState::Stopped => break,
            Ok(status) if status.state == BackendState::Running => {
                panic!("FIXTURE_CHECK: unexpected-reconnect");
            }
            _ if std::time::Instant::now() >= deadline => {
                panic!("FIXTURE_CHECK: stopped-restart-timeout");
            }
            _ => std::thread::sleep(std::time::Duration::from_millis(200)),
        }
    }
    // Confirm sustained Stopped status without any mutation.
    for _ in 0..12 {
        let observed = CliStatus.observe().expect("stopped observation");
        assert_eq!(observed.status.state, BackendState::Stopped);
        assert!(observed.inventory.unwrap().is_none());
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    println!("Explicit disconnect persisted across daemon restart: PASS");
}

// The expected URL is deliberately synthetic and never obtained from the
// local provider. Production must not accept the fixture's actual URL.
const SYNTHETIC_EXPECTED: &str = "https://login.tailscale.com/a/synthetic-approval";

#[test]
#[ignore = "requires isolated approval scenario before authentication"]
fn approval_observes_pending() {
    let (report, same) = CliStatus
        .observe_enrollment(SYNTHETIC_EXPECTED)
        .expect("pending observation");
    assert_eq!(report.status.state, BackendState::NeedsLogin);
    assert!(!same);
    assert!(report.inventory.unwrap().is_none());
    assert!(matches!(
        CliStatus.pending_authorization(),
        Err(BackendError::Unsupported)
    ));
    println!("Actual pending state observed; nonofficial QR rejected");
}

#[test]
#[ignore = "requires isolated approval scenario before administrative approval"]
fn approval_observes_admin_required() {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(25);
    loop {
        let (report, same) = CliStatus
            .observe_enrollment(SYNTHETIC_EXPECTED)
            .expect("approval observation");
        assert!(!same);
        match report.status.state {
            BackendState::NeedsMachineAuth => break,
            BackendState::Running => panic!("FIXTURE_CHECK: running-before-approval"),
            _ if std::time::Instant::now() >= deadline => {
                panic!("FIXTURE_CHECK: approval-state-timeout");
            }
            _ => std::thread::sleep(std::time::Duration::from_millis(200)),
        }
    }
    for _ in 0..5 {
        let (report, same) = CliStatus
            .observe_enrollment(SYNTHETIC_EXPECTED)
            .expect("approval state stability");
        assert_eq!(report.status.state, BackendState::NeedsMachineAuth);
        assert!(!same);
        assert!(report.inventory.unwrap().is_none());
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    println!("Actual administrator approval required; no connected inventory");
}

#[test]
#[ignore = "requires isolated approval scenario after administrative approval"]
fn approval_observes_running() {
    wait_for(BackendState::Running);
    let (report, same) = CliStatus
        .observe_enrollment(SYNTHETIC_EXPECTED)
        .expect("running observation");
    assert_eq!(report.status.state, BackendState::Running);
    assert!(!same);
    let inventory = report.inventory.unwrap().unwrap();
    assert_eq!(inventory.local.name, "fixture-a");
    assert_eq!(inventory.tailnet_id, "synthetic-network-a");
    assert!(inventory.peers.is_empty());
    println!("Actual approved daemon Running; identified local inventory recovered");
}

#[test]
#[ignore = "requires isolated external IPN transition fixture"]
fn rust_ipn_observes_external_changes() {
    use easy_tailscale_tailscale_client::{IpnSignal, IpnWatchEnd, watch_ipn};

    let expected = [
        BackendState::Running,
        BackendState::Stopped,
        BackendState::Running,
    ];
    let markers = ["initial-running", "observed-stopped", "observed-running"];
    let mut phase = 0;
    let end = watch_ipn(
        || false,
        |signal| {
            let IpnSignal::State(state) = signal else {
                return Ok(());
            };
            if phase == expected.len() {
                return Ok(());
            }
            if state == expected[phase] {
                println!("IPN_GATE: {}", markers[phase]);
                phase += 1;
                return Ok(());
            }
            if (phase == 1 && state == BackendState::Running)
                || (phase == 2 && matches!(state, BackendState::Stopped | BackendState::Starting))
            {
                return Ok(());
            }
            Err(BackendError::MalformedResponse)
        },
    );
    assert_eq!(phase, expected.len(), "IPN_GATE: incomplete-state-sequence");
    assert_eq!(end, IpnWatchEnd::Closed, "IPN_GATE: unexpected-stream-end");
    println!("IPN_GATE: stream-closed");
}
