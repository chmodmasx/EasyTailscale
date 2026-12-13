//! Explicit local-daemon intent, not a profile-bound operation.
//! Documented up/down for an existing enrollment; a pinned initial-sign-in bridge.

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

fn supported(versions: VersionReport, observed: BackendState) -> bool {
    if versions.same_release() != Some(true)
        || versions.client_development
        || versions.client_unstable
    {
        return false;
    }
    if observed == BackendState::NeedsLogin {
        // The initial-sign-in bridge still uses a release-specific API.
        return versions.client == TESTED;
    }
    // Documented CLI operations: allow matching stable 1.x releases from
    // the verified baseline onward. This is not a certification of every
    // later build; unknown major versions remain outside this contract.
    versions.client.major == 1 && (versions.client.minor, versions.client.patch) >= (104, 7)
}

fn existing_command(intent: LocalIntent, observed: BackendState) -> Option<&'static [&'static str]> {
    match (intent, observed) {
        (LocalIntent::Enable, BackendState::Stopped) => Some(&["up"]),
        (LocalIntent::Disable, BackendState::Running) => Some(&["down"]),
        _ => None,
    }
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
    if !supported(CliStatus.versions().map_err(LocalIntentError::Query)?, observed) {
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
    if let Some(args) = existing_command(intent, observed) {
        // A bare up is the official resume path for an enrolled device.
        // Adding even --timeout changes upstream's no-flags fast path.
        // Bound the child externally; do not pass reset or auth flags.
        return command::invoke_cli(args, TIMEOUT, LIMIT)
            .map(|_| ())
            .map_err(|_| LocalIntentError::WriteUnconfirmed);
    }
    // Initial sign-in still uses the old pinned two-field bridge until
    // the official browser/QR flow is migrated independently. No reset,
    // control server changes, or forced reauthentication.
    let response = command::invoke_cli(
        &[
            "debug",
            "localapi",
            "PATCH",
            "prefs",
            r#"{"WantRunning":true,"WantRunningSet":true}"#,
        ],
        TIMEOUT,
        LIMIT,
    )
    .map_err(|_| LocalIntentError::WriteUnconfirmed)?;
    let prefs: PreferenceResult =
        serde_json::from_slice(&response).map_err(|_| LocalIntentError::WriteUnconfirmed)?;
    if !prefs.want_running {
        return Err(LocalIntentError::WriteUnconfirmed);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_connection_uses_only_documented_bare_commands() {
        assert_eq!(
            existing_command(LocalIntent::Enable, BackendState::Stopped),
            Some(&["up"][..])
        );
        assert_eq!(
            existing_command(LocalIntent::Disable, BackendState::Running),
            Some(&["down"][..])
        );
        assert!(existing_command(LocalIntent::Enable, BackendState::NeedsLogin).is_none());
        assert!(existing_command(LocalIntent::Disable, BackendState::Stopped).is_none());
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
    fn version_gate_distinguishes_public_cli_from_pinned_sign_in() {
        let mut report = VersionReport {
            client: TESTED,
            daemon: Some(TESTED),
            client_development: false,
            client_unstable: false,
        };
        assert!(supported(report, BackendState::Stopped));
        assert!(supported(report, BackendState::NeedsLogin));
        let newer = Release {
            major: 1,
            minor: 106,
            patch: 4,
        };
        report.client = newer;
        report.daemon = Some(newer);
        assert!(supported(report, BackendState::Stopped));
        assert!(supported(report, BackendState::Running));
        assert!(!supported(report, BackendState::NeedsLogin));
        report.client_unstable = true;
        assert!(!supported(report, BackendState::Stopped));
        report.client_unstable = false;
        report.client_development = true;
        assert!(!supported(report, BackendState::Stopped));
        report.client_development = false;
        report.daemon = Some(TESTED);
        assert!(!supported(report, BackendState::Stopped));
        report.daemon = None;
        assert!(!supported(report, BackendState::Stopped));
        for release in [
            Release {
                major: 1,
                minor: 104,
                patch: 6,
            },
            Release {
                major: 2,
                minor: 0,
                patch: 0,
            },
        ] {
            report.client = release;
            report.daemon = Some(release);
            assert!(!supported(report, BackendState::Stopped));
        }
    }
}
