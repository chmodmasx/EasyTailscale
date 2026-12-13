//! Optional Linux-only local inbox sink. No daemon or network I/O.
//! Keep the selected directory open, never overwrite and never publish partial
//! bytes. An unsupported filesystem is an error, not a weaker fallback.

use crate::Collision;
use rustix::fs::{self, AtFlags, CWD, Mode, OFlags, ResolveFlags};
use rustix::io::Errno;
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsRawFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

const NAME_LIMIT: usize = 255;
const RENAME_LIMIT: u32 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceiveFsError {
    InvalidDirectory,
    DirectoryChanged,
    InvalidName,
    SizeMismatch,
    CollisionLimit,
    Cancelled,
    Io(io::ErrorKind),
}

fn os_error(error: Errno) -> ReceiveFsError {
    ReceiveFsError::Io(io::Error::from_raw_os_error(error.raw_os_error()).kind())
}

fn io_error(error: io::Error) -> ReceiveFsError {
    ReceiveFsError::Io(error.kind())
}

/// No Debug implementation: names must not appear in diagnostics.
/// Only Committed represents a synced local file and parent directory.
/// Neither outcome grants authority to delete an upstream inbox entry.
pub enum LocalCommit {
    Skipped,
    Committed(String),
    DurabilityUnconfirmed(String),
}

pub struct ReceiveDirectory {
    path: PathBuf,
    fd: OwnedFd,
}

fn open_directory(path: &Path) -> Result<OwnedFd, ReceiveFsError> {
    if !path.is_absolute() {
        return Err(ReceiveFsError::InvalidDirectory);
    }
    fs::openat2(
        CWD,
        path,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
        ResolveFlags::NO_SYMLINKS,
    )
    .map_err(os_error)
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= NAME_LIMIT
        && name != "."
        && name != ".."
        && !name.contains('/')
        && !name.contains('\\')
        && !name.chars().any(char::is_control)
}

fn renamed(name: &str, index: u32) -> String {
    match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() && !extension.is_empty() => {
            format!("{stem} ({index}).{extension}")
        }
        _ => format!("{name} ({index})"),
    }
}

impl ReceiveDirectory {
    /// Call only for an explicitly approved destination. Refuse symlinks in
    /// every path component; retain the actual directory object, not a string
    /// that can redirect subsequent filesystem calls.
    pub fn open(path: &Path) -> Result<Self, ReceiveFsError> {
        Ok(Self {
            path: path.to_owned(),
            fd: open_directory(path)?,
        })
    }

    fn check_identity(&self) -> Result<(), ReceiveFsError> {
        let current = open_directory(&self.path).map_err(|_| ReceiveFsError::DirectoryChanged)?;
        let original = fs::fstat(&self.fd).map_err(os_error)?;
        let current = fs::fstat(&current).map_err(os_error)?;
        if original.st_dev != current.st_dev || original.st_ino != current.st_ino {
            return Err(ReceiveFsError::DirectoryChanged);
        }
        Ok(())
    }

