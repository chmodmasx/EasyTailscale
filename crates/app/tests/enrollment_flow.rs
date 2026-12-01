#![cfg(all(feature = "enrollment-events", target_os = "linux"))]

mod support;

use easy_tailscale_app::SessionError;
use easy_tailscale_app::enrollment_flow::{Completion, EnrollmentFlow, Progress, WorkerExit};
use easy_tailscale_authentication::Phase;
use easy_tailscale_core::{BackendError, BackendState, Capability};
use support::{Fake, snapshot};

const FIRST: &[u8] =
    br#"{"AuthURL":"https://login.tailscale.com/a/synthetic-first","BackendState":"NeedsLogin"}"#;
const SECOND: &[u8] =
    br#"{"AuthURL":"https://login.tailscale.com/a/synthetic-second","BackendState":"NeedsLogin"}"#;
const RUNNING: &[u8] = br#"{"BackendState":"Running"}"#;
const APPROVAL: &[u8] = br#"{"BackendState":"NeedsMachineAuth"}"#;

fn flow(final_state: BackendState) -> EnrollmentFlow<Fake> {
    let login = snapshot(BackendState::NeedsLogin);
    let mut flow = EnrollmentFlow::new(Fake::new(vec![
        Ok(login.clone()),
        Ok(login),
        Ok(snapshot(final_state)),
    ]));
    flow.refresh().unwrap();
    flow
}

#[test]
fn replacement_and_approval_clear_challenge() {
    let mut flow = flow(BackendState::NeedsMachineAuth);
    let id = flow.begin(Capability::Available).unwrap();
    assert_eq!(flow.ingest(id, FIRST), Progress::Accepted);
    assert!(flow.challenge().unwrap().url().ends_with("synthetic-first"));
    assert_eq!(flow.ingest(id, SECOND), Progress::Accepted);
    assert!(
        flow.challenge()
            .unwrap()
            .url()
            .ends_with("synthetic-second")
    );
    assert_eq!(flow.ingest(id, APPROVAL), Progress::Accepted);
    assert!(flow.challenge().is_none());
    assert_eq!(flow.session().enrollment_phase(), Phase::AwaitingApproval);
    assert_eq!(
        flow.worker_exited(id, WorkerExit::Reaped(Ok(()))),
        Completion::Reconciled
    );
    assert_eq!(flow.session().enrollment_phase(), Phase::ApprovalPending);
}

#[test]
fn running_event_does_not_release_gate_or_confirm_login() {
    let mut flow = flow(BackendState::NeedsLogin);
    let id = flow.begin(Capability::Available).unwrap();
    assert_eq!(flow.ingest(id, FIRST), Progress::Accepted);
    assert_eq!(flow.ingest(id, RUNNING), Progress::Accepted);
    assert!(flow.challenge().is_none());
    assert_eq!(flow.refresh(), Err(SessionError::EnrollmentActive));
    assert_eq!(
        flow.worker_exited(id, WorkerExit::Reaped(Ok(()))),
        Completion::Reconciled
    );
    assert_eq!(flow.session().enrollment_phase(), Phase::Unconfirmed);
}

#[test]
fn parse_error_hides_challenge_but_preserves_gate() {
    let mut flow = flow(BackendState::NeedsLogin);
    let id = flow.begin(Capability::Available).unwrap();
    assert_eq!(flow.ingest(id, FIRST), Progress::Accepted);
    assert_eq!(flow.ingest(id, b"invalid"), Progress::StopRequired);
    assert!(flow.challenge().is_none());
    assert_eq!(flow.ingest(id, SECOND), Progress::Ignored);
    assert_eq!(flow.refresh(), Err(SessionError::EnrollmentActive));
    assert_eq!(
        flow.worker_exited(id, WorkerExit::Reaped(Ok(()))),
        Completion::Reconciled
    );
    assert_eq!(
        flow.session().enrollment_phase(),
        Phase::Failed(BackendError::MalformedResponse)
    );
}

#[test]
fn cancel_rejects_late_challenges_and_reconciles_actual_state() {
    let mut flow = flow(BackendState::Running);
    let id = flow.begin(Capability::Available).unwrap();
    assert_eq!(flow.ingest(id, FIRST), Progress::Accepted);
    assert!(flow.cancel(id));
    assert!(flow.challenge().is_none());
    assert_eq!(flow.ingest(id, SECOND), Progress::Ignored);
    assert_eq!(flow.refresh(), Err(SessionError::EnrollmentActive));
    assert_eq!(
        flow.worker_exited(id, WorkerExit::Reaped(Err(BackendError::Cancelled))),
        Completion::Reconciled
    );
    assert_eq!(
        flow.session().enrollment_phase(),
        Phase::Cancelled {
            observed: BackendState::Running
        }
    );
}

