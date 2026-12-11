//! Optional presentation-only notification coordinator.
//! Only accepted daemon reports enter this boundary.

use crate::StatusReport;
use easy_tailscale_core::BackendState;
use easy_tailscale_notifications::{Notice, NotificationPolicy, ObservedState};

#[derive(Default)]
pub(crate) struct Runtime {
    enabled: bool,
    in_flight: bool,
    policy: NotificationPolicy,
}

impl Runtime {
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.policy.set_enabled(enabled);
    }

    pub fn observe(&mut self, report: Option<&StatusReport>, elapsed_ms: u64) -> Option<Notice> {
        let state = match report
            .and_then(|report| report.as_ref().ok())
            .map(|r| r.state)
        {
            Some(BackendState::Running) => ObservedState::Running,
            Some(BackendState::Stopped) => ObservedState::Stopped,
            Some(BackendState::NeedsLogin) => ObservedState::NeedsLogin,
            Some(BackendState::NeedsMachineAuth) => ObservedState::NeedsApproval,
            _ => ObservedState::Unknown,
        };
        let notice = self.policy.observe(state, elapsed_ms)?;
        if self.in_flight {
            return None;
        }
        self.in_flight = true;
        Some(notice)
    }

    pub fn completed(&mut self) {
        self.in_flight = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DaemonReport;
    use easy_tailscale_core::{BackendError, Health};

    fn status(state: BackendState) -> StatusReport {
        Ok(DaemonReport {
            state,
            health: Health::Unknown,
            observed_at: 1,
            devices: Ok(None),
        })
    }

    #[test]
    fn only_opt_in_confirmed_transitions_generate_notices() {
        let mut runtime = Runtime::default();
        let running = status(BackendState::Running);
        let stopped = status(BackendState::Stopped);
        assert_eq!(runtime.observe(Some(&running), 0), None);
        assert_eq!(runtime.observe(Some(&stopped), 1), None);
        runtime.set_enabled(true);
        assert_eq!(runtime.observe(Some(&running), 2), None);
        assert_eq!(
            runtime.observe(Some(&stopped), 3),
            Some(Notice::DaemonStopped)
        );
        runtime.completed();
        assert_eq!(runtime.observe(Some(&stopped), 40_000), None);
        assert_eq!(
            runtime.observe(Some(&running), 40_001),
            Some(Notice::DaemonRunning)
        );
    }

    #[test]
    fn failed_or_transitional_reports_reset_the_baseline() {
        let mut runtime = Runtime::default();
        runtime.set_enabled(true);
        runtime.observe(Some(&status(BackendState::Running)), 0);
        assert_eq!(
            runtime.observe(Some(&Err(BackendError::Unavailable)), 1),
            None
        );
        assert_eq!(
            runtime.observe(Some(&status(BackendState::Stopped)), 2),
            None
        );
        assert_eq!(
            runtime.observe(Some(&status(BackendState::Starting)), 3),
            None
        );
        assert_eq!(
            runtime.observe(Some(&status(BackendState::Running)), 4),
            None
        );
    }

    #[test]
    fn delivery_is_single_flight_even_across_toggle() {
        let mut runtime = Runtime::default();
        let running = status(BackendState::Running);
        let stopped = status(BackendState::Stopped);
        runtime.set_enabled(true);
        runtime.observe(Some(&running), 0);
        assert_eq!(
            runtime.observe(Some(&stopped), 1),
            Some(Notice::DaemonStopped)
        );
        runtime.set_enabled(false);
        runtime.set_enabled(true);
        assert_eq!(runtime.observe(Some(&stopped), 2), None);
        assert_eq!(runtime.observe(Some(&running), 40_000), None);
        runtime.completed();
        assert_eq!(runtime.observe(Some(&running), 80_000), None);
        assert_eq!(
            runtime.observe(Some(&stopped), 80_001),
            Some(Notice::DaemonStopped)
        );
    }
}
