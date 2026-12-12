//! Single-operation lifecycle; no network, filesystem, implicit retries or
//! claim that cancelling a dispatched request stops a remote side effect.
use crate::{ConfirmedReceive, ConfirmedSend, SendProgressBinding};

pub enum Operation {
    Send(ConfirmedSend),
    Receive(ConfirmedReceive),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JobId(u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Completion {
    /// Authoritative transport acknowledgement, not proof a user opened a file.
    Accepted,
    /// Independently established that no operation was dispatched.
    NotDispatched,
    /// Some files may have been moved; do not automatically retry a batch.
    Partial,
    /// Failure, timeout or cancellation after a possible side effect.
    Unconfirmed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Running(JobId),
    CancelRequested(JobId),
    Finished(JobId, Completion),
}

/// Cumulative worker-reported bytes for the current operation.
/// An unknown total stays indeterminate; no estimated percentage is fabricated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub bytes: u64,
    pub total: Option<u64>,
}

pub struct Work {
    id: JobId,
    operation: Operation,
}

impl Work {
    /// Bind an operation ID chosen before dispatch to the confirmed send's
    /// recipient and local job. A binding grants no daemon authority.
    pub fn bind_send_progress(
        self,
        operation_id: String,
    ) -> Result<(ConfirmedSend, SendProgressBinding), Self> {
        match self.operation {
            Operation::Send(send) if !operation_id.trim().is_empty() => {
                let binding =
                    SendProgressBinding::new(self.id, operation_id, send.target().to_owned());
                Ok((send, binding))
            }
            operation => Err(Self {
                id: self.id,
                operation,
            }),
        }
    }

    pub fn into_parts(self) -> (JobId, Operation) {
        (self.id, self.operation)
    }
}

/// A single serialized slot owned by the application composition layer.
/// A worker must report its actual outcome; cancellation is not an outcome.
#[derive(Default)]
pub struct Slot {
    phase: Phase,
    sequence: u64,
    progress: Progress,
}

impl Slot {
    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn progress(&self) -> Progress {
        self.progress
    }

    /// Accept monotonic counters only from the active worker. Cancellation
    /// may race with real progress, but terminal/stale events cannot update it.
    pub fn report_progress(&mut self, id: JobId, next: Progress) -> bool {
        if !matches!(
            self.phase,
            Phase::Running(active) | Phase::CancelRequested(active) if active == id
        ) || next.bytes < self.progress.bytes
            || next.total.is_some_and(|total| next.bytes > total)
            || self
                .progress
                .total
                .is_some_and(|total| next.total != Some(total))
        {
            return false;
        }
        self.progress = next;
        true
    }

    pub fn begin(&mut self, operation: Operation) -> Option<Work> {
        if matches!(self.phase, Phase::Running(_) | Phase::CancelRequested(_)) {
            return None;
        }
        self.sequence = self.sequence.checked_add(1)?;
        let id = JobId(self.sequence);
        self.phase = Phase::Running(id);
        self.progress = Progress::default();
        Some(Work { id, operation })
    }

    /// Request cooperative cancellation once; do not free the slot until a
    /// matching completion is received. The worker must bound its lifetime.
    pub fn request_cancel(&mut self) -> Option<JobId> {
        let Phase::Running(id) = self.phase else {
            return None;
        };
        self.phase = Phase::CancelRequested(id);
        Some(id)
    }

