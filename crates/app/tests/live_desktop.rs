#![cfg(all(feature = "desktop", target_os = "linux"))]

use easy_tailscale_app::desktop_action::apply_local_action;
use easy_tailscale_app::desktop_read::read_daemon;
use easy_tailscale_core::{BackendError, BackendState};
use easy_tailscale_ui::{ActionError, LocalAction};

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

#[test]
#[ignore = "requires isolated enrolled fixture with explicit operator"]
fn desktop_action_roundtrip_reconciles_actual_daemon() {
    let before = read_daemon().expect("initial observation");
    assert_eq!(before.state, BackendState::Running);
    let disable = apply_local_action(LocalAction::Disable, BackendState::Running);
    assert_eq!(disable.request, Ok(()));
    let stopped = disable.observation.expect("reconciled stop");
    assert_eq!(stopped.state, BackendState::Stopped);
    assert!(stopped.visible_devices().is_none());

    let enable = apply_local_action(LocalAction::Enable, BackendState::Stopped);
    assert_eq!(enable.request, Ok(()));
    let after = enable.observation.expect("reconciled reconnect");
    assert_eq!(after.state, BackendState::Running);
    let devices = after.visible_devices().expect("reconnected inventory");
    assert_eq!(devices.local.name, "fixture-a");
    assert_eq!(devices.peers.len(), 1);
    assert_eq!(devices.peers[0].name, "fixture-b");
    println!(
        "Desktop action roundtrip: returned observations reconcile actual daemon without manual refresh"
    );
}
