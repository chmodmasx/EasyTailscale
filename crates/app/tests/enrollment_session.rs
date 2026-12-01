mod support;

use easy_tailscale_app::{Session, SessionError};
use easy_tailscale_authentication::Phase;
use easy_tailscale_core::{BackendError, BackendState, Capability, ConnectionAction};
use support::{Fake, snapshot};

#[test]
fn enrollment_excludes_connection_and_refresh_until_worker_exit() {
    let login = snapshot(BackendState::NeedsLogin);
    let mut session = Session::new(Fake::new(vec![
        Ok(login.clone()),
        Ok(login),
        Ok(snapshot(BackendState::Running)),
        Ok(snapshot(BackendState::Running)),
        Ok(snapshot(BackendState::Stopped)),
    ]));
    session.refresh().unwrap();
    let id = session.begin_enrollment(Capability::Available).unwrap();
    assert!(session.current().is_none());
    assert_eq!(session.refresh(), Err(SessionError::EnrollmentActive));
    assert_eq!(
        session.change(ConnectionAction::Disconnect),
        Err(SessionError::EnrollmentActive)
    );
    assert!(session.challenge_ready(id));
    assert!(session.cancel_enrollment(id));
    assert!(!session.challenge_ready(id));
    assert_eq!(session.refresh(), Err(SessionError::EnrollmentActive));
    assert!(session.finish_enrollment(id, Err(BackendError::Cancelled)));
    assert_eq!(
        session.enrollment_phase(),
        Phase::Cancelled {
            observed: BackendState::Running
        }
    );
    assert_eq!(session.current().unwrap().state, BackendState::Running);
    assert!(session.change(ConnectionAction::Disconnect).is_ok());
}

#[test]
fn enrollment_requires_current_snapshot_and_rechecks_state() {
    let mut session = Session::new(Fake::new(vec![
        Ok(snapshot(BackendState::NeedsLogin)),
        Ok(snapshot(BackendState::Running)),
    ]));
    assert_eq!(
        session.begin_enrollment(Capability::Available),
        Err(SessionError::NoFreshStatus)
    );
    session.refresh().unwrap();
    assert_eq!(
        session.begin_enrollment(Capability::Available),
        Err(SessionError::SnapshotChanged)
    );
    assert_eq!(session.current().unwrap().state, BackendState::Running);
}

#[test]
fn stale_completion_does_not_consume_new_observation() {
    let login = snapshot(BackendState::NeedsLogin);
    let mut session = Session::new(Fake::new(vec![
        Ok(login.clone()),
        Ok(login.clone()),
        Ok(login.clone()),
        Ok(login),
        Ok(snapshot(BackendState::Running)),
    ]));
    session.refresh().unwrap();
    let first = session.begin_enrollment(Capability::Available).unwrap();
    assert!(session.finish_enrollment(first, Err(BackendError::Timeout)));
    let second = session.begin_enrollment(Capability::Available).unwrap();
    assert!(!session.finish_enrollment(first, Ok(())));
    assert!(!session.challenge_ready(first));
    assert!(session.finish_enrollment(second, Ok(())));
    assert_eq!(session.enrollment_phase(), Phase::Connected);
}

#[test]
fn changed_profile_requires_explicit_acknowledgement() {
    let login = snapshot(BackendState::NeedsLogin);
    let mut running = snapshot(BackendState::Running);
    running.profile.as_mut().unwrap().id = "profile-b".into();
    let expected = running.profile.clone().unwrap();
    let mut session = Session::new(Fake::new(vec![
        Ok(login.clone()),
        Ok(login),
        Ok(running.clone()),
        Ok(running),
    ]));
    session.refresh().unwrap();
    let id = session.begin_enrollment(Capability::Available).unwrap();
    assert!(session.finish_enrollment(id, Ok(())));
    assert!(session.review_required());
    assert!(session.inventory().is_empty());
    assert_eq!(
        session.change(ConnectionAction::Disconnect),
        Err(SessionError::ProfileReviewRequired)
    );
    session.acknowledge_profile(&expected).unwrap();
    assert!(!session.review_required());
}

#[test]
fn failed_final_observation_clears_current_status() {
    let login = snapshot(BackendState::NeedsLogin);
    let mut session = Session::new(Fake::new(vec![
        Ok(login.clone()),
        Ok(login),
        Err(BackendError::Timeout),
    ]));
    session.refresh().unwrap();
    let id = session.begin_enrollment(Capability::Available).unwrap();
    assert!(session.finish_enrollment(id, Ok(())));
    assert_eq!(session.enrollment_phase(), Phase::Unconfirmed);
    assert!(session.current().is_none());
    assert!(session.inventory().is_empty());
}
