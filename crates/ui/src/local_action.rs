//! Explicit local-daemon consent and presentation state; no CLI dependencies.
use easy_tailscale_core::{BackendError, BackendState};

use crate::StatusReport;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalAction {
    SignIn,
    Enable,
    Disable,
}

impl LocalAction {
    pub(crate) fn for_state(state: BackendState) -> Option<Self> {
        match state {
            BackendState::NeedsLogin => Some(Self::SignIn),
            BackendState::Stopped => Some(Self::Enable),
            BackendState::Running => Some(Self::Disable),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionError {
    UnsupportedRelease,
    AccessUnverified,
    StateChanged,
    Query(BackendError),
    WriteUnconfirmed,
}

#[derive(Clone, Debug)]
pub struct ActionReport {
    pub request: Result<(), ActionError>,
    pub observation: StatusReport,
}

#[derive(Default)]
pub(crate) enum ActionView {
    #[default]
    Idle,
    Confirm(LocalAction, BackendState),
    Working(LocalAction),
    Complete(Result<(), ActionError>),
}

impl ActionView {
    pub fn busy(&self) -> bool {
        matches!(self, Self::Working(_))
    }

    pub fn signing_in(&self) -> bool {
        matches!(self, Self::Working(LocalAction::SignIn))
    }

    pub fn confirming(&self) -> bool {
        matches!(self, Self::Confirm(..))
    }

    pub fn propose(&mut self, state: BackendState) {
        if !self.busy() {
            if let Some(action) = LocalAction::for_state(state) {
                *self = Self::Confirm(action, state);
            }
        }
    }

    pub fn confirm(&mut self, current: BackendState) -> Option<LocalAction> {
        let Self::Confirm(action, expected) = *self else {
            return None;
        };
        if expected != current {
            *self = Self::Idle;
            return None;
        }
        *self = Self::Working(action);
        Some(action)
    }

    pub fn clear(&mut self) {
        if !self.busy() {
            *self = Self::Idle;
        }
    }

    pub fn complete(&mut self, report: Result<(), ActionError>) -> bool {
        if !self.busy() {
            return false;
        }
        *self = Self::Complete(report);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_confirmation_and_fresh_state_required() {
        let mut action = ActionView::default();
        assert_eq!(action.confirm(BackendState::Running), None);
        action.propose(BackendState::Running);
        assert_eq!(action.confirm(BackendState::Stopped), None);
        action.propose(BackendState::Stopped);
        assert_eq!(
            action.confirm(BackendState::Stopped),
            Some(LocalAction::Enable)
        );
        assert!(action.busy());
        action.clear();
        assert!(action.busy());
        assert_eq!(action.confirm(BackendState::Stopped), None);
    }

    #[test]
    fn completion_cannot_start_or_confirm_an_operation() {
        let mut action = ActionView::default();
        assert!(!action.complete(Ok(())));
        action.propose(BackendState::NeedsLogin);
        assert!(!action.complete(Ok(())));
        assert_eq!(
            action.confirm(BackendState::NeedsLogin),
            Some(LocalAction::SignIn)
        );
        assert!(action.complete(Err(ActionError::WriteUnconfirmed)));
        assert!(!action.busy());
        assert_eq!(action.confirm(BackendState::NeedsLogin), None);
    }

    #[test]
    fn approval_and_unknown_states_do_not_offer_writes() {
        for state in [
            BackendState::NeedsMachineAuth,
            BackendState::Starting,
            BackendState::Unknown,
            BackendState::NoState,
        ] {
            let mut action = ActionView::default();
            action.propose(state);
            assert!(!action.confirming());
        }
    }
}
