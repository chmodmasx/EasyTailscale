//! Toolkit-facing report. No provider IDs, credentials, addresses or keys.

use std::fmt;

use easy_tailscale_core::{BackendError, BackendState, Health};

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

#[cfg(test)]
mod tests {
    use super::*;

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
