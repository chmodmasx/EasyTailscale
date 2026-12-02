#![cfg(all(feature = "desktop", target_os = "linux"))]

use easy_tailscale_app::desktop_action::apply_local_action;
use easy_tailscale_app::desktop_read::read_daemon;
use easy_tailscale_core::{BackendError, BackendState};
use easy_tailscale_ui::{ActionError, LocalAction};
use std::time::{Duration, Instant};

#[test]
#[ignore = "requires the isolated enrolled fixture"]
fn normal_desktop_reads_actual_devices() {
    let report = read_daemon().expect("live desktop report");
    assert_eq!(report.state, BackendState::Running);
    let devices = report.visible_devices().expect("live inventory");
    assert!(devices.local.name == "fixture-a");
    assert_eq!(devices.peers.len(), 1);
    assert!(devices.peers[0].name == "fixture-b");
    println!("Normal desktop projection: actual fixture A and B verified");
}

#[test]
#[ignore = "requires isolated container after daemon shutdown"]
fn normal_desktop_reports_daemon_unavailable() {
    assert!(matches!(
        read_daemon(),
        Err(BackendError::Unavailable | BackendError::Timeout)
    ));
    println!("Normal desktop projection: stopped daemon unavailable");
}

#[test]
#[ignore = "requires isolated enrolled fixture without operator"]
fn desktop_action_denial_reconciles_running() {
    let result = apply_local_action(LocalAction::Disable, BackendState::Running);
    assert_eq!(result.request, Err(ActionError::AccessUnverified));
    let report = result.observation.expect("fresh observation after denial");
    assert_eq!(report.state, BackendState::Running);
    assert!(report.visible_devices().is_some());
    println!("Desktop action denial: fresh Running observation retained");
}

fn await_state(expected: BackendState) {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if let Ok(report) = read_daemon() {
            if report.state == expected {
                return;
            }
        }
        assert!(Instant::now() < deadline, "fixture transition timed out");
        std::thread::sleep(Duration::from_millis(200));
    }
}

#[test]
#[ignore = "requires isolated enrolled fixture with explicit operator"]
fn desktop_action_roundtrip_reconciles_actual_daemon() {
    let before = read_daemon().expect("initial observation");
    assert_eq!(before.state, BackendState::Running);
    let disable = apply_local_action(LocalAction::Disable, BackendState::Running);
    assert_eq!(disable.request, Ok(()));
    assert!(disable.observation.is_ok());
    await_state(BackendState::Stopped);
    assert!(read_daemon().unwrap().visible_devices().is_none());

    let enable = apply_local_action(LocalAction::Enable, BackendState::Stopped);
    assert_eq!(enable.request, Ok(()));
    assert!(enable.observation.is_ok());
    await_state(BackendState::Running);
    let after = read_daemon().expect("reconnected observation");
    let devices = after.visible_devices().expect("reconnected inventory");
    assert_eq!(devices.local.name, "fixture-a");
    assert_eq!(devices.peers.len(), 1);
    assert_eq!(devices.peers[0].name, "fixture-b");
    println!("Desktop action roundtrip: actual daemon and inventory reconciled");
}
