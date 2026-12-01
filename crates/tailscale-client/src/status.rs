//! Decode only the minimal daemon status. Identity and peers are withheld.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use easy_tailscale_core::{
    Availability, BackendError, BackendState, Capability, Health, Snapshot, StatusSource,
};
use serde::Deserialize;
use serde::de::IgnoredAny;

const MAX_STATUS_BYTES: usize = 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct StatusDto {
    backend_state: String,
    health: Option<Vec<IgnoredAny>>,
}

/// Unknown fields are ignored rather than retained (including AuthURL,
/// user data and peer keys). Do not infer profile identity from status.
pub fn decode_status(bytes: &[u8], observed_at: u64) -> Result<Snapshot, BackendError> {
    decode_status_bounded(bytes, observed_at, MAX_STATUS_BYTES)
}

pub(crate) fn decode_status_bounded(
    bytes: &[u8],
    observed_at: u64,
    limit: usize,
) -> Result<Snapshot, BackendError> {
    if bytes.len() > limit
        || bytes.iter().find(|byte| !byte.is_ascii_whitespace()) != Some(&b'{')
    {
        return Err(BackendError::MalformedResponse);
    }
    let status: StatusDto =
        serde_json::from_slice(bytes).map_err(|_| BackendError::MalformedResponse)?;
    if status.backend_state.trim().is_empty() {
        return Err(BackendError::MalformedResponse);
    }
    let state = match status.backend_state.as_str() {
        "NoState" => BackendState::NoState,
        "NeedsLogin" => BackendState::NeedsLogin,
        "NeedsMachineAuth" => BackendState::NeedsMachineAuth,
        "Stopped" => BackendState::Stopped,
        "Starting" => BackendState::Starting,
        "Running" => BackendState::Running,
        _ => BackendState::Unknown,
    };
    let health = match status.health {
        Some(problems) if problems.is_empty() => Health::Healthy,
        Some(_) => Health::Degraded,
        None => Health::Unknown,
    };
    Ok(Snapshot {
        availability: Availability::Ready,
        state,
        health,
        profile: None,
        connection_control: Capability::Unknown,
        observed_at,
        peers: Vec::new(),
    })
}

/// Standard Linux package path only; no PATH lookup or sudo. Nonstandard
/// installations are a future explicit configuration and validation task.
#[derive(Default)]
pub struct CliStatus;

impl StatusSource for CliStatus {
    fn status(&mut self) -> Result<Snapshot, BackendError> {
        let bytes = crate::command::read_cli(
            &["status", "--json", "--peers=false"],
            TIMEOUT,
            MAX_STATUS_BYTES,
        )?;
        let observed_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| BackendError::Unknown)?
            .as_secs();
        decode_status(&bytes, observed_at)
    }
}
