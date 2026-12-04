//! Compose one read-only response; inventory errors do not erase valid status.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use easy_tailscale_core::{BackendError, BackendState, Snapshot, StatusSource};

use crate::{
    CliStatus, ObservedNetwork, decode_inventory, decode_pending_authorization, inventory, status,
};

const TIMEOUT: Duration = Duration::from_secs(5);

/// A status and optional inventory derived from one response. If the full
/// read fails, a separate minimal read can report status only. No profile
/// or mutation authority is inferred from the inventory.
pub struct ReadObservation {
    pub status: Snapshot,
    pub inventory: Result<Option<ObservedNetwork>, BackendError>,
}

pub fn decode_observation(bytes: &[u8], observed_at: u64) -> Result<ReadObservation, BackendError> {
    let status = status::decode_status_bounded(bytes, observed_at, inventory::LIMIT)?;
    let inventory = decode_inventory(bytes, observed_at);
    Ok(ReadObservation { status, inventory })
}

/// Compare only within this exact response, not across two daemon reads.
/// A different, absent or nonofficial URL never becomes a new displayed QR.
pub fn decode_enrollment_observation(
    bytes: &[u8],
    observed_at: u64,
    expected: &str,
) -> Result<(ReadObservation, bool), BackendError> {
    let observation = decode_observation(bytes, observed_at)?;
    let same = if observation.status.state == BackendState::NeedsLogin {
        match decode_pending_authorization(bytes) {
            Ok(Some(challenge)) => challenge.url() == expected,
            Ok(None) | Err(BackendError::Unsupported) => false,
            Err(error) => return Err(error),
        }
    } else {
        false
    };
    Ok((observation, same))
}

impl CliStatus {
    /// A single bounded, read-only snapshot; no fallback with a stale URL.
    pub fn observe_enrollment(
        &self,
        expected: &str,
    ) -> Result<(ReadObservation, bool), BackendError> {
        let bytes = crate::command::read_cli(
            &["status", "--json", "--peers=true"],
            TIMEOUT,
            inventory::LIMIT,
        )?;
        let observed_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| BackendError::Unknown)?
            .as_secs();
        decode_enrollment_observation(&bytes, observed_at, expected)
    }

    /// A full response uses the same observation timestamp for both fields.
    /// On command failure, a fresh minimal status may still be available.
    /// Never reuse an earlier inventory with the fallback status.
    pub fn observe(&self) -> Result<ReadObservation, BackendError> {
        match crate::command::read_cli(
            &["status", "--json", "--peers=true"],
            TIMEOUT,
            inventory::LIMIT,
        ) {
            Ok(bytes) => {
                let observed_at = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|_| BackendError::Unknown)?
                    .as_secs();
                decode_observation(&bytes, observed_at)
            }
            Err(error) => {
                let status = CliStatus.status()?;
                Ok(ReadObservation {
                    status,
                    inventory: Err(error),
                })
            }
        }
    }
}
