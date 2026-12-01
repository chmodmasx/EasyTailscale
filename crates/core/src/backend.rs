//! Narrow ports implemented by adapters, not by the GUI.

use crate::{Profile, Snapshot};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendError {
    Missing,
    PermissionDenied,
    Unavailable,
    Unsupported,
    Timeout,
    Cancelled,
    MalformedResponse,
    ProfileChanged,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionAction {
    Connect,
    Disconnect,
}

/// Implementations can block; call from a worker, never the GUI event loop.
pub trait StatusSource {
    fn status(&mut self) -> Result<Snapshot, BackendError>;
}

/// Change only connection intent, never login, routes or other preferences.
/// The expected profile must still be active. Adapters unable to establish
/// this safely must reject the operation. A success requires reconciliation.
pub trait ConnectionControl {
    fn change_connection(
        &mut self,
        expected: &Profile,
        action: ConnectionAction,
    ) -> Result<(), BackendError>;
}
