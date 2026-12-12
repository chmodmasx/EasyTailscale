//! Explicit, profile-scoped Taildrop send intent. No filesystem or daemon I/O.
use easy_tailscale_core::{BackendState, Capability, Profile, Snapshot};
use std::path::{Path, PathBuf};

mod lifecycle;
mod receive;
pub use lifecycle::{Completion, JobId, Operation, Phase, Progress, Slot, Work};
pub use receive::{Collision, ConfirmedReceive, ReceiveIntent};

/// Returned by a future authoritative Taildrop target adapter, not the
/// ordinary peer list. Never infer eligibility from presence alone.
pub struct Targets {
    pub profile: Profile,
    pub capability: Capability,
    pub eligible_ids: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejection {
    NotReady,
    ProfileChanged,
    CapabilityUnavailable,
    InvalidTarget,
    InvalidFile,
}

/// No Debug implementation: paths and identifiers may be sensitive.
/// A prepared intent is not an executed or confirmed transfer.
pub struct SendIntent {
    profile: Profile,
    target: String,
    file: PathBuf,
}

impl SendIntent {
    pub fn prepare(
        snapshot: &Snapshot,
        targets: &Targets,
        target: &str,
        file: &Path,
    ) -> Result<Self, Rejection> {
        let profile = eligible(snapshot, targets, target)?;
        if !file.is_absolute() || file.file_name().is_none() {
            return Err(Rejection::InvalidFile);
        }
        Ok(Self {
            profile: profile.clone(),
            target: target.to_owned(),
            file: file.to_owned(),
        })
    }

    pub fn file(&self) -> &Path {
        &self.file
    }

    pub fn target(&self) -> &str {
        &self.target
    }

    /// Consumes the selected intent on explicit confirmation. The caller must
    /// supply a fresh authoritative observation and target catalog. A future
    /// adapter must independently enforce identity, file and permission checks.
    pub fn confirm(
        self,
        snapshot: &Snapshot,
        targets: &Targets,
    ) -> Result<ConfirmedSend, Rejection> {
        let profile = eligible(snapshot, targets, &self.target)?;
        if profile != &self.profile {
            return Err(Rejection::ProfileChanged);
        }
        Ok(ConfirmedSend(self))
    }
}

pub struct ConfirmedSend(SendIntent);

impl ConfirmedSend {
    pub fn profile(&self) -> &Profile {
        &self.0.profile
    }

    pub fn target(&self) -> &str {
        self.0.target()
    }

    pub fn file(&self) -> &Path {
        self.0.file()
    }
}

fn eligible<'a>(
    snapshot: &'a Snapshot,
    targets: &Targets,
    target: &str,
) -> Result<&'a Profile, Rejection> {
    let profile = snapshot
        .identified_profile()
        .filter(|_| snapshot.state == BackendState::Running)
        .ok_or(Rejection::NotReady)?;
    if profile != &targets.profile {
        return Err(Rejection::ProfileChanged);
    }
    if targets.capability != Capability::Available {
        return Err(Rejection::CapabilityUnavailable);
    }
    if target.trim().is_empty()
        || snapshot
            .peers
            .iter()
            .filter(|peer| peer.id == target)
            .count()
            != 1
        || targets
            .eligible_ids
            .iter()
            .filter(|id| *id == target)
            .count()
            != 1
    {
        return Err(Rejection::InvalidTarget);
    }
    Ok(profile)
}

#[cfg(test)]
mod tests {
    use super::*;
    use easy_tailscale_core::{Availability, Health, Observation, Peer, PeerPresence};

    fn fixture() -> (Snapshot, Targets) {
        let profile = Profile {
            control_server: "fixture".into(),
            id: "profile-a".into(),
        };
        let snapshot = Snapshot {
            availability: Availability::Ready,
            state: BackendState::Running,
            health: Health::Unknown,
            profile: Some(profile.clone()),
            connection_control: Capability::Unknown,
            observed_at: 1,
            peers: vec![Peer {
                id: "peer-a".into(),
                display_name: "Fixture".into(),
                observation: Observation {
                    unix_seconds: 1,
                    presence: PeerPresence::Online,
                },
            }],
        };
        let targets = Targets {
            profile,
            capability: Capability::Available,
            eligible_ids: vec!["peer-a".into()],
        };
        (snapshot, targets)
    }

    #[test]
    fn explicit_selection_and_confirmation() {
        let (snapshot, targets) = fixture();
        let file = Path::new("/tmp/fixture.txt");
        let intent = SendIntent::prepare(&snapshot, &targets, "peer-a", file).unwrap();
        let confirmed = intent.confirm(&snapshot, &targets).unwrap();
        assert_eq!(confirmed.file(), file);
        assert_eq!(confirmed.target(), "peer-a");
        assert!(confirmed.profile() == &targets.profile);
    }

    #[test]
    fn visible_peer_is_not_necessarily_eligible() {
        let (snapshot, mut targets) = fixture();
        targets.eligible_ids.clear();
        assert!(matches!(
            SendIntent::prepare(&snapshot, &targets, "peer-a", Path::new("/tmp/a")),
            Err(Rejection::InvalidTarget)
        ));
        targets.eligible_ids = vec!["peer-a".into(), "peer-a".into()];
        assert!(matches!(
            SendIntent::prepare(&snapshot, &targets, "peer-a", Path::new("/tmp/a")),
            Err(Rejection::InvalidTarget)
        ));
    }

    #[test]
    fn confirmation_rejects_changed_profile_even_with_same_peer_id() {
        let (mut snapshot, mut targets) = fixture();
        let intent =
            SendIntent::prepare(&snapshot, &targets, "peer-a", Path::new("/tmp/a")).unwrap();
        targets.profile.id = "profile-b".into();
        snapshot.profile = Some(targets.profile.clone());
        assert!(matches!(
            intent.confirm(&snapshot, &targets),
            Err(Rejection::ProfileChanged)
        ));
    }

    #[test]
    fn confirmation_rejects_stopped_daemon_or_lost_capability() {
        let (mut snapshot, mut targets) = fixture();
        let intent =
            SendIntent::prepare(&snapshot, &targets, "peer-a", Path::new("/tmp/a")).unwrap();
        snapshot.state = BackendState::Stopped;
        assert!(matches!(
            intent.confirm(&snapshot, &targets),
            Err(Rejection::NotReady)
        ));
        snapshot.state = BackendState::Running;
        let intent =
            SendIntent::prepare(&snapshot, &targets, "peer-a", Path::new("/tmp/a")).unwrap();
        targets.capability = Capability::Unknown;
        assert!(matches!(
            intent.confirm(&snapshot, &targets),
            Err(Rejection::CapabilityUnavailable)
        ));
    }

    #[test]
    fn reject_relative_path() {
        let (snapshot, targets) = fixture();
        assert!(matches!(
            SendIntent::prepare(&snapshot, &targets, "peer-a", Path::new("-flag")),
            Err(Rejection::InvalidFile)
        ));
    }
}
