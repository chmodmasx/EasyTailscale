//! Pure correlation of outgoing byte events with one explicitly bound job.
//! No daemon calls, profile authority, acknowledgement or retry policy.
use crate::{JobId, Progress, Slot};

/// Raw byte progress mapped by a future version-specific transport adapter.
/// Identifiers are deliberately not Debug.
pub struct OutgoingProgress<'a> {
    pub operation_id: &'a str,
    pub peer_id: &'a str,
    pub progress: Progress,
}

/// The client must generate a fresh operation ID for each actual multipart
/// request. A matching daemon event is not proof of authorization or success.
pub struct SendProgressBinding {
    job: JobId,
    operation_id: String,
    peer_id: String,
}

impl SendProgressBinding {
    pub(crate) fn new(job: JobId, operation_id: String, peer_id: String) -> Self {
        Self {
            job,
            operation_id,
            peer_id,
        }
    }

    pub fn report(&self, slot: &mut Slot, event: OutgoingProgress<'_>) -> bool {
        if event.operation_id != self.operation_id || event.peer_id != self.peer_id {
            return false;
        }
        slot.report_progress(self.job, event.progress)
    }
}
