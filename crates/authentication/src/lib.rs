//! Local enrollment workflow. No credentials, URLs, I/O or GUI dependencies.

use easy_tailscale_core::{
    Availability, BackendError, BackendState, Capability, Profile, Snapshot,
};

/// Correlation ID scoped to one workflow owner. Do not recreate the owner
/// while callbacks from an earlier worker can still arrive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperationId(u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Starting,
    AwaitingAuthorization,
    AwaitingApproval,
    Cancelling,
    Connected,
    ApprovalPending,
    ReviewProfile,
    Cancelled { observed: BackendState },
    Unconfirmed,
    Failed(BackendError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartError {
    Busy,
    NotReady,
    CapabilityUnavailable(Capability),
    InvalidState(BackendState),
    UnidentifiedProfile,
    Exhausted,
}

struct Active {
    id: OperationId,
    expected: Option<Profile>,
}

/// Single owner serializes enrollment. The worker must stop and reconcile
/// authoritative daemon status before calling finish. A local cancel does
/// not revoke the remote login challenge or undo a completed enrollment.
pub struct Enrollment {
    next: u64,
    phase: Phase,
    active: Option<Active>,
}

impl Default for Enrollment {
    fn default() -> Self {
        Self {
            next: 0,
            phase: Phase::Idle,
            active: None,
        }
    }
}

impl Enrollment {
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Only an explicit user intent in NeedsLogin can start this workflow.
    /// Reauthentication of a running machine is deliberately not supported.
    pub fn begin(
        &mut self,
        snapshot: &Snapshot,
        capability: Capability,
    ) -> Result<OperationId, StartError> {
        if self.active.is_some() {
            return Err(StartError::Busy);
        }
        if snapshot.availability != Availability::Ready {
            return Err(StartError::NotReady);
        }
        if capability != Capability::Available {
            return Err(StartError::CapabilityUnavailable(capability));
        }
        if snapshot.state != BackendState::NeedsLogin {
            return Err(StartError::InvalidState(snapshot.state));
        }
        if snapshot
            .profile
            .as_ref()
            .is_some_and(|p| !p.is_identified())
        {
            return Err(StartError::UnidentifiedProfile);
        }

        self.next = self.next.checked_add(1).ok_or(StartError::Exhausted)?;
        let id = OperationId(self.next);
        self.active = Some(Active {
            id,
            expected: snapshot.profile.clone(),
        });
        self.phase = Phase::Starting;
        Ok(id)
    }

    /// The worker signals that a verified challenge is ready for display.
    /// This reducer never accepts or retains the challenge URL itself.
    pub fn challenge_ready(&mut self, id: OperationId) -> bool {
        if !self.matches(id)
            || !matches!(self.phase, Phase::Starting | Phase::AwaitingAuthorization)
        {
            return false;
        }
        self.phase = Phase::AwaitingAuthorization;
        true
    }

    /// An authoritative observation of pending administrator approval.
    pub fn approval_pending(&mut self, id: OperationId) -> bool {
        if !self.matches(id)
            || !matches!(
                self.phase,
                Phase::Starting | Phase::AwaitingAuthorization | Phase::AwaitingApproval
            )
        {
            return false;
        }
        self.phase = Phase::AwaitingApproval;
        true
    }

    /// Immediately hide the challenge; the worker must stop and reconcile.
    /// A second operation is blocked until finish acknowledges worker exit.
    pub fn request_cancel(&mut self, id: OperationId) -> bool {
        if !self.matches(id) || self.phase == Phase::Cancelling {
            return false;
        }
        self.phase = Phase::Cancelling;
        true
    }

    /// Accept only the current worker's final result and fresh observation.
    /// A command's successful exit is not proof of enrollment.
    pub fn finish(
        &mut self,
        id: OperationId,
        command: Result<(), BackendError>,
        reconciled: Result<Snapshot, BackendError>,
    ) -> bool {
        if !self.matches(id) {
            return false;
        }
        let Some(active) = self.active.take() else {
            return false;
        };

        let snapshot = match reconciled {
            Ok(snapshot) if snapshot.availability == Availability::Ready => snapshot,
            _ => {
                self.phase = Phase::Unconfirmed;
                return true;
            }
        };

        if self.phase == Phase::Cancelling {
            self.phase = Phase::Cancelled {
                observed: snapshot.state,
            };
            return true;
        }

        if snapshot.state == BackendState::Running {
            self.phase = match snapshot.identified_profile() {
                Some(profile)
                    if active
                        .expected
                        .as_ref()
                        .is_some_and(|expected| expected != profile) =>
                {
                    Phase::ReviewProfile
                }
                Some(_) => Phase::Connected,
                None => Phase::Unconfirmed,
            };
        } else if snapshot.state == BackendState::NeedsMachineAuth {
            self.phase = Phase::ApprovalPending;
        } else {
            self.phase = match command {
                Ok(()) => Phase::Unconfirmed,
                Err(error) => Phase::Failed(error),
            };
        }
        true
    }

    fn matches(&self, id: OperationId) -> bool {
        self.active.as_ref().is_some_and(|active| active.id == id)
    }
}
