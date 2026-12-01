//! Bounded execution of a trusted, fixed local CLI. No shell or raw logging.

use std::io::{self, Read};
use std::os::fd::OwnedFd;
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use easy_tailscale_core::BackendError;

pub(crate) fn read_cli(
    args: &[&str],
    timeout: Duration,
    limit: usize,
) -> Result<Vec<u8>, BackendError> {
    let path = Path::new("/usr/bin/tailscale");
    let metadata = path.metadata().map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => BackendError::Missing,
        io::ErrorKind::PermissionDenied => BackendError::PermissionDenied,
        _ => BackendError::Unavailable,
    })?;
    if !metadata.is_file() || metadata.uid() != 0 || metadata.mode() & 0o022 != 0 {
        return Err(BackendError::Unsupported);
    }
    read(path, args, timeout, limit)
}

fn read(
    program: &Path,
    args: &[&str],
    timeout: Duration,
    limit: usize,
) -> Result<Vec<u8>, BackendError> {
    let (mut reader, writer) = UnixStream::pair().map_err(|_| BackendError::Unavailable)?;
    reader
        .set_nonblocking(true)
        .map_err(|_| BackendError::Unavailable)?;
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::from(OwnedFd::from(writer)))
        .stderr(Stdio::null())
        .env_clear()
        .env("LANG", "C")
        .spawn()
        .map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => BackendError::Missing,
            io::ErrorKind::PermissionDenied => BackendError::PermissionDenied,
            _ => BackendError::Unavailable,
        })?;
    let start = Instant::now();
    let result = (|| {
        let mut output = Vec::new();
        let mut buffer = [0u8; 8192];
        let mut eof = false;
        loop {
            if start.elapsed() >= timeout {
                return Err(BackendError::Timeout);
            }
            if !eof {
                match reader.read(&mut buffer) {
                    Ok(0) => eof = true,
                    Ok(n) => {
                        if n > limit.saturating_sub(output.len()) {
                            return Err(BackendError::MalformedResponse);
                        }
                        output.extend_from_slice(&buffer[..n]);
                    }
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                        ) => {}
                    Err(_) => return Err(BackendError::Unavailable),
                }
            }
            let exited = child.try_wait().map_err(|_| BackendError::Unavailable)?;
            if let Some(status) = exited {
                if !status.success() {
                    return Err(BackendError::Unavailable);
                }
                if eof {
                    return Ok(output);
                }
            }
            thread::sleep(Duration::from_millis(5));
        }
    })();
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn successful_output() {
        assert_eq!(
            read(
                Path::new("/usr/bin/printf"),
                &["hello"],
                Duration::from_secs(2),
                16
            )
            .unwrap(),
            b"hello"
        );
    }

    #[test]
    fn output_limit_is_enforced() {
        assert_eq!(
            read(Path::new("/usr/bin/yes"), &[], Duration::from_secs(2), 16),
            Err(BackendError::MalformedResponse)
        );
    }

    #[test]
    fn timeout_kills_the_cli() {
        assert_eq!(
            read(
                Path::new("/usr/bin/sleep"),
                &["5"],
                Duration::from_millis(50),
                16
            ),
            Err(BackendError::Timeout)
        );
    }

    #[test]
    fn nonzero_exit_is_not_a_successful_observation() {
        assert_eq!(
            read(Path::new("/usr/bin/false"), &[], Duration::from_secs(2), 16),
            Err(BackendError::Unavailable)
        );
    }

    #[test]
    fn missing_executable_is_distinct() {
        assert_eq!(
            read(
                Path::new("/nonexistent/easy-tailscale-test"),
                &[],
                Duration::from_secs(2),
                16
            ),
            Err(BackendError::Missing)
        );
    }
}
