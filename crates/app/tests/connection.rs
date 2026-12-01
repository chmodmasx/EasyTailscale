mod support;

use easy_tailscale_core::{BackendError, BackendState, Capability, ConnectionAction};
use easy_tailscale_network::{Controller, Rejection};
use support::{Fake, snapshot};

#[test]
fn connect_reconciles_authoritative_state() {
    let mut controller = Controller::new(Fake::new(vec![
        Ok(snapshot(BackendState::Stopped)),
        Ok(snapshot(BackendState::Stopped)),
        Ok(snapshot(BackendState::Running)),
    ]));
    controller.refresh().unwrap();
    let outcome = controller.change(ConnectionAction::Connect).unwrap();
    assert_eq!(outcome.command, Ok(()));
    assert_eq!(outcome.reconciliation, Ok(()));
    assert_eq!(controller.current().unwrap().state, BackendState::Running);
}

#[test]
fn disconnect_does_not_remove_enrollment() {
    let mut controller = Controller::new(Fake::new(vec![
        Ok(snapshot(BackendState::Running)),
        Ok(snapshot(BackendState::Running)),
        Ok(snapshot(BackendState::Stopped)),
    ]));
    controller.refresh().unwrap();
    controller.change(ConnectionAction::Disconnect).unwrap();
    let current = controller.current().unwrap();
    assert_eq!(current.state, BackendState::Stopped);
    assert!(current.profile.is_some());
}

#[test]
fn success_does_not_invent_running_state() {
    let mut controller = Controller::new(Fake::new(vec![
        Ok(snapshot(BackendState::Stopped)),
        Ok(snapshot(BackendState::Stopped)),
        Ok(snapshot(BackendState::Starting)),
    ]));
    controller.refresh().unwrap();
    assert_eq!(
        controller
            .change(ConnectionAction::Connect)
            .unwrap()
            .command,
        Ok(())
    );
    assert_eq!(controller.current().unwrap().state, BackendState::Starting);
}

#[test]
fn absent_status_rejects_mutation() {
    let mut controller = Controller::new(Fake::new(vec![]));
    assert_eq!(
        controller.change(ConnectionAction::Connect),
        Err(Rejection::NoFreshStatus)
    );
}

#[test]
fn login_and_approval_never_trigger_reconnect() {
    for state in [
        BackendState::NeedsLogin,
        BackendState::NeedsMachineAuth,
        BackendState::Unknown,
    ] {
        let mut controller = Controller::new(Fake::new(vec![Ok(snapshot(state))]));
        controller.refresh().unwrap();
        assert_eq!(
            controller.change(ConnectionAction::Connect),
            Err(Rejection::InvalidState(state))
        );
    }
}

#[test]
fn denied_capability_rejects_mutation() {
    let mut status = snapshot(BackendState::Stopped);
    status.connection_control = Capability::PermissionDenied;
    let mut controller = Controller::new(Fake::new(vec![Ok(status)]));
    controller.refresh().unwrap();
    assert_eq!(
        controller.change(ConnectionAction::Connect),
        Err(Rejection::CapabilityUnavailable(
            Capability::PermissionDenied
        ))
    );
}

#[test]
fn changed_profile_rejects_mutation() {
    let mut changed = snapshot(BackendState::Stopped);
    changed.profile.as_mut().unwrap().id = "profile-b".into();
    let mut controller = Controller::new(Fake::new(vec![
        Ok(snapshot(BackendState::Stopped)),
        Ok(changed),
    ]));
    controller.refresh().unwrap();
    assert_eq!(
        controller.change(ConnectionAction::Connect),
        Err(Rejection::ProfileChanged)
    );
}

#[test]
fn failure_before_mutation_invalidates_status() {
    let mut controller = Controller::new(Fake::new(vec![
        Ok(snapshot(BackendState::Stopped)),
        Err(BackendError::Timeout),
    ]));
    controller.refresh().unwrap();
    assert_eq!(
        controller.change(ConnectionAction::Connect),
        Err(Rejection::RefreshFailed(BackendError::Timeout))
    );
    assert!(controller.current().is_none());
}

#[test]
fn timeout_still_reconciles_actual_state() {
    let mut fake = Fake::new(vec![
        Ok(snapshot(BackendState::Stopped)),
        Ok(snapshot(BackendState::Stopped)),
        Ok(snapshot(BackendState::Running)),
    ]);
    fake.command = Err(BackendError::Timeout);
    let mut controller = Controller::new(fake);
    controller.refresh().unwrap();
    let outcome = controller.change(ConnectionAction::Connect).unwrap();
    assert_eq!(outcome.command, Err(BackendError::Timeout));
    assert_eq!(outcome.reconciliation, Ok(()));
    assert_eq!(controller.current().unwrap().state, BackendState::Running);
}

#[test]
fn failed_reconciliation_never_leaves_a_fresh_snapshot() {
    let mut controller = Controller::new(Fake::new(vec![
        Ok(snapshot(BackendState::Running)),
        Ok(snapshot(BackendState::Running)),
        Err(BackendError::Unavailable),
    ]));
    controller.refresh().unwrap();
    let outcome = controller.change(ConnectionAction::Disconnect).unwrap();
    assert_eq!(outcome.command, Ok(()));
    assert_eq!(outcome.reconciliation, Err(BackendError::Unavailable));
    assert!(controller.current().is_none());
}

#[test]
fn second_read_rechecks_state() {
    let mut controller = Controller::new(Fake::new(vec![
        Ok(snapshot(BackendState::Stopped)),
        Ok(snapshot(BackendState::Running)),
    ]));
    controller.refresh().unwrap();
    assert_eq!(
        controller.change(ConnectionAction::Connect),
        Err(Rejection::InvalidState(BackendState::Running))
    );
}
