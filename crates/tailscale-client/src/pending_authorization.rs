//! Explicit read of an existing daemon challenge, not enrollment initiation.

use std::time::Duration;

use easy_tailscale_core::{BackendError, BackendState};
use serde::Deserialize;

use crate::{AuthChallenge, CliStatus, decode_status};

const LIMIT: usize = 1024 * 1024;

#[derive(Deserialize)]
struct PendingDto {
    #[serde(rename = "AuthURL")]
    url: Option<String>,
}

/// A status observation is not an operation-scoped enrollment event.
/// Only NeedsLogin and a nonempty official-provider URL are accepted.
/// Never call this on automatic status polling or log its response.
pub fn decode_pending_authorization(bytes: &[u8]) -> Result<Option<AuthChallenge>, BackendError> {
    let status = decode_status(bytes, 0)?;
    if status.state != BackendState::NeedsLogin {
        return Ok(None);
    }
    let dto: PendingDto =
        serde_json::from_slice(bytes).map_err(|_| BackendError::MalformedResponse)?;
    match dto.url {
        Some(url) if !url.is_empty() => AuthChallenge::official(url)
            .map(Some)
            .map_err(|_| BackendError::Unsupported),
        _ => Ok(None),
    }
}

impl CliStatus {
    /// Explicit user-requested lookup. No Start, login, up, or preference write.
    pub fn pending_authorization(&self) -> Result<Option<AuthChallenge>, BackendError> {
        let bytes = crate::command::read_cli(
            &["status", "--json", "--peers=false"],
            Duration::from_secs(5),
            LIMIT,
        )?;
        decode_pending_authorization(&bytes)
    }
}
