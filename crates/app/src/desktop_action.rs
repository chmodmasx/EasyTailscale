//! Composition of an explicitly confirmed daemon-local action and reconciliation.

use easy_tailscale_core::BackendState;
use easy_tailscale_tailscale_client::{LocalIntent, LocalIntentError, request_local_intent};
use easy_tailscale_ui::{ActionError, ActionReport, LocalAction};

pub fn apply_local_action(action: LocalAction, observed: BackendState) -> ActionReport {
    let intent = match action {
        LocalAction::Enable => LocalIntent::Enable,
        LocalAction::Disable => LocalIntent::Disable,
    };
    let request = request_local_intent(intent, observed).map_err(|error| match error {
        LocalIntentError::UnsupportedRelease => ActionError::UnsupportedRelease,
        LocalIntentError::AccessUnverified => ActionError::AccessUnverified,
        LocalIntentError::StateChanged => ActionError::StateChanged,
        LocalIntentError::Query(error) => ActionError::Query(error),
        LocalIntentError::WriteUnconfirmed => ActionError::WriteUnconfirmed,
    });
    // Always obtain a new status, including after a failed or uncertain write.
    let observation = crate::desktop_read::read_daemon();
    ActionReport {
        request,
        observation,
    }
}
