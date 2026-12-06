//! Bounded execution of a trusted, fixed local CLI. No shell or raw logging.

use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::Duration;

use crate::process::{self, ProcessEnd};

use easy_tailscale_core::BackendError;

pub(crate) fn read_cli(
    args: &[&str],
    timeout: Duration,
    limit: usize,
) -> Result<Vec<u8>, BackendError> {
    invoke_cli(args, timeout, limit)
}

/// Internal fixed-call transport. Callers own their narrow method contract.
pub(crate) fn invoke_cli(
    args: &[&str],
    timeout: Duration,
    limit: usize,
) -> Result<Vec<u8>, BackendError> {
    read(trusted_cli()?, args, timeout, limit)
}

pub(crate) fn trusted_cli() -> Result<&'static Path, BackendError> {
    let path = Path::new("/usr/bin/tailscale");
    let metadata = path.metadata().map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => BackendError::Missing,
        io::ErrorKind::PermissionDenied => BackendError::PermissionDenied,
        _ => BackendError::Unavailable,
    })?;
    if !metadata.is_file() || metadata.uid() != 0 || metadata.mode() & 0o022 != 0 {
        return Err(BackendError::Unsupported);
    }
    Ok(path)
}

fn read(
    program: &Path,
    args: &[&str],
    timeout: Duration,
    limit: usize,
) -> Result<Vec<u8>, BackendError> {
    let mut output = Vec::new();
    match process::stream(
        program,
        args,
        timeout,
        limit,
        || false,
        |chunk| {
            output.extend_from_slice(chunk);
            Ok(())
        },
    ) {
        ProcessEnd::Reaped(result) => result.map(|()| output),
        ProcessEnd::NotStarted(error) => Err(error),
        ProcessEnd::Unconfirmed => Err(BackendError::Unknown),
    }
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
