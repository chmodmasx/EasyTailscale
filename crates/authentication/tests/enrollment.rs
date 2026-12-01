use easy_tailscale_authentication::{Enrollment, Phase, StartError};
use easy_tailscale_core::{
    Availability, BackendError, BackendState, Capability, Health, Profile, Snapshot,
};

fn status(state: BackendState) -> Snapshot {
    Snapshot {
        availability: Availability::Ready,
        state,
        health: Health::Unknown,
        profile: None,
        connection_control: Capability::Unknown,
        observed_at: 1,
        peers: Vec::new(),
    }
}

fn profile(id: &str) -> Profile {
    Profile {
        control_server: "synthetic-control".into(),
        id: id.into(),
    }
}

fn running(id: &str) -> Snapshot {
    let mut snapshot = status(BackendState::Running);
    snapshot.profile = Some(profile(id));
    snapshot
}

#[test]
fn explicit_enrollment_requires_login() {
    let mut flow = Enrollment::default();
    for state in [
        BackendState::Running,
        BackendState::Stopped,
        BackendState::NeedsMachineAuth,
        BackendState::Unknown,
    ] {
        assert_eq!(
            flow.begin(&status(state), Capability::Available),
            Err(StartError::InvalidState(state))
        );
    }
    assert_eq!(flow.phase(), Phase::Idle);
}

#[test]
fn unavailable_daemon_or_capability_blocks_start() {
    let mut flow = Enrollment::default();
    let mut snapshot = status(BackendState::NeedsLogin);
    snapshot.availability = Availability::PermissionDenied;
    assert_eq!(
        flow.begin(&snapshot, Capability::Available),
        Err(StartError::NotReady)
    );
    snapshot.availability = Availability::Ready;
    assert_eq!(
        flow.begin(&snapshot, Capability::Unknown),
        Err(StartError::CapabilityUnavailable(Capability::Unknown))
    );
}

#[test]
fn single_operation_and_verified_completion() {
    let mut flow = Enrollment::default();
    let snapshot = status(BackendState::NeedsLogin);
    let id = flow.begin(&snapshot, Capability::Available).unwrap();
    assert_eq!(flow.phase(), Phase::Starting);
    assert_eq!(
        flow.begin(&snapshot, Capability::Available),
        Err(StartError::Busy)
    );
    assert!(flow.challenge_ready(id));
    assert_eq!(flow.phase(), Phase::AwaitingAuthorization);
    assert!(flow.finish(id, Ok(()), Ok(running("a"))));
    assert_eq!(flow.phase(), Phase::Connected);
    assert!(!flow.challenge_ready(id));
}

#[test]
fn command_success_does_not_confirm_login() {
    let mut flow = Enrollment::default();
    let snapshot = status(BackendState::NeedsLogin);
    let id = flow.begin(&snapshot, Capability::Available).unwrap();
    assert!(flow.finish(id, Ok(()), Ok(snapshot)));
    assert_eq!(flow.phase(), Phase::Unconfirmed);
}

#[test]
fn approval_is_distinct_from_connected() {
    let mut flow = Enrollment::default();
    let id = flow
        .begin(&status(BackendState::NeedsLogin), Capability::Available)
        .unwrap();
    assert!(flow.challenge_ready(id));
    assert!(flow.approval_pending(id));
    assert_eq!(flow.phase(), Phase::AwaitingApproval);
    assert!(!flow.challenge_ready(id));
    assert!(flow.finish(id, Ok(()), Ok(status(BackendState::NeedsMachineAuth))));
    assert_eq!(flow.phase(), Phase::ApprovalPending);
}

#[test]
fn cancel_hides_challenge_and_blocks_restart_until_worker_finishes() {
    let mut flow = Enrollment::default();
    let snapshot = status(BackendState::NeedsLogin);
    let id = flow.begin(&snapshot, Capability::Available).unwrap();
    assert!(flow.challenge_ready(id));
    assert!(flow.request_cancel(id));
    assert_eq!(flow.phase(), Phase::Cancelling);
    assert!(!flow.challenge_ready(id));
    assert!(!flow.approval_pending(id));
    assert_eq!(
        flow.begin(&snapshot, Capability::Available),
        Err(StartError::Busy)
    );
    assert!(flow.finish(id, Err(BackendError::Cancelled), Ok(snapshot)));
    assert_eq!(
        flow.phase(),
        Phase::Cancelled {
            observed: BackendState::NeedsLogin
        }
    );
}

#[test]
fn cancellation_can_race_with_successful_external_enrollment() {
    let mut flow = Enrollment::default();
    let id = flow
        .begin(&status(BackendState::NeedsLogin), Capability::Available)
        .unwrap();
    assert!(flow.request_cancel(id));
    assert!(flow.finish(id, Err(BackendError::Cancelled), Ok(running("a"))));
    assert_eq!(
        flow.phase(),
        Phase::Cancelled {
            observed: BackendState::Running
        }
    );
}

#[test]
fn stale_events_cannot_affect_next_operation() {
    let mut flow = Enrollment::default();
    let snapshot = status(BackendState::NeedsLogin);
    let old = flow.begin(&snapshot, Capability::Available).unwrap();
    assert!(flow.finish(old, Err(BackendError::Timeout), Ok(snapshot.clone())));
    let new = flow.begin(&snapshot, Capability::Available).unwrap();
    assert_ne!(old, new);
    assert!(!flow.challenge_ready(old));
    assert!(!flow.request_cancel(old));
    assert!(!flow.finish(old, Ok(()), Ok(running("a"))));
    assert_eq!(flow.phase(), Phase::Starting);
}

#[test]
fn unexpected_profile_requires_review() {
    let mut flow = Enrollment::default();
    let mut snapshot = status(BackendState::NeedsLogin);
    snapshot.profile = Some(profile("a"));
    let id = flow.begin(&snapshot, Capability::Available).unwrap();
    assert!(flow.finish(id, Ok(()), Ok(running("b"))));
    assert_eq!(flow.phase(), Phase::ReviewProfile);
}

#[test]
fn running_without_known_profile_is_unconfirmed() {
    let mut flow = Enrollment::default();
    let id = flow
        .begin(&status(BackendState::NeedsLogin), Capability::Available)
        .unwrap();
    assert!(flow.finish(id, Ok(()), Ok(status(BackendState::Running))));
    assert_eq!(flow.phase(), Phase::Unconfirmed);
}

#[test]
fn failed_reconciliation_is_unconfirmed_even_after_cancel() {
    let mut flow = Enrollment::default();
    let id = flow
        .begin(&status(BackendState::NeedsLogin), Capability::Available)
        .unwrap();
    assert!(flow.request_cancel(id));
    assert!(flow.finish(id, Err(BackendError::Cancelled), Err(BackendError::Timeout)));
    assert_eq!(flow.phase(), Phase::Unconfirmed);
}

#[test]
fn timeout_can_still_reconcile_to_connected() {
    let mut flow = Enrollment::default();
    let id = flow
        .begin(&status(BackendState::NeedsLogin), Capability::Available)
        .unwrap();
    assert!(flow.finish(id, Err(BackendError::Timeout), Ok(running("a"))));
    assert_eq!(flow.phase(), Phase::Connected);
}
