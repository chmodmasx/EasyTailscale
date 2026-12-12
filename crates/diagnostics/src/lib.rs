//! Redacted local diagnostics. No raw status, account data or network probes.
use easy_tailscale_core::{Availability, BackendState, Capability, Health, Snapshot};

/// Deliberately excludes profile IDs, addresses, names, peer counts and
/// upstream errors. Not a network reachability or policy assessment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Summary {
    pub availability: Availability,
    pub state: BackendState,
    pub health: Health,
    pub connection_control: Capability,
}

impl Summary {
    pub fn from_snapshot(snapshot: &Snapshot) -> Self {
        Self::from_observation(
            snapshot.availability,
            snapshot.state,
            snapshot.health,
            snapshot.connection_control,
        )
    }

    pub fn from_observation(
        availability: Availability,
        state: BackendState,
        health: Health,
        connection_control: Capability,
    ) -> Self {
        let ready = availability == Availability::Ready;
        Self {
            availability,
            state: if ready { state } else { BackendState::Unknown },
            health: if ready { health } else { Health::Unknown },
            connection_control: if ready {
                connection_control
            } else {
                Capability::Unknown
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use easy_tailscale_core::Profile;

    #[test]
    fn excludes_sensitive_profile_and_invalidates_unavailable_state() {
        let mut snapshot = Snapshot {
            availability: Availability::Ready,
            state: BackendState::Running,
            health: Health::Degraded,
            profile: Some(Profile {
                control_server: "private-server-marker".into(),
                id: "private-id-marker".into(),
            }),
            connection_control: Capability::Available,
            observed_at: 1,
            peers: Vec::new(),
        };
        let summary = Summary::from_snapshot(&snapshot);
        assert_eq!(summary.state, BackendState::Running);
        assert_eq!(summary.health, Health::Degraded);
        assert!(!format!("{summary:?}").contains("private"));
        snapshot.availability = Availability::Unavailable;
        let summary = Summary::from_snapshot(&snapshot);
        assert_eq!(summary.state, BackendState::Unknown);
        assert_eq!(summary.health, Health::Unknown);
        assert_eq!(summary.connection_control, Capability::Unknown);
    }
}
