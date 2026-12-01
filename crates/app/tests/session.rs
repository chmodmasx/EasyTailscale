mod support;

use easy_tailscale_app::{Session, SessionError};
use easy_tailscale_core::{
    BackendError, BackendState, ConnectionAction, Observation, Peer, PeerPresence,
};
use easy_tailscale_devices::InventoryError;
use easy_tailscale_network::Rejection;
use support::{Fake, snapshot};

fn displayed_profile() -> easy_tailscale_core::Profile {
    snapshot(BackendState::Running).profile.unwrap()
}

fn populated(state: BackendState) -> easy_tailscale_core::Snapshot {
    let mut status = snapshot(state);
    status.peers.push(Peer {
        id: "p".into(),
        display_name: "Synthetic device".into(),
        observation: Observation {
            unix_seconds: 1,
            presence: PeerPresence::Online,
        },
    });
    status
}

#[test]
fn failed_refresh_clears_inventory() {
    let mut session = Session::new(Fake::new(vec![
        Ok(populated(BackendState::Running)),
        Err(BackendError::Timeout),
    ]));
    session.refresh().unwrap();
    assert_eq!(session.inventory().len(), 1);
    assert_eq!(
        session.refresh(),
        Err(SessionError::Backend(BackendError::Timeout))
    );
    assert!(session.current().is_none());
    assert!(session.inventory().is_empty());
}

#[test]
fn inventory_failure_does_not_break_connection_control() {
    let mut malformed = populated(BackendState::Running);
    malformed.peers.push(malformed.peers[0].clone());
    let mut session = Session::new(Fake::new(vec![
        Ok(malformed.clone()),
        Ok(malformed),
        Ok(snapshot(BackendState::Stopped)),
    ]));
    session.refresh().unwrap();
    assert_eq!(
        session.inventory_error(),
        Some(InventoryError::DuplicatePeerId)
    );
    assert!(session.inventory().is_empty());
    assert_eq!(
        session
            .change(&displayed_profile(), ConnectionAction::Disconnect)
            .unwrap()
            .command,
        Ok(())
    );
    assert_eq!(session.current().unwrap().state, BackendState::Stopped);
    assert!(session.inventory_error().is_none());
}

#[test]
fn rejected_mutation_still_updates_visible_profile() {
    let mut changed = populated(BackendState::Running);
    changed.profile.as_mut().unwrap().id = "profile-b".into();
    let mut session = Session::new(Fake::new(vec![
        Ok(populated(BackendState::Running)),
        Ok(changed),
    ]));
    session.refresh().unwrap();
    assert_eq!(
        session.change(&displayed_profile(), ConnectionAction::Disconnect),
        Err(SessionError::Connection(Rejection::ProfileChanged))
    );
    assert_eq!(session.inventory().profile().unwrap().id, "profile-b");
}

#[test]
fn failed_post_command_reconciliation_clears_inventory() {
    let mut session = Session::new(Fake::new(vec![
        Ok(populated(BackendState::Running)),
        Ok(populated(BackendState::Running)),
        Err(BackendError::Unavailable),
    ]));
    session.refresh().unwrap();
    let outcome = session
        .change(&displayed_profile(), ConnectionAction::Disconnect)
        .unwrap();
    assert_eq!(outcome.reconciliation, Err(BackendError::Unavailable));
    assert!(session.inventory().is_empty());
    assert!(session.current().is_none());
}

#[test]
fn stale_ui_intent_cannot_target_a_different_profile() {
    let mut changed = populated(BackendState::Running);
    changed.profile.as_mut().unwrap().id = "profile-b".into();
    let mut session = Session::new(Fake::new(vec![
        Ok(populated(BackendState::Running)),
        Ok(changed),
    ]));
    session.refresh().unwrap();
    session.refresh().unwrap();
    assert_eq!(
        session.change(&displayed_profile(), ConnectionAction::Disconnect),
        Err(SessionError::SnapshotChanged)
    );
    assert_eq!(
        session.current().unwrap().profile.as_ref().unwrap().id,
        "profile-b"
    );
}
