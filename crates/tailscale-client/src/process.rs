//! Internal bounded streaming transport for direct child processes.
//! No shell, inherited environment, privilege changes or public command API.

use std::io::{self, Read};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use easy_tailscale_core::BackendError;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ProcessEnd {
    NotStarted(BackendError),
    Reaped(Result<(), BackendError>),
    Unconfirmed,
}

struct OwnedChild {
    child: Child,
    reaped: bool,
}

impl OwnedChild {
    fn terminate(&mut self) -> bool {
        if self.reaped {
            return true;
        }
        if matches!(self.child.try_wait(), Ok(Some(_))) {
            self.reaped = true;
            return true;
        }
        let _ = self.child.kill();
        self.reaped = self.child.wait().is_ok();
        self.reaped
    }
}

impl Drop for OwnedChild {
    fn drop(&mut self) {
        // Also clean up during unwinding. This is a direct-child contract,
        // not a guarantee about arbitrary descendants or kernel stalls.
        let _ = self.terminate();
    }
}

pub(crate) fn stream(
    program: &Path,
    args: &[&str],
    timeout: Duration,
    limit: usize,
    cancelled: impl FnMut() -> bool,
    consume: impl FnMut(&[u8]) -> Result<(), BackendError>,
) -> ProcessEnd {
    stream_inner(program, args, timeout, limit, false, cancelled, consume)
}

/// Blocking reads with a short timeout for cancellation/deadline checks.
/// Idle streams do not use the finite-command five-millisecond sleep loop.
pub(crate) fn stream_waiting(
    program: &Path,
    args: &[&str],
    timeout: Duration,
    limit: usize,
    cancelled: impl FnMut() -> bool,
    consume: impl FnMut(&[u8]) -> Result<(), BackendError>,
) -> ProcessEnd {
    stream_inner(program, args, timeout, limit, true, cancelled, consume)
}

