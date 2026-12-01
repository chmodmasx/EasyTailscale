//! Daemon observations, not inferred connectivity guarantees.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
    Missing,
    PermissionDenied,
    Unavailable,
    Ready,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendState {
    NoState,
    NeedsLogin,
    NeedsMachineAuth,
    Stopped,
    Starting,
    Running,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Health {
    Healthy,
    Degraded,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capability {
    Available,
    Unsupported,
    PermissionDenied,
    Unknown,
}

/// Opaque provider and profile identifiers, not display names or IPs.
#[derive(Clone, PartialEq, Eq)]
pub struct Profile {
    pub control_server: String,
    pub id: String,
}

impl Profile {
    pub fn is_identified(&self) -> bool {
        !self.control_server.is_empty() && !self.id.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeerPresence {
    Online,
    Offline,
    Unknown,
}

/// A timestamp supplied by the adapter; never implies current reachability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observation {
    pub unix_seconds: u64,
    pub presence: PeerPresence,
}

/// IDs are scoped to the snapshot's profile. No credentials or login URLs.
#[derive(Clone, PartialEq, Eq)]
pub struct Peer {
    pub id: String,
    pub display_name: String,
    pub observation: Observation,
}

/// A point-in-time local daemon observation, with separate availability,
/// state and health. No raw upstream data or authorization URL.
#[derive(Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub availability: Availability,
    pub state: BackendState,
    pub health: Health,
    pub profile: Option<Profile>,
    pub connection_control: Capability,
    pub observed_at: u64,
    pub peers: Vec<Peer>,
}

impl Snapshot {
    /// Only a positively identified, ready profile can authorize a mutation.
    pub fn identified_profile(&self) -> Option<&Profile> {
        if self.availability != Availability::Ready {
            return None;
        }

        self.profile
            .as_ref()
            .filter(|profile| profile.is_identified())
    }
}
