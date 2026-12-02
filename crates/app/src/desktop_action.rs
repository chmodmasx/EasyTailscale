//! Composition of an explicitly confirmed daemon-local action and reconciliation.

use easy_tailscale_core::BackendState;
use easy_tailscale_tailscale_client::{LocalIntent, LocalIntentError, request_local_intent};
use easy_tailscale_ui::{ActionError, ActionReport, LocalAction};

pub fn apply_local_action(action: LocalAction, observed: BackendState) -> ActionReport {
    let intent = match action {
        LocalAction::SignIn | LocalAction::Enable => LocalIntent::Enable,
        LocalAction::Disable => LocalIntent::Disable,
    };
    let request = if matches!(
        (action, observed),
        (LocalAction::SignIn, BackendState::NeedsLogin)
            | (LocalAction::Enable, BackendState::Stopped)
            | (LocalAction::Disable, BackendState::Running)
    ) {
        request_local_intent(intent, observed)
    } else {
        Err(LocalIntentError::StateChanged)
    }
    .map_err(|error| match error {
        LocalIntentError::UnsupportedRelease => ActionError::UnsupportedRelease,
        LocalIntentError::AccessUnverified => ActionError::AccessUnverified,
        LocalIntentError::StateChanged => ActionError::StateChanged,
        LocalIntentError::Query(error) => ActionError::Query(error),
        LocalIntentError::WriteUnconfirmed => ActionError::WriteUnconfirmed,
    });
    // Always obtain a new status, including after a failed or uncertain write.
    let mut observation = crate::desktop_read::read_daemon();
    // A successful initial request may briefly report Starting. Never retry
    // the write; a bounded read-only reconciliation can reach NeedsLogin.
    if action == LocalAction::SignIn && request.is_ok() {
        for _ in 0..4 {
            if !matches!(&observation, Ok(status) if status.state == BackendState::Starting) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
            observation = crate::desktop_read::read_daemon();
        }
    }
    ActionReport {
        request,
        observation,
    }
}