    /// Caller must supply a bounded/cancellable reader and authoritative size.
    /// This module does not open arbitrary source paths or infer profile scope.
    /// Anonymous staging is cleaned up by closing the file descriptor.
    pub fn stage(
        &self,
        name: &str,
        expected: u64,
        source: impl Read,
    ) -> Result<StagedReceive<'_>, ReceiveFsError> {
        self.stage_cancellable(name, expected, source, &AtomicBool::new(false))
    }

    /// Cooperative cancellation at read and staging boundaries. The reader
    /// itself must bound blocking I/O; cancellation is not a rollback.
    pub fn stage_cancellable(
        &self,
        name: &str,
        expected: u64,
        source: impl Read,
        cancelled: &AtomicBool,
    ) -> Result<StagedReceive<'_>, ReceiveFsError> {
        if cancelled.load(Ordering::Acquire) {
            return Err(ReceiveFsError::Cancelled);
        }
        if !valid_name(name) {
            return Err(ReceiveFsError::InvalidName);
        }
        let limit = expected
            .checked_add(1)
            .ok_or(ReceiveFsError::SizeMismatch)?;
        self.check_identity()?;
        let fd = fs::openat(
            &self.fd,
            ".",
            OFlags::TMPFILE | OFlags::WRONLY | OFlags::CLOEXEC,
            Mode::RUSR | Mode::WUSR,
        )
        .map_err(os_error)?;
        let mut file = File::from(fd);
        let mut input = source.take(limit);
        let mut copied = 0;
        let mut buffer = [0_u8; 16 * 1024];
        loop {
            if cancelled.load(Ordering::Acquire) {
                return Err(ReceiveFsError::Cancelled);
            }
            let read = match input.read(&mut buffer) {
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                result => result.map_err(io_error)?,
            };
            if cancelled.load(Ordering::Acquire) {
                return Err(ReceiveFsError::Cancelled);
            }
            if read == 0 {
                break;
            }
            use std::io::Write;
            file.write_all(&buffer[..read]).map_err(io_error)?;
            copied += read as u64;
        }
        if copied != expected {
            return Err(ReceiveFsError::SizeMismatch);
        }
        file.sync_all().map_err(io_error)?;
        if cancelled.load(Ordering::Acquire) {
            return Err(ReceiveFsError::Cancelled);
        }
        Ok(StagedReceive {
            directory: self,
            file,
            name: name.to_owned(),
        })
    }
}

pub struct StagedReceive<'a> {
    directory: &'a ReceiveDirectory,
    file: File,
    name: String,
}

impl StagedReceive<'_> {
    /// Linux linkat creates the final name atomically and cannot overwrite an
    /// existing directory entry, including a symlink. The only followed link
    /// is the kernel's reference to our still-open anonymous file.
    pub fn commit(self, collision: Collision) -> Result<LocalCommit, ReceiveFsError> {
        self.commit_cancellable(collision, &AtomicBool::new(false))
    }

    /// Once linking succeeds, cancellation must not claim the file vanished.
    pub fn commit_cancellable(
        self,
        collision: Collision,
        cancelled: &AtomicBool,
    ) -> Result<LocalCommit, ReceiveFsError> {
        let source = format!("/proc/self/fd/{}", self.file.as_raw_fd());
        for index in 0..=RENAME_LIMIT {
            let candidate = if index == 0 {
                self.name.clone()
            } else {
                renamed(&self.name, index)
            };
            if !valid_name(&candidate) {
                return Err(ReceiveFsError::CollisionLimit);
            }
            self.directory.check_identity()?;
            if cancelled.load(Ordering::Acquire) {
                return Err(ReceiveFsError::Cancelled);
            }
            match fs::linkat(
                CWD,
                source.as_str(),
                &self.directory.fd,
                candidate.as_str(),
                AtFlags::SYMLINK_FOLLOW,
            ) {
                Ok(()) => {
                    // After the name exists, a sync error is not a rollback.
                    // Report the uncertain result and never auto-retry.
                    if self.file.sync_all().is_err() || fs::fsync(&self.directory.fd).is_err() {
                        return Ok(LocalCommit::DurabilityUnconfirmed(candidate));
                    }
                    return Ok(LocalCommit::Committed(candidate));
                }
                Err(Errno::EXIST) if collision == Collision::Skip => {
                    return Ok(LocalCommit::Skipped);
                }
                Err(Errno::EXIST) => {}
                Err(error) => return Err(os_error(error)),
            }
        }
        Err(ReceiveFsError::CollisionLimit)
    }
}

