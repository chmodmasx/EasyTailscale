//! Toolkit-facing report. No provider IDs, credentials, addresses or keys.

use std::fmt;

use easy_tailscale_core::{Availability, BackendError, BackendState, Capability, Health};
use easy_tailscale_diagnostics::Summary;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    ReportedOnline,
    NotReportedOnline,
    Unknown,
}

#[derive(Clone, PartialEq, Eq)]
pub struct DeviceRow {
    pub name: String,
    pub presence: Presence,
}

#[derive(Clone, PartialEq, Eq)]
pub struct DeviceList {
    pub local: DeviceRow,
    pub peers: Vec<DeviceRow>,
}

impl fmt::Debug for DeviceList {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DeviceList")
            .field("peer_count", &self.peers.len())
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DaemonReport {
    pub state: BackendState,
    pub health: Health,
    pub observed_at: u64,
    pub devices: Result<Option<DeviceList>, BackendError>,
}

impl DaemonReport {
    pub fn visible_devices(&self) -> Option<&DeviceList> {
        if self.state != BackendState::Running {
            return None;
        }
        self.devices.as_ref().ok().and_then(Option::as_ref)
    }
}

pub type StatusReport = Result<DaemonReport, BackendError>;

/// Local report only; never expose names, counts, identifiers or raw errors.
pub fn diagnostic_summary(report: Option<&StatusReport>) -> Summary {
    let (availability, state, health) = match report {
        Some(Ok(status)) => (Availability::Ready, status.state, status.health),
        Some(Err(error)) => (
            match error {
                BackendError::Missing => Availability::Missing,
                BackendError::PermissionDenied => Availability::PermissionDenied,
                BackendError::Unknown => Availability::Unknown,
                _ => Availability::Unavailable,
            },
            BackendState::Unknown,
            Health::Unknown,
        ),
        None => (
            Availability::Unknown,
            BackendState::Unknown,
            Health::Unknown,
        ),
    };
    Summary::from_observation(availability, state, health, Capability::Unknown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostics_invalidate_unavailable_and_exclude_devices() {
        let report = Err(BackendError::PermissionDenied);
        let summary = diagnostic_summary(Some(&report));
        assert_eq!(summary.availability, Availability::PermissionDenied);
        assert_eq!(summary.state, BackendState::Unknown);
        assert_eq!(summary.health, Health::Unknown);
        assert_eq!(diagnostic_summary(None).availability, Availability::Unknown);
    }

    #[test]
    fn nonrunning_report_cannot_expose_devices() {
        let report = DaemonReport {
            state: BackendState::Stopped,
            health: Health::Unknown,
            observed_at: 1,
            devices: Ok(Some(DeviceList {
                local: DeviceRow {
                    name: "private-device".into(),
                    presence: Presence::Unknown,
                },
                peers: Vec::new(),
            })),
        };
        assert!(report.visible_devices().is_none());
        assert!(!format!("{report:?}").contains("private-device"));
    }
}
