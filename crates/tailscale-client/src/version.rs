//! Numeric version metadata only. No upstream update check or policy decision.

use std::time::Duration;

use easy_tailscale_core::BackendError;
use serde::Deserialize;

use crate::CliStatus;

const TIMEOUT: Duration = Duration::from_secs(5);
const LIMIT: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Release {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VersionReport {
    pub client: Release,
    pub daemon: Option<Release>,
    pub client_development: bool,
    pub client_unstable: bool,
}

impl VersionReport {
    /// Compares numeric release components, not build provenance or capability.
    pub fn same_release(self) -> Option<bool> {
        self.daemon.map(|daemon| daemon == self.client)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct VersionDto {
    major_minor_patch: String,
    daemon_long: Option<String>,
    #[serde(default)]
    is_dev: bool,
    #[serde(default)]
    unstable_branch: bool,
}

fn component(value: &str) -> Option<u32> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn release(value: &str) -> Option<Release> {
    let mut parts = value.split('.');
    let result = Release {
        major: component(parts.next()?)?,
        minor: component(parts.next()?)?,
        patch: component(parts.next()?)?,
    };
    parts.next().is_none().then_some(result)
}

fn decode(bytes: &[u8], daemon_required: bool) -> Result<VersionReport, BackendError> {
    if bytes.len() > LIMIT || bytes.iter().find(|byte| !byte.is_ascii_whitespace()) != Some(&b'{') {
        return Err(BackendError::MalformedResponse);
    }
    let dto: VersionDto =
        serde_json::from_slice(bytes).map_err(|_| BackendError::MalformedResponse)?;
    let client = release(&dto.major_minor_patch).ok_or(BackendError::MalformedResponse)?;
    let daemon = match dto.daemon_long.as_deref() {
        Some(value) => {
            let base = value
                .split('-')
                .next()
                .ok_or(BackendError::MalformedResponse)?;
            Some(release(base).ok_or(BackendError::MalformedResponse)?)
        }
        None if daemon_required => return Err(BackendError::MalformedResponse),
        None => None,
    };
    Ok(VersionReport {
        client,
        daemon,
        client_development: dto.is_dev,
        client_unstable: dto.unstable_branch,
    })
}

impl CliStatus {
    /// Works without a running daemon. Never queries upstream.
    pub fn client_version(&self) -> Result<VersionReport, BackendError> {
        let bytes = crate::command::read_cli(&["version", "--json"], TIMEOUT, LIMIT)?;
        decode(&bytes, false)
    }

    /// Optional diagnostic; failure must not invalidate a separate status read.
    pub fn versions(&self) -> Result<VersionReport, BackendError> {
        let bytes = crate::command::read_cli(&["version", "--daemon", "--json"], TIMEOUT, LIMIT)?;
        decode(&bytes, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_without_daemon() {
        let result = decode(br#"{"majorMinorPatch":"1.104.7","long":"ignored"}"#, false).unwrap();
        assert_eq!(
            result.client,
            Release {
                major: 1,
                minor: 104,
                patch: 7
            }
        );
        assert_eq!(result.same_release(), None);
    }

    #[test]
    fn daemon_numeric_release_matches_despite_build_suffix() {
        let result = decode(
            br#"{"majorMinorPatch":"1.104.7","daemonLong":"1.104.7-tabc123"}"#,
            true,
        )
        .unwrap();
        assert_eq!(result.same_release(), Some(true));
    }

    #[test]
    fn different_release_and_development_flags() {
        let result = decode(
            br#"{"majorMinorPatch":"1.105.0","daemonLong":"1.104.7-tabc","isDev":true,"unstableBranch":true}"#,
            true,
        )
        .unwrap();
        assert_eq!(result.same_release(), Some(false));
        assert!(result.client_development);
        assert!(result.client_unstable);
    }

    #[test]
    fn malformed_or_missing_required_fields() {
        for bytes in [
            r#"["1.104.7","1.104.7",false,false]"#,
            r#"{"majorMinorPatch":"1.104.7"}"#,
            r#"{"majorMinorPatch":"1.104.7","daemonLong":null}"#,
            r#"{"majorMinorPatch":"1.104","daemonLong":"1.104.7"}"#,
            r#"{"majorMinorPatch":"+1.104.7","daemonLong":"1.104.7"}"#,
            r#"{"majorMinorPatch":"1.104.7","daemonLong":"unknown"}"#,
            r#"{"majorMinorPatch":"1.104.7","majorMinorPatch":"2.0.0","daemonLong":"1.104.7"}"#,
            r#"{"majorMinorPatch":"4294967296.104.7","daemonLong":"1.104.7"}"#,
        ] {
            assert_eq!(
                decode(bytes.as_bytes(), true),
                Err(BackendError::MalformedResponse)
            );
        }
    }
}
