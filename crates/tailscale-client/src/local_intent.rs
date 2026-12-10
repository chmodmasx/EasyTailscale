//! Explicit local-daemon intent, not a profile-bound operation.
//! Only the pinned upstream CLI and a fixed WantRunning mask are used.

use std::time::Duration;

use easy_tailscale_core::{BackendError, BackendState, StatusSource};
use serde::Deserialize;

use crate::{CliStatus, Release, VersionReport, command};

const TESTED: Release = Release {
    major: 1,
    minor: 104,
    patch: 7,
};
const TIMEOUT: Duration = Duration::from_secs(5);
const LIMIT: usize = 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalIntent {
    Enable,
    Disable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalIntentError {
    UnsupportedRelease,
    AccessUnverified,
    StateChanged,
    Query(BackendError),
    WriteUnconfirmed,
}

impl LocalIntent {
    fn body(self) -> &'static str {
        match self {
            Self::Enable => r#"{"WantRunning":true,"WantRunningSet":true}"#,
            Self::Disable => r#"{"WantRunning":false,"WantRunningSet":true}"#,
        }
    }

    fn accepts(self, state: BackendState) -> bool {
        matches!(
            (self, state),
            (
                Self::Enable,
                BackendState::Stopped | BackendState::NeedsLogin
            ) | (Self::Disable, BackendState::Running)
        )
    }
}

fn supported(versions: VersionReport) -> bool {
    versions.client == TESTED
        && versions.daemon == Some(TESTED)
        && !versions.client_development
        && !versions.client_unstable
}

#[derive(Deserialize)]
struct PreferenceResult {
    #[serde(rename = "WantRunning")]
    want_running: bool,
}

/// Acknowledgment is not proof of Running or Stopped; callers reconcile.
/// This operation targets the daemon's current profile at execution time.
/// It requires explicit device-scoped consent, not consent for a named
/// profile. Independent writers can still change the active profile.
/// No automatic retry, elevation, profile switch or forced reauthentication.
pub fn request_local_intent(
    intent: LocalIntent,
    observed: BackendState,
) -> Result<(), LocalIntentError> {
    if !intent.accepts(observed) {
        return Err(LocalIntentError::StateChanged);
    }
    if !supported(CliStatus.versions().map_err(LocalIntentError::Query)?) {
        return Err(LocalIntentError::UnsupportedRelease);
    }
    // The upstream list endpoint requires PermitWrite even for GET.
    // Nonzero exit is intentionally not classified as a certain 403.
    command::read_cli(&["switch", "--list", "--json"], TIMEOUT, LIMIT)
        .map_err(|_| LocalIntentError::AccessUnverified)?;
    let fresh = CliStatus.status().map_err(LocalIntentError::Query)?;
    if fresh.state != observed {
        return Err(LocalIntentError::StateChanged);
    }
    // The official systray uses this same two-field mask. The CLI debug
    // bridge is release-specific and is not exposed as a generic app API.
    let response = command::invoke_cli(
        &["debug", "localapi", "PATCH", "prefs", intent.body()],
        TIMEOUT,
        LIMIT,
    )
    .map_err(|_| LocalIntentError::WriteUnconfirmed)?;
    let prefs: PreferenceResult =
        serde_json::from_slice(&response).map_err(|_| LocalIntentError::WriteUnconfirmed)?;
    if prefs.want_running != (intent == LocalIntent::Enable) {
        return Err(LocalIntentError::WriteUnconfirmed);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_want_running_mask_is_sent() {
        for (intent, value) in [(LocalIntent::Enable, true), (LocalIntent::Disable, false)] {
            let body: serde_json::Value = serde_json::from_str(intent.body()).unwrap();
            assert_eq!(body.as_object().unwrap().len(), 2);
            assert_eq!(body["WantRunning"], value);
            assert_eq!(body["WantRunningSet"], true);
        }
    }

    #[test]
    fn state_gate_does_not_force_reauthentication() {
        assert!(LocalIntent::Enable.accepts(BackendState::NeedsLogin));
        assert!(LocalIntent::Enable.accepts(BackendState::Stopped));
        assert!(!LocalIntent::Enable.accepts(BackendState::Running));
        assert!(!LocalIntent::Enable.accepts(BackendState::NeedsMachineAuth));
        assert!(LocalIntent::Disable.accepts(BackendState::Running));
        assert!(!LocalIntent::Disable.accepts(BackendState::Starting));
    }

    #[test]
    fn version_gate_rejects_untested_or_development_builds() {
        let mut report = VersionReport {
            client: TESTED,
            daemon: Some(TESTED),
            client_development: false,
            client_unstable: false,
        };
        assert!(supported(report));
        for release in [
            Release {
                major: 1,
                minor: 106,
                patch: 4,
            },
            Release {
                major: 1,
                minor: 104,
                patch: 6,
            },
        ] {
            assert!(!supported(VersionReport {
                client: release,
                daemon: Some(release),
                ..report
            }));
            assert!(!supported(VersionReport {
                daemon: Some(release),
                ..report
            }));
            assert!(!supported(VersionReport {
                client: release,
                ..report
            }));
        }
        report.client_unstable = true;
        assert!(!supported(report));
        report.client_unstable = false;
        report.client_development = true;
        assert!(!supported(report));
        report.client_development = false;
        report.daemon = None;
        assert!(!supported(report));
    }
}
