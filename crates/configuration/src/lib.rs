//! Versioned, non-secret desktop preferences. No Tailscale daemon access.

use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_BYTES: u64 = 4096;
static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Preferences {
    pub theme: Theme,
    pub close_to_tray: bool,
    pub notifications: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NoConfigDirectory,
    Invalid,
    UnsupportedVersion,
    Unavailable,
    Changed,
}

impl Preferences {
    pub fn encode(self) -> String {
        let theme = match self.theme {
            Theme::System => "system",
            Theme::Light => "light",
            Theme::Dark => "dark",
        };
        format!(
            "version=1\ntheme={theme}\nclose_to_tray={}\nnotifications={}\n",
            self.close_to_tray, self.notifications
        )
    }

    pub fn decode(input: &str) -> Result<Self, Error> {
        if input.len() as u64 > MAX_BYTES {
            return Err(Error::Invalid);
        }
        let mut lines = input.lines();
        match lines.next() {
            Some("version=1") => {}
            Some(line) if line.starts_with("version=") => return Err(Error::UnsupportedVersion),
            _ => return Err(Error::Invalid),
        }
        let mut theme = None;
        let mut close_to_tray = None;
        let mut notifications = None;
        for line in lines {
            let (key, value) = line.split_once('=').ok_or(Error::Invalid)?;
            match key {
                "theme" if theme.is_none() => {
                    theme = Some(match value {
                        "system" => Theme::System,
                        "light" => Theme::Light,
                        "dark" => Theme::Dark,
                        _ => return Err(Error::Invalid),
                    });
                }
                "close_to_tray" if close_to_tray.is_none() => {
                    close_to_tray = Some(value.parse().map_err(|_| Error::Invalid)?);
                }
                "notifications" if notifications.is_none() => {
                    notifications = Some(value.parse().map_err(|_| Error::Invalid)?);
                }
                _ => return Err(Error::Invalid),
            }
        }
        Ok(Self {
            theme: theme.ok_or(Error::Invalid)?,
            close_to_tray: close_to_tray.ok_or(Error::Invalid)?,
            notifications: notifications.ok_or(Error::Invalid)?,
        })
    }
}

