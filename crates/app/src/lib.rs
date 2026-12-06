//! Composition of independent worker-facing services.

use easy_tailscale_authentication::{Enrollment, OperationId, Phase, StartError};
use easy_tailscale_core::{
    BackendError, Capability, ConnectionAction, ConnectionControl, Profile, Snapshot, StatusSource,
};
use easy_tailscale_devices::{Inventory, InventoryError};
use easy_tailscale_network::{Controller, Outcome, Rejection};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionError {
    EnrollmentActive,
    ProfileReviewRequired,
    NoFreshStatus,
    SnapshotChanged,
    Backend(BackendError),
    Enrollment(StartError),
    Connection(Rejection),
}

/// Single owner for local operations. The future worker must be stopped
/// before reporting enrollment completion. Inventory failures are isolated.
pub struct Session<B> {
    network: Controller<B>,
    inventory: Inventory,
    inventory_error: Option<InventoryError>,
    enrollment: Enrollment,
    active: Option<OperationId>,
    review_required: bool,
}

impl<B: StatusSource> Session<B> {
    pub fn new(backend: B) -> Self {
        Self {
            network: Controller::new(backend),
            inventory: Inventory::default(),
            inventory_error: None,
            enrollment: Enrollment::default(),
            active: None,
            review_required: false,
        }
    }

    pub fn current(&self) -> Option<&Snapshot> {
        if self.active.is_some() {
            return None;
        }
        self.network.current()
    }

    pub fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    pub fn inventory_error(&self) -> Option<InventoryError> {
        self.inventory_error
    }

    pub fn enrollment_phase(&self) -> Phase {
        self.enrollment.phase()
    }

    pub fn review_required(&self) -> bool {
        self.review_required
    }

    pub fn refresh(&mut self) -> Result<(), SessionError> {
        self.ensure_idle()?;
        self.refresh_inner().map_err(SessionError::Backend)
    }

    fn refresh_inner(&mut self) -> Result<(), BackendError> {
        let result = self.network.refresh();
        self.sync_inventory();
        result
    }

    fn ensure_idle(&self) -> Result<(), SessionError> {
        if self.active.is_some() {
            Err(SessionError::EnrollmentActive)
        } else {
            Ok(())
        }
    }

    fn ensure_mutation_allowed(&self) -> Result<(), SessionError> {
        self.ensure_idle()?;
        if self.review_required {
            return Err(SessionError::ProfileReviewRequired);
        }
        Ok(())
    }

    /// Compare the displayed observation with a new daemon read before
    /// allowing the adapter to start. Capability must be verified by the
    /// future adapter; the worker must independently recheck its scope.
    pub fn begin_enrollment(
        &mut self,
        capability: Capability,
    ) -> Result<OperationId, SessionError> {
        self.ensure_mutation_allowed()?;
        let previous = self.network.current().ok_or(SessionError::NoFreshStatus)?;
        let expected_profile = previous.profile.clone();
        let expected_state = previous.state;
        self.refresh_inner().map_err(SessionError::Backend)?;
        let current = self.network.current().ok_or(SessionError::NoFreshStatus)?;
        if current.profile != expected_profile || current.state != expected_state {
            return Err(SessionError::SnapshotChanged);
        }

        let id = self
            .enrollment
            .begin(current, capability)
            .map_err(SessionError::Enrollment)?;
        self.active = Some(id);
        self.inventory.clear();
        self.inventory_error = None;
        Ok(id)
    }

    pub fn challenge_ready(&mut self, id: OperationId) -> bool {
        self.enrollment.challenge_ready(id)
    }

    pub fn approval_pending(&mut self, id: OperationId) -> bool {
        self.enrollment.approval_pending(id)
    }

    /// Requests local cancellation only. Caller still owns worker shutdown.
    pub fn cancel_enrollment(&mut self, id: OperationId) -> bool {
        self.enrollment.request_cancel(id)
    }

    /// Call only after the matching worker has stopped. Re-read the daemon
    /// here, rather than trusting a stale status carried in a callback.
    pub fn finish_enrollment(
        &mut self,
        id: OperationId,
        command: Result<(), BackendError>,
    ) -> bool {
        if self.active != Some(id) {
            return false;
        }
        let previous = self.network.current().and_then(|s| s.profile.clone());
        let reconciled = self
            .network
            .refresh()
            .and_then(|()| self.network.current().cloned().ok_or(BackendError::Unknown));
        let review = previous.as_ref().is_some_and(|expected| {
            reconciled
                .as_ref()
                .ok()
                .and_then(Snapshot::identified_profile)
                != Some(expected)
        });
        if !self.enrollment.finish(id, command, reconciled) {
            return false;
        }
        self.active = None;
        self.review_required = review || self.enrollment.phase() == Phase::ReviewProfile;
        self.sync_inventory();
        true
    }

    /// Acknowledge the currently displayed identity explicitly. A fresh
    /// status must still identify the same profile; otherwise keep the gate.
    pub fn acknowledge_profile(&mut self, expected: &Profile) -> Result<(), SessionError> {
        self.ensure_idle()?;
        self.refresh_inner().map_err(SessionError::Backend)?;
        if self
            .network
            .current()
            .and_then(Snapshot::identified_profile)
            != Some(expected)
        {
            return Err(SessionError::SnapshotChanged);
        }
        self.review_required = false;
        self.sync_inventory();
        Ok(())
    }

    fn sync_inventory(&mut self) {
        self.inventory_error = None;
        if self.review_required || self.active.is_some() {
            self.inventory.clear();
        } else if let Some(snapshot) = self.network.current() {
            self.inventory_error = self.inventory.replace(snapshot).err();
        } else {
            self.inventory.clear();
        }
    }
}

impl<B: StatusSource + ConnectionControl> Session<B> {
    /// Bind a user intent to the profile that was displayed when it was made.
    pub fn change(
        &mut self,
        expected: &Profile,
        action: ConnectionAction,
    ) -> Result<Outcome, SessionError> {
        self.ensure_mutation_allowed()?;
        if self
            .network
            .current()
            .and_then(Snapshot::identified_profile)
            != Some(expected)
        {
            return Err(SessionError::SnapshotChanged);
        }
        let result = self.network.change(action);
        self.sync_inventory();
        result.map_err(SessionError::Connection)
    }
}

#[cfg(feature = "desktop")]
pub mod desktop_read;

#[cfg(all(feature = "enrollment-events", target_os = "linux"))]
pub mod enrollment_flow;

#[cfg(feature = "desktop")]
pub mod desktop_action;

#[cfg(feature = "desktop")]
mod desktop_reconcile;

#[cfg(feature = "desktop")]
pub mod desktop_ipn;
