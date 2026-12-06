//! Release-gated, finite, read-only IPN subscription candidate.
//! Signals invalidate a snapshot; they are not authoritative state or identity.

use std::time::Duration;

use easy_tailscale_core::{BackendError, BackendState};
use serde::{Deserialize, de::IgnoredAny};

use crate::process::{self, ProcessEnd};
use crate::{CliStatus, Release, command};

const RELEASE: Release = Release {
    major: 1,
    minor: 104,
    patch: 7,
};
const MAX_FRAME: usize = 256 * 1024;
const MAX_TOTAL: usize = 4 * 1024 * 1024;
const MAX_EVENTS: usize = 4096;
const WINDOW: Duration = Duration::from_secs(75);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IpnSignal {
    State(BackendState),
    Changed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IpnWatchEnd {
    Closed,
    Failed(BackendError),
    Unconfirmed,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Notify {
    version: String,
    state: Option<i32>,
    err_message: Option<IgnoredAny>,
    #[serde(default)]
    suspended: bool,
}

#[derive(Default)]
struct Decoder {
    frame: Vec<u8>,
    events: usize,
}

impl Decoder {
    fn push(
        &mut self,
        chunk: &[u8],
        emit: &mut impl FnMut(IpnSignal) -> Result<(), BackendError>,
    ) -> Result<(), BackendError> {
        for &byte in chunk {
            if byte != b'\n' {
                if self.frame.len() == MAX_FRAME {
                    return Err(BackendError::MalformedResponse);
                }
                self.frame.push(byte);
                continue;
            }
            if self.events == MAX_EVENTS
                || self.frame.iter().find(|byte| !byte.is_ascii_whitespace()) != Some(&b'{')
            {
                return Err(BackendError::MalformedResponse);
            }
            let notify: Notify =
                serde_json::from_slice(&self.frame).map_err(|_| BackendError::MalformedResponse)?;
            self.frame.clear();
            if notify.version.split('-').next() != Some("1.104.7") {
                return Err(BackendError::Unsupported);
            }
            if notify.err_message.is_some() || notify.suspended {
                return Err(BackendError::Unavailable);
            }
            let signal = match notify.state {
                Some(0) => IpnSignal::State(BackendState::NoState),
                Some(1) => IpnSignal::State(BackendState::Unknown),
                Some(2) => IpnSignal::State(BackendState::NeedsLogin),
                Some(3) => IpnSignal::State(BackendState::NeedsMachineAuth),
                Some(4) => IpnSignal::State(BackendState::Stopped),
                Some(5) => IpnSignal::State(BackendState::Starting),
                Some(6) => IpnSignal::State(BackendState::Running),
                Some(_) => return Err(BackendError::Unsupported),
                None if self.events == 0 => return Err(BackendError::MalformedResponse),
                None => IpnSignal::Changed,
            };
            self.events += 1;
            emit(signal)?;
        }
        Ok(())
    }

    fn finish(&self) -> Result<(), BackendError> {
        if self.events == 0 || !self.frame.is_empty() {
            return Err(BackendError::MalformedResponse);
        }
        Ok(())
    }
}

/// Fixed LocalAPI GET via the official CLI. No caller-selected command or URL.
/// The callback must return promptly; it must not perform blocking UI work.
/// The finite window is not a permanent subscription/reconnect policy.
pub fn watch_ipn(
    mut cancelled: impl FnMut() -> bool,
    mut emit: impl FnMut(IpnSignal) -> Result<(), BackendError>,
) -> IpnWatchEnd {
    if cancelled() {
        return IpnWatchEnd::Failed(BackendError::Cancelled);
    }
    let versions = match CliStatus.versions() {
        Ok(report) => report,
        Err(error) => return IpnWatchEnd::Failed(error),
    };
    if versions.client != RELEASE
        || versions.daemon != Some(RELEASE)
        || versions.client_development
        || versions.client_unstable
    {
        return IpnWatchEnd::Failed(BackendError::Unsupported);
    }
    let path = match command::trusted_cli() {
        Ok(path) => path,
        Err(error) => return IpnWatchEnd::Failed(error),
    };
    let mut decoder = Decoder::default();
    match process::stream_waiting(
        path,
        &[
            "debug",
            "localapi",
            "GET",
            "/localapi/v0/watch-ipn-bus?mask=2",
        ],
        WINDOW,
        MAX_TOTAL,
        cancelled,
        |chunk| decoder.push(chunk, &mut emit),
    ) {
        ProcessEnd::Reaped(Ok(())) => match decoder.finish() {
            Ok(()) => IpnWatchEnd::Closed,
            Err(error) => IpnWatchEnd::Failed(error),
        },
        ProcessEnd::NotStarted(error) | ProcessEnd::Reaped(Err(error)) => {
            IpnWatchEnd::Failed(error)
        }
        ProcessEnd::Unconfirmed => IpnWatchEnd::Unconfirmed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arbitrary_chunks_emit_only_typed_signals() {
        let bytes = b"{\"Version\":\"1.104.7-test\",\"State\":6,\"BrowseToURL\":\"private\"}\n{\"Version\":\"1.104.7\",\"State\":4}\n{\"Version\":\"1.104.7\",\"Prefs\":{\"Private\":\"ignored\"}}\n";
        let mut decoder = Decoder::default();
        let mut signals = Vec::new();
        for chunk in bytes.chunks(3) {
            decoder
                .push(chunk, &mut |signal| {
                    signals.push(signal);
                    Ok(())
                })
                .unwrap();
        }
        assert_eq!(decoder.finish(), Ok(()));
        assert_eq!(
            signals,
            [
                IpnSignal::State(BackendState::Running),
                IpnSignal::State(BackendState::Stopped),
                IpnSignal::Changed,
            ]
        );
        assert!(!format!("{signals:?}").contains("private"));
    }

    #[test]
    fn invalid_initial_or_unknown_release_fails_closed() {
        for (line, error) in [
            (
                "{\"Version\":\"1.104.7\",\"State\":null}\n",
                BackendError::MalformedResponse,
            ),
            (
                "{\"Version\":\"1.105.0\",\"State\":6}\n",
                BackendError::Unsupported,
            ),
            (
                "{\"Version\":\"1.104.7\",\"State\":99}\n",
                BackendError::Unsupported,
            ),
            (
                "{\"Version\":\"1.104.7\",\"State\":6,\"ErrMessage\":\"private\"}\n",
                BackendError::Unavailable,
            ),
            (
                "{\"Version\":\"1.104.7\",\"State\":6,\"Suspended\":true}\n",
                BackendError::Unavailable,
            ),
        ] {
            assert_eq!(
                Decoder::default().push(line.as_bytes(), &mut |_| panic!("unexpected signal")),
                Err(error)
            );
        }
    }

    #[test]
    fn incomplete_oversized_and_excessive_frames_fail() {
        let mut decoder = Decoder::default();
        decoder.push(b"{", &mut |_| Ok(())).unwrap();
        assert_eq!(decoder.finish(), Err(BackendError::MalformedResponse));
        assert_eq!(
            decoder.push(&vec![b'x'; MAX_FRAME], &mut |_| Ok(())),
            Err(BackendError::MalformedResponse)
        );
        let mut decoder = Decoder::default();
        for _ in 0..MAX_EVENTS {
            decoder
                .push(b"{\"Version\":\"1.104.7\",\"State\":6}\n", &mut |_| Ok(()))
                .unwrap();
        }
        assert_eq!(
            decoder.push(b"{\"Version\":\"1.104.7\",\"State\":6}\n", &mut |_| Ok(())),
            Err(BackendError::MalformedResponse)
        );
    }

    #[test]
    fn cancellation_before_version_lookup_is_safe() {
        assert_eq!(
            watch_ipn(|| true, |_| panic!("unexpected signal")),
            IpnWatchEnd::Failed(BackendError::Cancelled)
        );
    }
}
