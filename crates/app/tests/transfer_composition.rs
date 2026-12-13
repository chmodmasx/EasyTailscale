#![cfg(all(target_os = "linux", feature = "transfer-composition"))]

//! Composition oracle: explicit confirmation, single slot, safe local I/O,
//! correlated progress and cancellation. No socket, account or daemon access.
use easy_tailscale_core::{
    Availability, BackendState, Capability, Health, Observation, Peer, PeerPresence, Profile,
    Snapshot,
};
use easy_tailscale_file_transfer::{
    Collision, Completion, Operation, OutgoingProgress, Phase, Progress, ReceiveIntent, Rejection,
    SendIntent, Slot, Targets, receive_fs::LocalCommit, receive_fs::ReceiveDirectory,
    receive_fs::ReceiveFsError, send_fs::SendSource,
};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

struct FixtureDir(PathBuf);

impl FixtureDir {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "easy-composition-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for FixtureDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn fixture() -> (Snapshot, Targets) {
    let profile = Profile {
        control_server: "fixture".into(),
        id: "profile-a".into(),
    };
    let snapshot = Snapshot {
        availability: Availability::Ready,
        state: BackendState::Running,
        health: Health::Healthy,
        profile: Some(profile.clone()),
        connection_control: Capability::Unknown,
        observed_at: 1,
        peers: vec![Peer {
            id: "peer-a".into(),
            display_name: "Fixture".into(),
            observation: Observation {
                unix_seconds: 1,
                presence: PeerPresence::Online,
            },
        }],
    };
    let targets = Targets {
        profile,
        capability: Capability::Available,
        eligible_ids: vec!["peer-a".into()],
    };
    (snapshot, targets)
}

#[test]
fn confirmed_send_then_receive_uses_real_bytes_and_correlated_progress() {
    let dir = FixtureDir::new();
    let path = dir.path().join("source");
    let destination = dir.path().join("received");
    std::fs::create_dir(&destination).unwrap();
    std::fs::write(&path, b"approved bytes").unwrap();
    let (snapshot, targets) = fixture();
    let send = SendIntent::prepare(&snapshot, &targets, "peer-a", &path)
        .unwrap()
        .confirm(&snapshot, &targets)
        .unwrap();
    let mut slot = Slot::default();
    let work = slot.begin(Operation::Send(send)).unwrap();
    let Phase::Running(id) = slot.phase() else {
        panic!("missing running job");
    };
    let (send, binding) = work.bind_send_progress("fixture-job".into()).ok().unwrap();
    let source = SendSource::open(send.file()).unwrap();
    let size = source.size();
    let mut payload = Vec::new();
    source.into_reader().read_to_end(&mut payload).unwrap();
    let progress = Progress {
        bytes: size,
        total: Some(size),
    };
    assert!(!binding.report(
        &mut slot,
        OutgoingProgress {
            operation_id: "stale",
            peer_id: "peer-a",
            progress,
        },
    ));
    assert!(binding.report(
        &mut slot,
        OutgoingProgress {
            operation_id: "fixture-job",
            peer_id: "peer-a",
            progress,
        },
    ));
    assert_eq!(slot.phase(), Phase::Running(id));
    // This is only the local oracle; no transport ACK has been received.
    assert!(slot.finish(id, Completion::NotDispatched));
    let receive = ReceiveIntent::prepare(
        &snapshot,
        Capability::Available,
        &destination,
        Collision::Skip,
    )
    .unwrap()
    .confirm(&snapshot, Capability::Available)
    .unwrap();
    let work = slot.begin(Operation::Receive(receive)).unwrap();
    let (id, operation) = work.into_parts();
    let Operation::Receive(receive) = operation else {
        panic!("expected receive");
    };
    let sink = ReceiveDirectory::open(receive.directory()).unwrap();
    let staged = sink.stage("fixture.bin", size, payload.as_slice()).unwrap();
    assert_eq!(std::fs::read_dir(&destination).unwrap().count(), 0);
    assert!(matches!(
        staged.commit(receive.collision()).unwrap(),
        LocalCommit::Committed(_)
    ));
    assert_eq!(
        std::fs::read(destination.join("fixture.bin")).unwrap(),
        b"approved bytes"
    );
    assert!(slot.report_progress(id, progress));
    assert!(slot.finish(id, Completion::NotDispatched));
    assert_eq!(slot.phase(), Phase::Finished(id, Completion::NotDispatched));
}

#[test]
fn profile_change_rejects_confirmation_before_local_access() {
    let (mut snapshot, mut targets) = fixture();
    let intent = SendIntent::prepare(
        &snapshot,
        &targets,
        "peer-a",
        Path::new("/nonexistent-fixture-file"),
    )
    .unwrap();
    let profile = Profile {
        control_server: "fixture".into(),
        id: "profile-b".into(),
    };
    snapshot.profile = Some(profile.clone());
    targets.profile = profile;
    assert!(matches!(
        intent.confirm(&snapshot, &targets),
        Err(Rejection::ProfileChanged)
    ));
}

#[test]
fn cancelled_local_receive_keeps_slot_until_matching_completion() {
    struct CancelDuringRead<'a>(&'a AtomicBool);
    impl Read for CancelDuringRead<'_> {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            buffer[0] = 1;
            self.0.store(true, Ordering::Release);
            Ok(1)
        }
    }
    let dir = FixtureDir::new();
    let (snapshot, _) = fixture();
    let receive = ReceiveIntent::prepare(
        &snapshot,
        Capability::Available,
        dir.path(),
        Collision::Skip,
    )
    .unwrap()
    .confirm(&snapshot, Capability::Available)
    .unwrap();
    let mut slot = Slot::default();
    let work = slot.begin(Operation::Receive(receive)).unwrap();
    let (id, operation) = work.into_parts();
    let Operation::Receive(receive) = operation else {
        panic!("expected receive");
    };
    let sink = ReceiveDirectory::open(receive.directory()).unwrap();
    let flag = AtomicBool::new(false);
    assert!(matches!(
        sink.stage_cancellable("fixture.bin", 2, CancelDuringRead(&flag), &flag),
        Err(ReceiveFsError::Cancelled)
    ));
    assert_eq!(slot.request_cancel(), Some(id));
    assert_eq!(slot.phase(), Phase::CancelRequested(id));
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    assert!(slot.finish(id, Completion::NotDispatched));
}