fn stream_inner(
    program: &Path,
    args: &[&str],
    timeout: Duration,
    limit: usize,
    waiting: bool,
    mut cancelled: impl FnMut() -> bool,
    mut consume: impl FnMut(&[u8]) -> Result<(), BackendError>,
) -> ProcessEnd {
    if cancelled() {
        return ProcessEnd::NotStarted(BackendError::Cancelled);
    }
    let Ok((mut reader, writer)) = UnixStream::pair() else {
        return ProcessEnd::NotStarted(BackendError::Unavailable);
    };
    let configured = if waiting {
        reader.set_read_timeout(Some(Duration::from_millis(250)))
    } else {
        reader.set_nonblocking(true)
    };
    if configured.is_err() {
        return ProcessEnd::NotStarted(BackendError::Unavailable);
    }
    let child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::from(OwnedFd::from(writer)))
        .stderr(Stdio::null())
        .env_clear()
        .env("LANG", "C")
        .spawn();
    let mut child = match child {
        Ok(child) => OwnedChild {
            child,
            reaped: false,
        },
        Err(error) => {
            return ProcessEnd::NotStarted(match error.kind() {
                io::ErrorKind::NotFound => BackendError::Missing,
                io::ErrorKind::PermissionDenied => BackendError::PermissionDenied,
                _ => BackendError::Unavailable,
            });
        }
    };
    let start = Instant::now();
    let result = (|| {
        let mut buffer = [0u8; 8192];
        let mut total = 0;
        let mut eof = false;
        let mut successful = None;
        loop {
            if cancelled() {
                return Err(BackendError::Cancelled);
            }
            if start.elapsed() >= timeout {
                return Err(BackendError::Timeout);
            }
            if !eof {
                match reader.read(&mut buffer) {
                    Ok(0) => eof = true,
                    Ok(n) => {
                        if n > limit.saturating_sub(total) {
                            return Err(BackendError::MalformedResponse);
                        }
                        total += n;
                        consume(&buffer[..n])?;
                    }
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::WouldBlock
                                | io::ErrorKind::Interrupted
                                | io::ErrorKind::TimedOut
                        ) => {}
                    Err(_) => return Err(BackendError::Unavailable),
                }
            }
            if successful.is_none() {
                if let Some(status) = child
                    .child
                    .try_wait()
                    .map_err(|_| BackendError::Unavailable)?
                {
                    child.reaped = true;
                    successful = Some(status.success());
                }
            }
            // Drain stdout even after nonzero exit: the parser may have
            // received a final structured error. EOF alone is not exit.
            if eof {
                if let Some(success) = successful {
                    return if success {
                        Ok(())
                    } else {
                        Err(BackendError::Unavailable)
                    };
                }
            }
            if !waiting || eof {
                thread::sleep(Duration::from_millis(5));
            }
        }
    })();
    if child.terminate() {
        ProcessEnd::Reaped(result)
    } else {
        ProcessEnd::Unconfirmed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn cancel_before_spawn() {
        let end = stream(
            Path::new("/nonexistent/easy-tailscale"),
            &[],
            Duration::from_secs(1),
            16,
            || true,
            |_| panic!("no child output"),
        );
        assert_eq!(end, ProcessEnd::NotStarted(BackendError::Cancelled));
    }

    #[test]
    fn cancellation_of_live_child_returns_reaped() {
        let calls = Cell::new(0);
        let end = stream(
            Path::new("/usr/bin/sleep"),
            &["10"],
            Duration::from_secs(2),
            16,
            || {
                calls.set(calls.get() + 1);
                calls.get() > 3
            },
            |_| Ok(()),
        );
        assert_eq!(end, ProcessEnd::Reaped(Err(BackendError::Cancelled)));
    }

    #[test]
    fn consumer_failure_stops_and_reaps_child() {
        let end = stream(
            Path::new("/usr/bin/yes"),
            &[],
            Duration::from_secs(2),
            1024 * 1024,
            || false,
            |_| Err(BackendError::MalformedResponse),
        );
        assert_eq!(
            end,
            ProcessEnd::Reaped(Err(BackendError::MalformedResponse))
        );
    }

    #[test]
    fn successful_exit_drains_output() {
        let mut data = Vec::new();
        let end = stream(
            Path::new("/usr/bin/printf"),
            &["synthetic"],
            Duration::from_secs(2),
            16,
            || false,
            |chunk| {
                data.extend_from_slice(chunk);
                Ok(())
            },
        );
        assert_eq!(end, ProcessEnd::Reaped(Ok(())));
        assert_eq!(data, b"synthetic");
    }

    #[test]
    fn timeout_returns_reaped_not_success() {
        let end = stream(
            Path::new("/usr/bin/sleep"),
            &["10"],
            Duration::from_millis(50),
            16,
            || false,
            |_| Ok(()),
        );
        assert_eq!(end, ProcessEnd::Reaped(Err(BackendError::Timeout)));
    }

    #[test]
    fn waiting_stream_cancellation_reaps_idle_child() {
        let start = Instant::now();
        let end = stream_waiting(
            Path::new("/usr/bin/sleep"),
            &["10"],
            Duration::from_secs(3),
            16,
            || start.elapsed() >= Duration::from_millis(50),
            |_| panic!("no output expected"),
        );
        assert_eq!(end, ProcessEnd::Reaped(Err(BackendError::Cancelled)));
    }

    #[test]
    fn waiting_stream_drains_and_reaps() {
        let mut output = Vec::new();
        let end = stream_waiting(
            Path::new("/usr/bin/printf"),
            &["synthetic"],
            Duration::from_secs(2),
            16,
            || false,
            |chunk| {
                output.extend_from_slice(chunk);
                Ok(())
            },
        );
        assert_eq!(end, ProcessEnd::Reaped(Ok(())));
        assert_eq!(output, b"synthetic");
    }

    #[test]
    fn nonzero_exit_is_reaped_and_failed() {
        let end = stream(
            Path::new("/usr/bin/false"),
            &[],
            Duration::from_secs(2),
            16,
            || false,
            |_| Ok(()),
        );
        assert_eq!(end, ProcessEnd::Reaped(Err(BackendError::Unavailable)));
    }
}