#[derive(Clone)]
pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn from_env() -> Result<Self, Error> {
        let xdg = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
        let home = std::env::var_os("HOME").map(PathBuf::from);
        Self::from_bases(xdg.as_deref(), home.as_deref())
    }

    pub fn from_bases(xdg: Option<&Path>, home: Option<&Path>) -> Result<Self, Error> {
        let base = xdg
            .filter(|path| path.is_absolute())
            .map(Path::to_path_buf)
            .or_else(|| {
                home.filter(|path| path.is_absolute())
                    .map(|path| path.join(".config"))
            })
            .ok_or(Error::NoConfigDirectory)?;
        Ok(Self {
            path: base.join("easy-tailscale").join("preferences.conf"),
        })
    }

    /// Missing is a fresh install. Invalid/future files are not replaced.
    pub fn load(&self) -> Result<Preferences, Error> {
        match fs::symlink_metadata(&self.path) {
            Ok(metadata) if metadata.is_file() && metadata.len() <= MAX_BYTES => {}
            Ok(_) => return Err(Error::Invalid),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Preferences::default());
            }
            Err(_) => return Err(Error::Unavailable),
        }
        let file = File::open(&self.path).map_err(|_| Error::Unavailable)?;
        let mut input = Vec::new();
        file.take(MAX_BYTES + 1)
            .read_to_end(&mut input)
            .map_err(|_| Error::Unavailable)?;
        let input = std::str::from_utf8(&input).map_err(|_| Error::Invalid)?;
        Preferences::decode(input)
    }

    /// Atomic replacement on Linux. Detect an ordinary external edit since
    /// load; simultaneous writers are not transactionally coordinated.
    pub fn save(&self, previous: Preferences, next: Preferences) -> Result<(), Error> {
        if self.load()? != previous {
            return Err(Error::Changed);
        }
        let parent = self.path.parent().ok_or(Error::NoConfigDirectory)?;
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(parent)
            .map_err(|_| Error::Unavailable)?;
        let suffix = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let temp = parent.join(format!(".preferences.{}.{suffix}.tmp", std::process::id()));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temp)
            .map_err(|_| Error::Unavailable)?;
        let result = (|| {
            file.write_all(next.encode().as_bytes())?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temp, &self.path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result.map_err(|_| Error::Unavailable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            loop {
                let suffix = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
                let root = std::env::temp_dir()
                    .join(format!("easy-config-{}-{suffix}", std::process::id()));
                match DirBuilder::new().mode(0o700).create(&root) {
                    Ok(()) => return Self(root),
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(error) => panic!("fixture directory: {error}"),
                }
            }
        }

        fn store(&self) -> Store {
            Store::from_bases(Some(&self.0), None).unwrap()
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn xdg_absolute_or_home_fallback() {
        let store = Store::from_bases(Some(Path::new("/config")), None).unwrap();
        assert_eq!(
            store.path,
            Path::new("/config/easy-tailscale/preferences.conf")
        );
        let store =
            Store::from_bases(Some(Path::new("relative")), Some(Path::new("/home/test"))).unwrap();
        assert_eq!(
            store.path,
            Path::new("/home/test/.config/easy-tailscale/preferences.conf")
        );
        assert!(Store::from_bases(None, Some(Path::new("relative"))).is_err());
    }

    #[test]
    fn roundtrip_and_safe_defaults() {
        let fixture = Fixture::new();
        let store = fixture.store();
        let default = Preferences::default();
        assert_eq!(store.load(), Ok(default));
        assert!(!store.path.exists());
        assert!(!default.close_to_tray && !default.notifications);
        let next = Preferences {
            theme: Theme::Dark,
            close_to_tray: true,
            notifications: true,
        };
        store.save(default, next).unwrap();
        assert_eq!(fixture.store().load(), Ok(next));
        let metadata = fs::metadata(&store.path).unwrap();
        assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
        store.save(next, default).unwrap();
        assert_eq!(fixture.store().load(), Ok(default));
    }

    #[test]
    fn corrupt_and_future_files_are_preserved() {
        let fixture = Fixture::new();
        let store = fixture.store();
        fs::create_dir_all(store.path.parent().unwrap()).unwrap();
        for (input, expected) in [
            ("version=2\n", Error::UnsupportedVersion),
            ("version=1\ntheme=dark\n", Error::Invalid),
            ("version=1\ntheme=dark\ntheme=light\n", Error::Invalid),
        ] {
            fs::write(&store.path, input).unwrap();
            assert_eq!(store.load(), Err(expected));
            assert_eq!(
                store.save(Preferences::default(), Preferences::default()),
                Err(expected)
            );
            assert_eq!(fs::read_to_string(&store.path).unwrap(), input);
        }
    }

    #[test]
    fn external_edit_is_not_overwritten() {
        let fixture = Fixture::new();
        let store = fixture.store();
        let old = Preferences::default();
        let new = Preferences {
            theme: Theme::Light,
            ..old
        };
        store.save(old, new).unwrap();
        assert_eq!(store.save(old, old), Err(Error::Changed));
        assert_eq!(store.load(), Ok(new));
    }

    #[test]
    fn oversize_and_symlink_are_rejected() {
        let fixture = Fixture::new();
        let store = fixture.store();
        fs::create_dir_all(store.path.parent().unwrap()).unwrap();
        fs::write(&store.path, vec![b'x'; 4097]).unwrap();
        assert_eq!(store.load(), Err(Error::Invalid));
        fs::remove_file(&store.path).unwrap();
        let target = fixture.0.join("other");
        fs::write(&target, Preferences::default().encode()).unwrap();
        symlink(&target, &store.path).unwrap();
        assert_eq!(store.load(), Err(Error::Invalid));
        assert_eq!(
            store.save(Preferences::default(), Preferences::default()),
            Err(Error::Invalid)
        );
        assert_eq!(
            fs::read_to_string(target).unwrap(),
            Preferences::default().encode()
        );
    }
}
