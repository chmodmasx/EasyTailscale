//! Read-only composition between the daemon adapter and presentation.

use easy_tailscale_tailscale_client::{
    CliStatus, ObservedDevice, ReadObservation, ReportedPresence,
};
use easy_tailscale_ui::{
    DaemonReport, DeviceList, DeviceRow, EnrollmentObservation, PendingQr, PendingReport, Presence,
    StatusReport,
};

fn row(device: ObservedDevice) -> DeviceRow {
    DeviceRow {
        name: device.name,
        presence: match device.presence {
            ReportedPresence::Online => Presence::ReportedOnline,
            ReportedPresence::NotReportedOnline => Presence::NotReportedOnline,
            ReportedPresence::Unknown => Presence::Unknown,
        },
    }
}

fn project(observation: ReadObservation) -> DaemonReport {
    let status = observation.status;
    let devices = observation.inventory.map(|inventory| {
        inventory.map(|network| DeviceList {
            local: row(network.local),
            peers: network.peers.into_iter().map(row).collect(),
        })
    });
    DaemonReport {
        state: status.state,
        health: status.health,
        observed_at: status.observed_at,
        devices,
    }
}

pub fn read_daemon() -> StatusReport {
    CliStatus.observe().map(project)
}

/// Explicit request only; separate from the regular status report.
pub fn read_pending_authorization() -> PendingReport {
    CliStatus
        .pending_authorization()
        .map(|challenge| challenge.map(|challenge| PendingQr::from_verified_url(challenge.url())))
}

/// Only the explicit QR observation worker uses this comparison service.
pub fn observe_enrollment(expected: &str) -> EnrollmentObservation {
    match CliStatus.observe_enrollment(expected) {
        Ok((_, true)) => EnrollmentObservation::Unchanged,
        Ok((observation, false)) => EnrollmentObservation::Changed(Ok(project(observation))),
        Err(error) => EnrollmentObservation::Changed(Err(error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use easy_tailscale_core::{BackendError, BackendState};
    use easy_tailscale_tailscale_client::decode_observation;

    #[test]
    fn project_preserves_presence_without_exposing_backend_identity() {
        let report = project(decode_observation(
            br#"{"BackendState":"Running","Health":[],"CurrentTailnet":{"StableID":"private-network"},
            "Self":{"ID":"local-id","HostName":"Local","InNetworkMap":true},
            "Peer":{"key-a":{"ID":"peer-id","HostName":"Peer","Online":false,"InNetworkMap":true}}}"#,
            42,
        ).unwrap());
        assert_eq!(report.observed_at, 42);
        let devices = report.visible_devices().unwrap();
        assert_eq!(devices.local.name, "Local");
        assert_eq!(devices.peers[0].presence, Presence::NotReportedOnline);
        let debug = format!("{report:?}");
        for private in ["private-network", "local-id", "peer-id", "Local", "Peer"] {
            assert!(!debug.contains(private));
        }
    }

    #[test]
    fn malformed_inventory_preserves_status() {
        let report =
            project(decode_observation(br#"{"BackendState":"Running","Peer":[]}"#, 1).unwrap());
        assert_eq!(report.state, BackendState::Running);
        assert!(matches!(
            report.devices,
            Err(BackendError::MalformedResponse)
        ));
        assert!(report.visible_devices().is_none());
    }
}
