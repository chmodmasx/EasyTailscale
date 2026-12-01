//! Compose one read-only response; inventory errors do not erase valid status.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use easy_tailscale_core::{BackendError, Snapshot, StatusSource};

use crate::{CliStatus, ObservedNetwork, decode_inventory, inventory, status};

const TIMEOUT: Duration = Duration::from_secs(5);

/// A status and optional inventory derived from one response. If the full
/// read fails, a separate minimal read can report status only. No profile
/// or mutation authority is inferred from the inventory.
pub struct ReadObservation {
    pub status: Snapshot,
    pub inventory: Result<Option<ObservedNetwork>, BackendError>,
}

pub fn decode_observation(
    bytes: &[u8],
    observed_at: u64,
) -> Result<ReadObservation, BackendError> {
    let status = status::decode_status_bounded(bytes, observed_at, inventory::LIMIT)?;
    let inventory = decode_inventory(bytes, observed_at);
    Ok(ReadObservation { status, inventory })
}

impl CliStatus {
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