#[cfg(all(test, feature = "local-fs-tests"))]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    #[test]
    fn cancellation_during_read_or_before_publish_leaves_no_entries() {
        struct CancelOnRead<'a>(&'a AtomicBool);
        impl Read for CancelOnRead<'_> {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                buffer[0] = b'x';
                self.0.store(true, Ordering::Release);
                Ok(1)
            }
        }
        let temp = tempfile::tempdir().unwrap();
        let directory = ReceiveDirectory::open(temp.path()).unwrap();
        let cancelled = AtomicBool::new(false);
        assert!(matches!(
            directory.stage_cancellable("fixture", 1, CancelOnRead(&cancelled), &cancelled),
            Err(ReceiveFsError::Cancelled)
        ));
        assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 0);
        cancelled.store(false, Ordering::Release);
        let stage = directory.stage("fixture", 1, &b"x"[..]).unwrap();
        cancelled.store(true, Ordering::Release);
        assert!(matches!(
            stage.commit_cancellable(Collision::Skip, &cancelled),
            Err(ReceiveFsError::Cancelled)
        ));
        assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 0);
    }

    #[test]
    fn exact_bytes_become_visible_only_after_commit() {
        let temp = tempfile::tempdir().unwrap();
        let directory = ReceiveDirectory::open(temp.path()).unwrap();
        let stage = directory.stage("fixture.txt", 4, &b"data"[..]).unwrap();
        assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 0);
        assert!(matches!(
            stage.commit(Collision::Skip).unwrap(),
            LocalCommit::Committed(name) if name == "fixture.txt"
        ));
        let output = temp.path().join("fixture.txt");
        assert_eq!(std::fs::read(&output).unwrap(), b"data");
        assert_eq!(
            std::fs::metadata(output).unwrap().permissions().mode() & 0o077,
            0
        );
    }

    #[test]
    fn invalid_names_lengths_and_abandoned_staging_leave_no_entries() {
        let temp = tempfile::tempdir().unwrap();
        let directory = ReceiveDirectory::open(temp.path()).unwrap();
        for invalid in ["", ".", "..", "../outside", "/outside", "a\\b", "a\0b"] {
            assert!(matches!(
                directory.stage(invalid, 1, &b"x"[..]),
                Err(ReceiveFsError::InvalidName)
            ));
        }
        for expected in [2, 4] {
            assert!(matches!(
                directory.stage("fixture", expected, &b"abc"[..]),
                Err(ReceiveFsError::SizeMismatch)
            ));
        }
        drop(directory.stage("cancelled", 3, &b"abc"[..]).unwrap());
        assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 0);
    }

    #[test]
    fn late_collision_and_symlink_are_never_overwritten() {
        let temp = tempfile::tempdir().unwrap();
        let destination = temp.path().join("destination");
        std::fs::create_dir(&destination).unwrap();
        let original = temp.path().join("original");
        std::fs::write(&original, b"original").unwrap();
        let directory = ReceiveDirectory::open(&destination).unwrap();
        let staged = directory.stage("fixture.txt", 3, &b"new"[..]).unwrap();
        symlink(&original, destination.join("fixture.txt")).unwrap();
        assert!(matches!(
            staged.commit(Collision::Skip).unwrap(),
            LocalCommit::Skipped
        ));
        let staged = directory.stage("fixture.txt", 3, &b"new"[..]).unwrap();
        assert!(matches!(
            staged.commit(Collision::Rename).unwrap(),
            LocalCommit::Committed(name) if name == "fixture (1).txt"
        ));
        assert_eq!(std::fs::read(&original).unwrap(), b"original");
        assert!(
            std::fs::symlink_metadata(destination.join("fixture.txt"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(
            std::fs::read(destination.join("fixture (1).txt")).unwrap(),
            b"new"
        );
    }

    #[test]
    fn symlinked_and_replaced_directory_are_rejected() {
        let temp = tempfile::tempdir().unwrap();
        let destination = temp.path().join("destination");
        std::fs::create_dir(&destination).unwrap();
        let moved = temp.path().join("moved");
        let alias = temp.path().join("alias");
        symlink(&destination, &alias).unwrap();
        assert!(ReceiveDirectory::open(&alias).is_err());
        let directory = ReceiveDirectory::open(&destination).unwrap();
        let staged = directory.stage("fixture.txt", 3, &b"new"[..]).unwrap();
        std::fs::rename(&destination, &moved).unwrap();
        std::fs::create_dir(&destination).unwrap();
        assert!(matches!(
            staged.commit(Collision::Skip),
            Err(ReceiveFsError::DirectoryChanged)
        ));
        assert_eq!(std::fs::read_dir(destination).unwrap().count(), 0);
        assert_eq!(std::fs::read_dir(moved).unwrap().count(), 0);
    }
}
