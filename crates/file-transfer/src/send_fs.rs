//! Descriptor-bound local send source. No daemon or network access.
use rustix::fs::{self, CWD, FileType, Mode, OFlags, ResolveFlags};
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendFsError {
    InvalidPath,
    NotRegular,
    Changed,
    Io(io::ErrorKind),
}

fn io_error(error: io::Error) -> SendFsError {
    SendFsError::Io(error.kind())
}

fn os_error(error: rustix::io::Errno) -> SendFsError {
    io_error(io::Error::from_raw_os_error(error.raw_os_error()))
}

/// An opened regular file held from explicit local approval to dispatch.
/// Opening a descriptor is not permission to transmit its contents.
pub struct SendSource {
    file: File,
    size: u64,
}

impl SendSource {
    pub fn open(path: &Path) -> Result<Self, SendFsError> {
        if !path.is_absolute() || path.file_name().is_none() {
            return Err(SendFsError::InvalidPath);
        }
        // O_PATH inspects the object without opening a device or FIFO for I/O.
        let handle = fs::openat2(
            CWD,
            path,
            OFlags::PATH | OFlags::CLOEXEC,
            Mode::empty(),
            ResolveFlags::NO_SYMLINKS,
        )
        .map_err(os_error)?;
        let before = fs::fstat(&handle).map_err(os_error)?;
        if !FileType::from_raw_mode(before.st_mode).is_file() {
            return Err(SendFsError::NotRegular);
        }
        // Follow only the kernel reference to our still-owned descriptor.
        let file = File::open(format!("/proc/self/fd/{}", handle.as_raw_fd())).map_err(io_error)?;
        let after = fs::fstat(&file).map_err(os_error)?;
        if before.st_dev != after.st_dev
            || before.st_ino != after.st_ino
            || !FileType::from_raw_mode(after.st_mode).is_file()
        {
            return Err(SendFsError::Changed);
        }
        let size = u64::try_from(after.st_size).map_err(|_| SendFsError::Changed)?;
        Ok(Self { file, size })
    }

    pub fn size(&self) -> u64 {
        self.size
    }

    /// Bound the reader to the approved byte count. This is not a snapshot
    /// against concurrent in-place writes.
    pub fn into_reader(self) -> impl Read {
        self.file.take(self.size)
    }
}

#[cfg(all(test, feature = "local-fs-tests"))]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn replacement_of_path_does_not_redirect_open_source() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("source");
        std::fs::write(&path, b"approved").unwrap();
        let source = SendSource::open(&path).unwrap();
        assert_eq!(source.size(), 8);
        std::fs::rename(&path, temp.path().join("old")).unwrap();
        std::fs::write(&path, b"other").unwrap();
        let mut bytes = Vec::new();
        source.into_reader().read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, b"approved");
    }

    #[test]
    fn reject_symlinks_directories_and_relative_paths() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("source");
        std::fs::write(&path, b"data").unwrap();
        let alias = temp.path().join("alias");
        symlink(&path, &alias).unwrap();
        assert!(SendSource::open(&alias).is_err());
        assert!(matches!(
            SendSource::open(temp.path()),
            Err(SendFsError::NotRegular)
        ));
        assert!(matches!(
            SendSource::open(Path::new("relative")),
            Err(SendFsError::InvalidPath)
        ));
    }

    #[test]
    fn fifo_is_not_opened_for_reading() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("fifo");
        rustix::fs::mknodat(
            CWD,
            &path,
            FileType::Fifo,
            Mode::RUSR | Mode::WUSR,
            0,
        )
        .unwrap();
        assert!(matches!(
            SendSource::open(&path),
            Err(SendFsError::NotRegular)
        ));
    }
}
