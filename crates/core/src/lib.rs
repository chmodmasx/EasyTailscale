//! Toolkit- and platform-independent domain contracts.

mod backend;
mod state;

pub use backend::{BackendError, ConnectionAction, ConnectionControl, StatusSource};
pub use state::{
    Availability, BackendState, Capability, Health, Observation, Peer, PeerPresence,
    Profile, Snapshot,
};
