//! Bounded read-only reconciliation after an acknowledged local action.
//! No daemon mutation is possible through the supplied observation interface.

use easy_tailscale_core::BackendState;
use easy_tailscale_ui::{LocalAction, StatusReport};
use std::time::{Duration, Instant};

const MAX_FOLLOW_UP_READS: usize = 8;
const INTERVAL: Duration = Duration::from_millis(250);
const WINDOW: Duration = Duration::from_secs(3);

fn transitional(action: LocalAction, report: &StatusReport) -> bool {
    matches!(
        (action, report.as_ref().map(|status| status.state)),
        (LocalAction::SignIn, Ok(BackendState::Starting))
            | (
                LocalAction::Enable,
                Ok(BackendState::Stopped | BackendState::Starting)
            )
            | (
                LocalAction::Disable,
                Ok(BackendState::Running | BackendState::Starting)
            )
    )
}

pub(crate) fn reconcile(
    action: LocalAction,
    acknowledged: bool,
    mut observe: impl FnMut() -> StatusReport,
    mut wait: impl FnMut(Duration) -> bool,
) -> StatusReport {
    // Every request, even one denied or uncertain, gets a fresh observation.
    let mut latest = observe();
    if !acknowledged {
        return latest;
    }
    for _ in 0..MAX_FOLLOW_UP_READS {
        if !transitional(action, &latest) || !wait(INTERVAL) {
            break;
        }
        latest = observe();
    }
    latest
}

pub(crate) fn observe_after(action: LocalAction, acknowledged: bool) -> StatusReport {
    let deadline = Instant::now() + WINDOW;
    reconcile(
        action,
        acknowledged,
        crate::desktop_read::read_daemon,
        |delay| {
            if Instant::now() + delay >= deadline {
                return false;
            }
            std::thread::sleep(delay);
            Instant::now() < deadline
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use easy_tailscale_core::{BackendError, Health};
    use easy_tailscale_ui::DaemonReport;
    use std::collections::VecDeque;

    fn status(state: BackendState) -> StatusReport {
        Ok(DaemonReport {
            state,
            health: Health::Unknown,
            observed_at: 1,
            devices: Ok(None),
        })
    }

    #[test]
    fn reconnect_follows_transient_states_to_running() {
        let mut reads = VecDeque::from([
            status(BackendState::Stopped),
            status(BackendState::Starting),
            status(BackendState::Running),
        ]);
        let mut waits = 0;
        let latest = reconcile(
            LocalAction::Enable,
            true,
            || reads.pop_front().unwrap(),
            |_| {
                waits += 1;
                true
            },
        );
        assert_eq!(latest.unwrap().state, BackendState::Running);
        assert!(reads.is_empty());
        assert_eq!(waits, 2);
    }

    #[test]
    fn disconnect_follows_running_to_stopped() {
        let mut reads =
            VecDeque::from([status(BackendState::Running), status(BackendState::Stopped)]);
        let latest = reconcile(
            LocalAction::Disable,
            true,
            || reads.pop_front().unwrap(),
            |_| true,
        );
        assert_eq!(latest.unwrap().state, BackendState::Stopped);
        assert!(reads.is_empty());
    }

    #[test]
    fn denied_or_uncertain_write_gets_only_one_read() {
        let latest = reconcile(
            LocalAction::Disable,
            false,
            || status(BackendState::Running),
            |_| panic!("must not wait after denied write"),
        );
        assert_eq!(latest.unwrap().state, BackendState::Running);
    }

    #[test]
    fn no_retry_on_error_or_unexpected_state() {
        for observed in [
            Err(BackendError::Unavailable),
            status(BackendState::NeedsLogin),
            status(BackendState::NeedsMachineAuth),
            status(BackendState::Unknown),
        ] {
            let latest = reconcile(
                LocalAction::Enable,
                true,
                || observed.clone(),
                |_| panic!("must not wait on terminal observation"),
            );
            assert_eq!(latest, observed);
        }
    }

    #[test]
    fn follow_up_reads_are_bounded_and_never_invent_success() {
        let mut count = 0;
        let latest = reconcile(
            LocalAction::Enable,
            true,
            || {
                count += 1;
                status(BackendState::Starting)
            },
            |_| true,
        );
        assert_eq!(count, 1 + MAX_FOLLOW_UP_READS);
        assert_eq!(latest.unwrap().state, BackendState::Starting);
    }

    #[test]
    fn expired_window_keeps_last_real_observation() {
        let mut count = 0;
        let latest = reconcile(
            LocalAction::Enable,
            true,
            || {
                count += 1;
                status(BackendState::Stopped)
            },
            |_| false,
        );
        assert_eq!(count, 1);
        assert_eq!(latest.unwrap().state, BackendState::Stopped);
    }

    #[test]
    fn sign_in_waits_for_needs_login_without_retrying_challenge() {
        let mut reads = VecDeque::from([
            status(BackendState::Starting),
            status(BackendState::NeedsLogin),
        ]);
        let latest = reconcile(
            LocalAction::SignIn,
            true,
            || reads.pop_front().unwrap(),
            |_| true,
        );
        assert_eq!(latest.unwrap().state, BackendState::NeedsLogin);
        assert!(reads.is_empty());
    }
}