    pub fn finish(&mut self, id: JobId, completion: Completion) -> bool {
        match self.phase {
            Phase::Running(active) | Phase::CancelRequested(active) if active == id => {
                self.phase = Phase::Finished(id, completion);
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Collision, ReceiveIntent};
    use easy_tailscale_core::{Availability, BackendState, Capability, Health, Profile, Snapshot};
    use std::path::Path;

    fn operation() -> Operation {
        let snapshot = Snapshot {
            availability: Availability::Ready,
            state: BackendState::Running,
            health: Health::Unknown,
            profile: Some(Profile {
                control_server: "fixture".into(),
                id: "fixture-profile".into(),
            }),
            connection_control: Capability::Unknown,
            observed_at: 1,
            peers: Vec::new(),
        };
        Operation::Receive(
            ReceiveIntent::prepare(
                &snapshot,
                Capability::Available,
                Path::new("/synthetic/inbox"),
                Collision::Skip,
            )
            .unwrap()
            .confirm(&snapshot, Capability::Available)
            .unwrap(),
        )
    }

    #[test]
    fn cancellation_does_not_release_slot_or_claim_remote_rollback() {
        let mut slot = Slot::default();
        let (id, _) = slot.begin(operation()).unwrap().into_parts();
        assert!(slot.begin(operation()).is_none());
        assert_eq!(slot.request_cancel(), Some(id));
        assert_eq!(slot.request_cancel(), None);
        assert!(slot.begin(operation()).is_none());
        assert_eq!(slot.phase(), Phase::CancelRequested(id));
        assert!(slot.finish(id, Completion::Unconfirmed));
        assert_eq!(slot.phase(), Phase::Finished(id, Completion::Unconfirmed));
    }

    #[test]
    fn late_completions_cannot_replace_a_new_explicit_operation() {
        let mut slot = Slot::default();
        let (first, _) = slot.begin(operation()).unwrap().into_parts();
        assert!(slot.finish(first, Completion::NotDispatched));
        assert!(!slot.finish(first, Completion::Accepted));
        let (second, _) = slot.begin(operation()).unwrap().into_parts();
        assert_ne!(first, second);
        assert!(!slot.finish(first, Completion::Accepted));
        assert_eq!(slot.phase(), Phase::Running(second));
        assert!(slot.finish(second, Completion::Partial));
    }

    #[test]
    fn progress_is_monotonic_and_bound_to_active_job() {
        let mut slot = Slot::default();
        let (first, _) = slot.begin(operation()).unwrap().into_parts();
        assert!(slot.report_progress(
            first,
            Progress {
                bytes: 10,
                total: None,
            },
        ));
        let measured = Progress {
            bytes: 20,
            total: Some(40),
        };
        assert!(slot.report_progress(first, measured));
        for invalid in [
            Progress {
                bytes: 19,
                total: Some(40),
            },
            Progress {
                bytes: 41,
                total: Some(40),
            },
            Progress {
                bytes: 20,
                total: Some(50),
            },
            Progress {
                bytes: 20,
                total: None,
            },
        ] {
            assert!(!slot.report_progress(first, invalid));
        }
        assert_eq!(slot.progress(), measured);
        assert!(slot.finish(first, Completion::Unconfirmed));
        assert!(!slot.report_progress(first, measured));
        let (second, _) = slot.begin(operation()).unwrap().into_parts();
        assert_eq!(slot.progress(), Progress::default());
        assert!(!slot.report_progress(first, measured));
        assert!(slot.report_progress(second, measured));
    }

    #[test]
    fn full_byte_count_is_not_transport_acknowledgement() {
        let mut slot = Slot::default();
        let (id, _) = slot.begin(operation()).unwrap().into_parts();
        assert_eq!(slot.request_cancel(), Some(id));
        assert!(slot.report_progress(
            id,
            Progress {
                bytes: 40,
                total: Some(40),
            },
        ));
        assert_eq!(slot.phase(), Phase::CancelRequested(id));
        assert!(slot.finish(id, Completion::Unconfirmed));
    }

    #[test]
    fn acknowledged_completion_can_arrive_after_cancel_request() {
        let mut slot = Slot::default();
        let (id, _) = slot.begin(operation()).unwrap().into_parts();
        assert_eq!(slot.request_cancel(), Some(id));
        assert!(slot.finish(id, Completion::Accepted));
        assert_eq!(slot.phase(), Phase::Finished(id, Completion::Accepted));
    }
}
