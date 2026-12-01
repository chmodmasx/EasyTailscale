#![cfg(all(feature = "desktop", target_os = "linux"))]

use easy_tailscale_app::desktop_read::read_daemon;
use easy_tailscale_core::{BackendError, BackendState};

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
