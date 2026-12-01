//! Serialized connect/disconnect and authoritative reconciliation.

use easy_tailscale_core::{
    BackendError, BackendState, Capability, ConnectionAction, ConnectionControl, Snapshot,
    StatusSource,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejection {
    NoFreshStatus,
    NoIdentifiedProfile,
    CapabilityUnavailable(Capability),
    InvalidState(BackendState),
    RefreshFailed(BackendError),
    ProfileChanged,
}

/// Command completion is deliberately distinct from status confirmation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub command: Result<(), BackendError>,
    pub reconciliation: Result<(), BackendError>,
}

pub struct Controller<B> {
    backend: B,
    current: Option<Snapshot>,
}

impl<B: StatusSource> Controller<B> {
    pub fn new(backend: B) -> Self {
        Self {
            backend,
            current: None,
        }
    }

    pub fn current(&self) -> Option<&Snapshot> {
        self.current.as_ref()
    }

    /// A failed refresh invalidates the observation rather than presenting it
    /// as current or permitting mutation from a stale profile.
    pub fn refresh(&mut self) -> Result<(), BackendError> {
        self.current = None;
        self.current = Some(self.backend.status()?);
        Ok(())
    }
}

impl<B: StatusSource + ConnectionControl> Controller<B> {
    pub fn change(&mut self, action: ConnectionAction) -> Result<Outcome, Rejection> {
        let expected = eligible(self.current.as_ref(), action)?.clone();

        // Check again immediately before the adapter call; the adapter must
        // also enforce its expected-profile contract.
        self.refresh().map_err(Rejection::RefreshFailed)?;
        if self.current.as_ref().and_then(Snapshot::identified_profile) != Some(&expected) {
            return Err(Rejection::ProfileChanged);
        }
        eligible(self.current.as_ref(), action)?;

        let command = self.backend.change_connection(&expected, action);
        let reconciliation = self.refresh();
        Ok(Outcome {
            command,
            reconciliation,
        })
    }
}

fn eligible(
    current: Option<&Snapshot>,
    action: ConnectionAction,
) -> Result<&easy_tailscale_core::Profile, Rejection> {
    let current = current.ok_or(Rejection::NoFreshStatus)?;
    let profile = current
        .identified_profile()
        .ok_or(Rejection::NoIdentifiedProfile)?;

    if current.connection_control != Capability::Available {
        return Err(Rejection::CapabilityUnavailable(current.connection_control));
    }

    match (action, current.state) {
        (ConnectionAction::Connect, BackendState::Stopped)
        | (ConnectionAction::Disconnect, BackendState::Running) => Ok(profile),
        _ => Err(Rejection::InvalidState(current.state)),
    }
}
