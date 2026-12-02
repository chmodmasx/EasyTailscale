//! Bounded parser for release-specific CLI enrollment events.
//! No subprocess, permission change, or daemon mutation is implemented here.

use std::fmt;

use serde::Deserialize;

const MAX_FRAME: usize = 64 * 1024;
const MAX_TOTAL: usize = 256 * 1024;
const MAX_EVENTS: usize = 32;
const AUTH_PREFIX: &str = "https://login.tailscale.com/a/";

/// Official-provider-only challenge. Never include the URL in Debug output.
pub struct AuthChallenge(String);

impl AuthChallenge {
    pub(crate) fn official(url: String) -> Result<Self, StreamError> {
        let token = url
            .strip_prefix(AUTH_PREFIX)
            .ok_or(StreamError::Unsupported)?;
        if token.is_empty()
            || token.len() > 256
            || !token
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return Err(StreamError::Unsupported);
        }
        Ok(Self(url))
    }

    pub fn url(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for AuthChallenge {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AuthChallenge([redacted])")
    }
}

#[derive(Debug)]
pub enum EnrollmentEvent {
    Challenge(AuthChallenge),
    ApprovalPending,
    RunningReported,
    CommandError,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamError {
    Limit,
    Malformed,
    Unsupported,
    Truncated,
    Closed,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct EventDto {
    #[serde(rename = "AuthURL")]
    auth_url: Option<String>,
    backend_state: Option<String>,
    error: Option<String>,
}

fn event(dto: EventDto) -> Result<EnrollmentEvent, StreamError> {
    if dto.error.as_ref().is_some_and(|value| !value.is_empty()) {
        if dto.auth_url.is_some() {
            return Err(StreamError::Malformed);
        }
        return Ok(EnrollmentEvent::CommandError);
    }
    match (dto.backend_state.as_deref(), dto.auth_url) {
        (Some("NeedsLogin"), Some(url)) => {
            AuthChallenge::official(url).map(EnrollmentEvent::Challenge)
        }
        (Some("NeedsMachineAuth"), None) => Ok(EnrollmentEvent::ApprovalPending),
        (Some("Running"), None) => Ok(EnrollmentEvent::RunningReported),
        _ => Err(StreamError::Unsupported),
    }
}

/// Consumes arbitrarily split pretty-printed JSON records. The owner must
/// discard any displayed challenge on parse failure, cancellation or exit.
/// RunningReported is only a CLI event: fresh daemon reconciliation is mandatory.
#[derive(Default)]
pub struct EnrollmentStream {
    pending: Vec<u8>,
    total: usize,
    events: usize,
    terminal: bool,
    closed: bool,
}

impl EnrollmentStream {
    pub fn push(&mut self, chunk: &[u8]) -> Result<Vec<EnrollmentEvent>, StreamError> {
        if self.closed {
            return Err(StreamError::Closed);
        }
        let result = self.push_inner(chunk);
        if result.is_err() {
            self.closed = true;
            self.pending.clear();
        }
        result
    }

    fn push_inner(&mut self, chunk: &[u8]) -> Result<Vec<EnrollmentEvent>, StreamError> {
        if chunk.len() > MAX_TOTAL.saturating_sub(self.total) {
            return Err(StreamError::Limit);
        }
        self.total += chunk.len();
        self.pending.extend_from_slice(chunk);
        let mut output = Vec::new();
        loop {
            let start = self
                .pending
                .iter()
                .position(|byte| !byte.is_ascii_whitespace());
            let Some(start) = start else {
                self.pending.clear();
                return Ok(output);
            };
            if self.terminal || self.pending[start] != b'{' {
                return Err(StreamError::Malformed);
            }
            let bytes = &self.pending[start..];
            let mut parser = serde_json::Deserializer::from_slice(bytes).into_iter::<EventDto>();
            match parser.next() {
                Some(Ok(dto)) => {
                    let consumed = parser.byte_offset();
                    if consumed > MAX_FRAME || self.events >= MAX_EVENTS {
                        return Err(StreamError::Limit);
                    }
                    let next = event(dto)?;
                    self.terminal = matches!(
                        next,
                        EnrollmentEvent::RunningReported | EnrollmentEvent::CommandError
                    );
                    self.events += 1;
                    self.pending.drain(..start + consumed);
                    output.push(next);
                }
                Some(Err(error)) if error.is_eof() && bytes.len() <= MAX_FRAME => {
                    self.pending.drain(..start);
                    return Ok(output);
                }
                Some(Err(error)) if error.is_eof() => return Err(StreamError::Limit),
                _ => return Err(StreamError::Malformed),
            }
        }
    }

    /// EOF only certifies framing, never successful authentication.
    pub fn finish(&mut self) -> Result<(), StreamError> {
        if self.closed {
            return Err(StreamError::Closed);
        }
        self.closed = true;
        let result = if self.pending.iter().all(u8::is_ascii_whitespace) {
            Ok(())
        } else {
            Err(StreamError::Truncated)
        };
        self.pending.clear();
        result
    }
}
