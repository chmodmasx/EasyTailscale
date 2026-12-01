//! Deterministic test-only backend; never linked into the desktop executable.

use std::collections::VecDeque;

use easy_tailscale_core::{
    Availability, BackendError, BackendState, Capability, ConnectionAction, ConnectionControl,
    Health, Profile, Snapshot, StatusSource,
};

pub fn snapshot(state: BackendState) -> Snapshot {
    Snapshot {
        availability: Availability::Ready,
        state,
        health: Health::Unknown,
        profile: Some(Profile {
            control_server: "synthetic-control".into(),
            id: "profile-a".into(),
        }),
        connection_control: Capability::Available,
        observed_at: 1,
        peers: Vec::new(),
    }
}

pub struct Fake {
    pub reads: VecDeque<Result<Snapshot, BackendError>>,
    pub command: Result<(), BackendError>,
}

impl Fake {
    pub fn new(reads: Vec<Result<Snapshot, BackendError>>) -> Self {
        Self {
            reads: reads.into(),
            command: Ok(()),
        }
    }
}

impl StatusSource for Fake {
    fn status(&mut self) -> Result<Snapshot, BackendError> {
        self.reads.pop_front().unwrap_or(Err(BackendError::Unknown))
    }
}

impl ConnectionControl for Fake {
    fn change_connection(
        &mut self,
        expected: &Profile,
        _action: ConnectionAction,
    ) -> Result<(), BackendError> {
        assert_eq!(expected.id, "profile-a");
        self.command
    }
}
