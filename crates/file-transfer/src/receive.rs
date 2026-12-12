//! Explicit inbox retrieval contract. No automatic inbox draining or overwrite.
use crate::Rejection;
use easy_tailscale_core::{BackendState, Capability, Profile, Snapshot};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Collision {
    #[default]
    Skip,
    Rename,
}

pub struct ReceiveIntent {
    profile: Profile,
    directory: PathBuf,
    collision: Collision,
}

pub struct ConfirmedReceive(ReceiveIntent);

impl ReceiveIntent {
    pub fn prepare(
        snapshot: &Snapshot,
        capability: Capability,
        directory: &Path,
        collision: Collision,
    ) -> Result<Self, Rejection> {
        let profile = ready(snapshot, capability)?;
        if !directory.is_absolute() {
            return Err(Rejection::InvalidFile);
        }
        Ok(Self {
            profile: profile.clone(),
            directory: directory.to_owned(),
            collision,
        })
    }

    pub fn confirm(
        self,
        snapshot: &Snapshot,
        capability: Capability,
    ) -> Result<ConfirmedReceive, Rejection> {
        if ready(snapshot, capability)? != &self.profile {
            return Err(Rejection::ProfileChanged);
        }
        Ok(ConfirmedReceive(self))
    }
}

impl ConfirmedReceive {
    pub fn profile(&self) -> &Profile {
        &self.0.profile
    }

    pub fn directory(&self) -> &Path {
        &self.0.directory
    }

    pub fn collision(&self) -> Collision {
        self.0.collision
    }
}

fn ready(snapshot: &Snapshot, capability: Capability) -> Result<&Profile, Rejection> {
    let profile = snapshot
        .identified_profile()
        .filter(|_| snapshot.state == BackendState::Running)
        .ok_or(Rejection::NotReady)?;
    if capability != Capability::Available {
        return Err(Rejection::CapabilityUnavailable);
    }
    Ok(profile)
}

#[cfg(test)]
mod tests {
    use super::*;
    use easy_tailscale_core::{Availability, Health};

    fn fixture() -> Snapshot {
        Snapshot {
            availability: Availability::Ready,
            state: BackendState::Running,
            health: Health::Unknown,
            profile: Some(Profile {
                control_server: "fixture".into(),
                id: "a".into(),
            }),
            connection_control: Capability::Unknown,
            observed_at: 1,
            peers: Vec::new(),
        }
    }

    #[test]
    fn default_is_skip_and_confirmation_preserves_choice() {
        let snapshot = fixture();
        assert_eq!(Collision::default(), Collision::Skip);
        let path = Path::new("/tmp/fixture");
        for collision in [Collision::Skip, Collision::Rename] {
            let confirmed =
                ReceiveIntent::prepare(&snapshot, Capability::Available, path, collision)
                    .unwrap()
                    .confirm(&snapshot, Capability::Available)
                    .unwrap();
            assert_eq!(confirmed.directory(), path);
            assert_eq!(confirmed.collision(), collision);
        }
    }

    #[test]
    fn reject_relative_destination_and_profile_change() {
        let mut snapshot = fixture();
        assert!(matches!(
            ReceiveIntent::prepare(
                &snapshot,
                Capability::Available,
                Path::new("relative"),
                Collision::Skip
            ),
            Err(Rejection::InvalidFile)
        ));
        let intent = ReceiveIntent::prepare(
            &snapshot,
            Capability::Available,
            Path::new("/tmp/fixture"),
            Collision::Skip,
        )
        .unwrap();
        snapshot.profile.as_mut().unwrap().id = "b".into();
        assert!(matches!(
            intent.confirm(&snapshot, Capability::Available),
            Err(Rejection::ProfileChanged)
        ));
    }
}
