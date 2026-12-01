//! Operation-scoped event handling. No process launch, GUI or permissions.

use easy_tailscale_authentication::{OperationId, Phase};
use easy_tailscale_core::{BackendError, Capability, StatusSource};
use easy_tailscale_tailscale_client::{AuthChallenge, EnrollmentEvent, EnrollmentStream};

use crate::{Session, SessionError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    Accepted,
    Ignored,
    StopRequired,
}

/// Lifecycle report supplied by the worker owner, not by CLI stdout.
/// The producer must establish these facts from the actual process handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkerExit {
    NotStarted(BackendError),
    Reaped(Result<(), BackendError>),
    Unconfirmed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Completion {
    Reconciled,
    WaitingForExit,
    Ignored,
}

struct Active {
    id: OperationId,
    stream: EnrollmentStream,
    challenge: Option<AuthChallenge>,
    fault: Option<BackendError>,
    cancelling: bool,
    exit_uncertain: bool,
}

/// One owner for the session and the memory-only challenge. A transport
/// must establish capability independently and must acknowledge actual
/// worker exit before finish. This module never starts a worker.
pub struct EnrollmentFlow<B> {
    session: Session<B>,
    active: Option<Active>,
}

impl<B: StatusSource> EnrollmentFlow<B> {
    pub fn new(backend: B) -> Self {
        Self {
            session: Session::new(backend),
            active: None,
        }
    }

    pub fn session(&self) -> &Session<B> {
        &self.session
    }

    pub fn refresh(&mut self) -> Result<(), SessionError> {
        self.session.refresh()
    }

    pub fn begin(&mut self, capability: Capability) -> Result<OperationId, SessionError> {
        let id = self.session.begin_enrollment(capability)?;
        self.active = Some(Active {
            id,
            stream: EnrollmentStream::default(),
            challenge: None,
            fault: None,
            cancelling: false,
            exit_uncertain: false,
        });
        Ok(id)
    }

    pub fn challenge(&self) -> Option<&AuthChallenge> {
        if self.session.enrollment_phase() != Phase::AwaitingAuthorization {
            return None;
        }
        self.active.as_ref()?.challenge.as_ref()
    }

    pub fn ingest(&mut self, id: OperationId, bytes: &[u8]) -> Progress {
        let Some(active) = self.active.as_mut().filter(|active| active.id == id) else {
            return Progress::Ignored;
        };
        if active.cancelling || active.fault.is_some() || active.exit_uncertain {
            return Progress::Ignored;
        }
        let events = match active.stream.push(bytes) {
            Ok(events) => events,
            Err(_) => {
                active.challenge = None;
                active.fault = Some(BackendError::MalformedResponse);
                return Progress::StopRequired;
            }
        };
        for event in events {
            match event {
                EnrollmentEvent::Challenge(challenge) if self.session.challenge_ready(id) => {
                    active.challenge = Some(challenge);
                }
                EnrollmentEvent::ApprovalPending if self.session.approval_pending(id) => {
                    active.challenge = None;
                }
                EnrollmentEvent::RunningReported => {
                    active.challenge = None;
                }
                EnrollmentEvent::CommandError => {
                    active.challenge = None;
                    active.fault = Some(BackendError::Unknown);
                    return Progress::StopRequired;
                }
                _ => {
                    active.challenge = None;
                    active.fault = Some(BackendError::MalformedResponse);
                    return Progress::StopRequired;
                }
            }
        }
        Progress::Accepted
    }

    pub fn cancel(&mut self, id: OperationId) -> bool {
        let Some(active) = self.active.as_mut().filter(|active| active.id == id) else {
            return false;
        };
        if !self.session.cancel_enrollment(id) {
            return false;
        }
        active.cancelling = true;
        active.challenge = None;
        true
    }

    /// Unconfirmed cleanup never releases the gate. Only the matching
    /// worker owner may later report a confirmed end. A typed report is
    /// not proof by itself; the production worker must enforce its contract.
    pub fn worker_exited(&mut self, id: OperationId, exit: WorkerExit) -> Completion {
        let Some(active) = self.active.as_mut().filter(|active| active.id == id) else {
            return Completion::Ignored;
        };
        if exit == WorkerExit::Unconfirmed {
            active.challenge = None;
            active.exit_uncertain = true;
            active.fault = Some(BackendError::Unknown);
            return Completion::WaitingForExit;
        }
        let command = match exit {
            WorkerExit::NotStarted(error) if !active.exit_uncertain => Err(error),
            WorkerExit::NotStarted(_) => return Completion::WaitingForExit,
            WorkerExit::Reaped(result) => result,
            WorkerExit::Unconfirmed => return Completion::WaitingForExit,
        };
        let Some(mut active) = self.active.take() else {
            return Completion::Ignored;
        };
        active.challenge = None;
        let command = if active.cancelling {
            command
        } else if let Some(error) = active.fault {
            Err(error)
        } else if active.stream.finish().is_err() {
            Err(BackendError::MalformedResponse)
        } else {
            command
        };
        if self.session.finish_enrollment(id, command) {
            Completion::Reconciled
        } else {
            Completion::Ignored
        }
    }
}