#[test]
fn stale_worker_cannot_clear_next_challenge() {
    let login = snapshot(BackendState::NeedsLogin);
    let mut flow = EnrollmentFlow::new(Fake::new(vec![
        Ok(login.clone()),
        Ok(login.clone()),
        Ok(login.clone()),
        Ok(login),
        Ok(snapshot(BackendState::Running)),
    ]));
    flow.refresh().unwrap();
    let first = flow.begin(Capability::Available).unwrap();
    assert_eq!(
        flow.worker_exited(first, WorkerExit::Reaped(Err(BackendError::Timeout))),
        Completion::Reconciled
    );
    let second = flow.begin(Capability::Available).unwrap();
    assert_eq!(flow.ingest(second, SECOND), Progress::Accepted);
    assert_eq!(flow.ingest(first, FIRST), Progress::Ignored);
    assert_eq!(
        flow.worker_exited(first, WorkerExit::Reaped(Ok(()))),
        Completion::Ignored
    );
    assert!(!flow.cancel(first));
    assert!(
        flow.challenge()
            .unwrap()
            .url()
            .ends_with("synthetic-second")
    );
    assert_eq!(
        flow.worker_exited(second, WorkerExit::Reaped(Ok(()))),
        Completion::Reconciled
    );
    assert_eq!(flow.session().enrollment_phase(), Phase::Connected);
}

#[test]
fn truncated_eof_is_not_success() {
    let mut flow = flow(BackendState::NeedsLogin);
    let id = flow.begin(Capability::Available).unwrap();
    assert_eq!(flow.ingest(id, b"{\"BackendState\":"), Progress::Accepted);
    assert_eq!(
        flow.worker_exited(id, WorkerExit::Reaped(Ok(()))),
        Completion::Reconciled
    );
    assert_eq!(
        flow.session().enrollment_phase(),
        Phase::Failed(BackendError::MalformedResponse)
    );
}

#[test]
fn challenge_after_approval_is_rejected() {
    let mut flow = flow(BackendState::NeedsMachineAuth);
    let id = flow.begin(Capability::Available).unwrap();
    assert_eq!(flow.ingest(id, APPROVAL), Progress::Accepted);
    assert_eq!(flow.ingest(id, FIRST), Progress::StopRequired);
    assert!(flow.challenge().is_none());
    assert_eq!(
        flow.worker_exited(id, WorkerExit::Reaped(Err(BackendError::Unknown))),
        Completion::Reconciled
    );
    assert_eq!(flow.session().enrollment_phase(), Phase::ApprovalPending);
}

#[test]
fn unconfirmed_exit_hides_challenge_and_blocks_new_operation() {
    let mut flow = flow(BackendState::NeedsLogin);
    let id = flow.begin(Capability::Available).unwrap();
    assert_eq!(flow.ingest(id, FIRST), Progress::Accepted);
    assert_eq!(
        flow.worker_exited(id, WorkerExit::Unconfirmed),
        Completion::WaitingForExit
    );
    assert!(flow.challenge().is_none());
    assert_eq!(flow.ingest(id, SECOND), Progress::Ignored);
    assert_eq!(flow.refresh(), Err(SessionError::EnrollmentActive));
    assert_eq!(
        flow.begin(Capability::Available),
        Err(SessionError::EnrollmentActive)
    );
    assert_eq!(
        flow.worker_exited(id, WorkerExit::NotStarted(BackendError::Cancelled)),
        Completion::WaitingForExit
    );
    assert_eq!(
        flow.worker_exited(id, WorkerExit::Reaped(Err(BackendError::Unknown))),
        Completion::Reconciled
    );
    assert_eq!(
        flow.session().enrollment_phase(),
        Phase::Failed(BackendError::Unknown)
    );
}

#[test]
fn never_started_worker_reconciles_without_claiming_success() {
    let mut flow = flow(BackendState::NeedsLogin);
    let id = flow.begin(Capability::Available).unwrap();
    assert_eq!(
        flow.worker_exited(id, WorkerExit::NotStarted(BackendError::PermissionDenied)),
        Completion::Reconciled
    );
    assert_eq!(
        flow.session().enrollment_phase(),
        Phase::Failed(BackendError::PermissionDenied)
    );
    assert!(flow.challenge().is_none());
}
