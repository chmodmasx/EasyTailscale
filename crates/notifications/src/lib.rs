//! Redacted notification policy; transport and UI are independent.
//! Only confirmed local daemon transitions are eligible. No peer names,
//! addresses, credentials, authorization URLs, or connectivity promises.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObservedState {
    Running,
    Stopped,
    NeedsLogin,
    NeedsApproval,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    DaemonRunning,
    DaemonStopped,
    SignInRequired,
    ApprovalRequired,
}

impl Notice {
    pub fn body(self) -> &'static str {
        match self {
            Self::DaemonRunning => "Tailscale reports Running.",
            Self::DaemonStopped => "Tailscale reports Stopped.",
            Self::SignInRequired => "Tailscale requires sign-in.",
            Self::ApprovalRequired => "Tailscale requires device approval.",
        }
    }
}

/// Disabled by default. Enabling or losing observations resets the baseline.
/// Monotonic elapsed time is supplied by the caller; no wall-clock assumptions.
#[derive(Default)]
pub struct NotificationPolicy {
    enabled: bool,
    previous: Option<ObservedState>,
    last_sent_ms: Option<u64>,
}

impl NotificationPolicy {
    pub fn set_enabled(&mut self, enabled: bool) {
        if self.enabled != enabled {
            self.enabled = enabled;
            self.previous = None;
            self.last_sent_ms = None;
        }
    }

    pub fn observe(&mut self, state: ObservedState, elapsed_ms: u64) -> Option<Notice> {
        if !self.enabled {
            return None;
        }
        if state == ObservedState::Unknown {
            self.previous = None;
            return None;
        }
        let previous = self.previous.replace(state)?;
        if previous == state {
            return None;
        }
        // Suppress bursts rather than queue stale state transitions.
        if self
            .last_sent_ms
            .is_some_and(|last| elapsed_ms.saturating_sub(last) < 30_000)
        {
            return None;
        }
        let notice = match state {
            ObservedState::Running => Notice::DaemonRunning,
            ObservedState::Stopped => Notice::DaemonStopped,
            ObservedState::NeedsLogin => Notice::SignInRequired,
            ObservedState::NeedsApproval => Notice::ApprovalRequired,
            ObservedState::Unknown => return None,
        };
        self.last_sent_ms = Some(elapsed_ms);
        Some(notice)
    }
}

/// Transport is best-effort. Delivery errors must never affect VPN control.
pub trait NotificationSink {
    fn send(&mut self, notice: Notice) -> bool;
}

#[derive(Default)]
pub struct NoopSink;

impl NotificationSink for NoopSink {
    fn send(&mut self, _notice: Notice) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_and_first_observation_are_silent() {
        let mut policy = NotificationPolicy::default();
        assert_eq!(policy.observe(ObservedState::Running, 0), None);
        policy.set_enabled(true);
        assert_eq!(policy.observe(ObservedState::Stopped, 1), None);
        assert_eq!(
            policy.observe(ObservedState::Running, 2),
            Some(Notice::DaemonRunning)
        );
    }

    #[test]
    fn duplicates_and_bursts_are_suppressed_without_delayed_notice() {
        let mut policy = NotificationPolicy::default();
        policy.set_enabled(true);
        policy.observe(ObservedState::Running, 0);
        assert_eq!(
            policy.observe(ObservedState::Stopped, 1),
            Some(Notice::DaemonStopped)
        );
        assert_eq!(policy.observe(ObservedState::Stopped, 2), None);
        assert_eq!(policy.observe(ObservedState::Running, 3), None);
        assert_eq!(policy.observe(ObservedState::Running, 40_000), None);
        assert_eq!(
            policy.observe(ObservedState::NeedsApproval, 40_001),
            Some(Notice::ApprovalRequired)
        );
    }

    #[test]
    fn uncertain_state_and_reenable_reset_baseline() {
        let mut policy = NotificationPolicy::default();
        policy.set_enabled(true);
        policy.observe(ObservedState::Running, 0);
        assert_eq!(policy.observe(ObservedState::Unknown, 1), None);
        assert_eq!(policy.observe(ObservedState::Stopped, 2), None);
        policy.set_enabled(false);
        policy.set_enabled(true);
        assert_eq!(policy.observe(ObservedState::NeedsLogin, 3), None);
        assert_eq!(
            policy.observe(ObservedState::Stopped, 4),
            Some(Notice::DaemonStopped)
        );
    }

    #[test]
    fn no_notification_service_is_a_noop() {
        assert!(!NoopSink.send(Notice::SignInRequired));
    }
}
