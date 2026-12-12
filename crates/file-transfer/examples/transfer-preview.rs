//! Synthetic UI candidate; never reads files, calls a daemon or sends bytes.
use easy_tailscale_core::{
    Availability, BackendState, Capability, Health, Observation, Peer, PeerPresence, Profile,
    Snapshot,
};
use easy_tailscale_file_transfer::{
    Collision, Completion, JobId, Operation, Phase, Progress, ReceiveIntent, SendIntent, Slot,
    Targets,
};
use iced::widget::{button, column, container, progress_bar, row, text};
use iced::{Element, Fill, Theme};
use std::path::Path;

#[derive(Clone, Debug)]
enum Message {
    SelectFile,
    SelectPeer,
    ReviewSend,
    ConfirmSend,
    Cancel,
    SetCollision(Collision),
    ReviewReceive,
    ConfirmReceive,
    CancelOperation,
    WorkerFinished(JobId, Completion),
    WorkerProgress(JobId, Progress),
}

#[derive(Default)]
struct Preview {
    file_selected: bool,
    peer_selected: bool,
    collision: Collision,
    send: Option<SendIntent>,
    receive: Option<ReceiveIntent>,
    status: &'static str,
    slot: Slot,
}

fn fixture() -> (Snapshot, Targets) {
    let profile = Profile {
        control_server: "synthetic-provider".into(),
        id: "synthetic-profile".into(),
    };
    let snapshot = Snapshot {
        availability: Availability::Ready,
        state: BackendState::Running,
        health: Health::Unknown,
        profile: Some(profile.clone()),
        connection_control: Capability::Unknown,
        observed_at: 1,
        peers: vec![Peer {
            id: "fixture-laptop".into(),
            display_name: "Example laptop".into(),
            observation: Observation {
                unix_seconds: 1,
                presence: PeerPresence::Online,
            },
        }],
    };
    let targets = Targets {
        profile,
        capability: Capability::Available,
        eligible_ids: vec!["fixture-laptop".into()],
    };
    (snapshot, targets)
}

impl Preview {
    fn clear_review(&mut self) {
        self.send = None;
        self.receive = None;
        self.status = "";
    }

    fn busy(&self) -> bool {
        matches!(
            self.slot.phase(),
            Phase::Running(_) | Phase::CancelRequested(_)
        )
    }

    fn start(&mut self, operation: Operation) {
        if let Some(work) = self.slot.begin(operation) {
            let (_id, _operation) = work.into_parts();
            // Fixture only: consume the work, but never dispatch it.
            self.status = "Preview operation running — no I/O.";
        }
    }

    fn update(&mut self, message: Message) {
        if self.busy()
            && !matches!(
                message,
                Message::CancelOperation
                    | Message::WorkerFinished(..)
                    | Message::WorkerProgress(..)
            )
        {
            return;
        }
        let (snapshot, targets) = fixture();
        match message {
            Message::SelectFile => {
                self.clear_review();
                self.file_selected = true;
            }
            Message::SelectPeer => {
                self.clear_review();
                self.peer_selected = true;
            }
            Message::ReviewSend if self.file_selected && self.peer_selected => {
                self.clear_review();
                self.send = SendIntent::prepare(
                    &snapshot,
                    &targets,
                    "fixture-laptop",
                    Path::new("/synthetic/fixture.txt"),
                )
                .ok();
            }
            Message::ConfirmSend => {
                if let Some(intent) = self.send.take() {
                    match intent.confirm(&snapshot, &targets) {
                        Ok(confirmed) => self.start(Operation::Send(confirmed)),
                        Err(_) => self.status = "Preview send rejected.",
                    }
                }
            }
            Message::SetCollision(collision) => {
                self.clear_review();
                self.collision = collision;
            }
            Message::ReviewReceive => {
                self.clear_review();
                self.receive = ReceiveIntent::prepare(
                    &snapshot,
                    Capability::Available,
                    Path::new("/synthetic/inbox"),
                    self.collision,
                )
                .ok();
            }
            Message::ConfirmReceive => {
                if let Some(intent) = self.receive.take() {
                    match intent.confirm(&snapshot, Capability::Available) {
                        Ok(confirmed) => self.start(Operation::Receive(confirmed)),
                        Err(_) => self.status = "Preview receive rejected.",
                    }
                }
            }
            Message::Cancel => self.clear_review(),
            Message::ReviewSend => {}
            Message::CancelOperation => {
                if self.slot.request_cancel().is_some() {
                    self.status = "Preview cancellation requested — awaiting completion.";
                }
            }
            Message::WorkerProgress(id, progress) => {
                self.slot.report_progress(id, progress);
            }
            Message::WorkerFinished(id, result) => {
                if self.slot.finish(id, result) {
                    self.status = match result {
                        Completion::Accepted => {
                            "Preview acknowledged — no file was sent or received."
                        }
                        Completion::NotDispatched => "Preview not dispatched — no I/O.",
                        Completion::Partial => {
                            "Preview partial result — reconcile before retrying."
                        }
                        Completion::Unconfirmed => {
                            "Preview uncertain result — reconcile before retrying."
                        }
                    };
                }
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let idle = !self.busy();
        let send_ready = idle && self.file_selected && self.peer_selected;
        let send = column![
            text("Send a file").size(22),
            button(if self.file_selected {
                "Selected: fixture.txt"
            } else {
                "Select example file"
            })
            .on_press_maybe(idle.then_some(Message::SelectFile)),
            button(if self.peer_selected {
                "Selected: Example laptop"
            } else {
                "Select example recipient"
            })
            .on_press_maybe(idle.then_some(Message::SelectPeer)),
            button("Review send").on_press_maybe(send_ready.then_some(Message::ReviewSend)),
        ]
        .spacing(12);
        let receive = column![
            text("Receive files").size(22),
            text("Example destination: /synthetic/inbox"),
            text(if self.collision == Collision::Skip {
                "Selected: Skip existing (default)"
            } else {
                "Selected: Rename incoming file"
            }),
            row![
                button("Skip")
                    .on_press_maybe(idle.then_some(Message::SetCollision(Collision::Skip))),
                button("Rename")
                    .on_press_maybe(idle.then_some(Message::SetCollision(Collision::Rename))),
            ]
            .spacing(8),
            button("Review receive").on_press_maybe(idle.then_some(Message::ReviewReceive)),
        ]
        .spacing(12);
        let review = if let Phase::Running(id) | Phase::CancelRequested(id) = self.slot.phase() {
            let measured = self.slot.progress();
            let progress: Element<'_, Message> = match measured.total {
                Some(total) if total > 0 => {
                    let fraction = (measured.bytes as f64 / total as f64) as f32;
                    column![
                        text(format!("Fixture bytes: {} / {}", measured.bytes, total)),
                        progress_bar(0.0..=1.0, fraction),
                    ]
                    .into()
                }
                _ => text(format!("Fixture bytes: {} (total unknown)", measured.bytes)).into(),
            };
            column![
                text(self.status),
                progress,
                button("Simulate progress").on_press_maybe((measured.bytes < 100).then_some(
                    Message::WorkerProgress(
                        id,
                        Progress {
                            bytes: (measured.bytes + 25).min(100),
                            total: Some(100),
                        },
                    )
                )),
                button("Request preview cancellation").on_press_maybe(
                    matches!(self.slot.phase(), Phase::Running(_))
                        .then_some(Message::CancelOperation)
                ),
                row![
                    button("Simulate acknowledgement")
                        .on_press(Message::WorkerFinished(id, Completion::Accepted)),
                    button("Simulate uncertain outcome")
                        .on_press(Message::WorkerFinished(id, Completion::Unconfirmed)),
                ]
                .spacing(8),
                row![
                    button("Simulate not dispatched")
                        .on_press(Message::WorkerFinished(id, Completion::NotDispatched)),
                    button("Simulate partial result")
                        .on_press(Message::WorkerFinished(id, Completion::Partial)),
                ]
                .spacing(8),
            ]
        } else if self.send.is_some() {
            column![
                text("Confirm example file and recipient"),
                row![
                    button("Confirm preview send").on_press(Message::ConfirmSend),
                    button("Cancel").on_press(Message::Cancel),
                ]
                .spacing(8),
            ]
        } else if self.receive.is_some() {
            column![
                text("Confirm example destination and collision policy"),
                row![
                    button("Confirm preview receive").on_press(Message::ConfirmReceive),
                    button("Cancel").on_press(Message::Cancel),
                ]
                .spacing(8),
            ]
        } else {
            column![text(self.status)]
        };
        container(
            column![
                text("EasyTailscale · Transfers").size(28),
                text("Synthetic preview — sending and receiving are disabled."),
                row![send.width(Fill), receive.width(Fill)].spacing(28),
                review.spacing(12),
            ]
            .spacing(24),
        )
        .padding(28)
        .width(Fill)
        .height(Fill)
        .into()
    }
}

fn main() -> iced::Result {
    iced::application(Preview::default, Preview::update, Preview::view)
        .title("EasyTailscale — Transfer preview")
        .theme(Theme::Dark)
        .window_size((800.0, 560.0))
        .run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn send_requires_both_selections_and_consumes_review() {
        let mut preview = Preview::default();
        preview.update(Message::ConfirmSend);
        assert_eq!(preview.status, "");
        preview.update(Message::ReviewSend);
        assert!(preview.send.is_none());
        preview.update(Message::SelectFile);
        preview.update(Message::SelectPeer);
        preview.update(Message::ReviewSend);
        assert!(preview.send.is_some());
        preview.update(Message::ConfirmSend);
        assert!(preview.send.is_none());
        let Phase::Running(id) = preview.slot.phase() else {
            panic!("expected running preview");
        };
        preview.update(Message::WorkerFinished(id, Completion::Accepted));
        assert!(preview.status.contains("no file was sent or received"));
    }

    #[test]
    fn cancellation_waits_for_matching_completion_and_blocks_new_review() {
        let mut preview = Preview::default();
        preview.update(Message::ReviewReceive);
        preview.update(Message::ConfirmReceive);
        let Phase::Running(first) = preview.slot.phase() else {
            panic!("expected running preview");
        };
        preview.update(Message::CancelOperation);
        assert_eq!(preview.slot.phase(), Phase::CancelRequested(first));
        preview.update(Message::ReviewReceive);
        assert!(preview.receive.is_none());
        preview.update(Message::WorkerFinished(first, Completion::Unconfirmed));
        assert!(preview.status.contains("uncertain result"));
        preview.update(Message::ReviewReceive);
        preview.update(Message::ConfirmReceive);
        let Phase::Running(second) = preview.slot.phase() else {
            panic!("expected another running preview");
        };
        preview.update(Message::WorkerFinished(first, Completion::Accepted));
        assert_eq!(preview.slot.phase(), Phase::Running(second));
    }

    #[test]
    fn progress_does_not_complete_or_release_the_preview() {
        let mut preview = Preview::default();
        preview.update(Message::ReviewReceive);
        preview.update(Message::ConfirmReceive);
        let Phase::Running(id) = preview.slot.phase() else {
            panic!("expected running preview");
        };
        preview.update(Message::WorkerProgress(
            id,
            Progress {
                bytes: 100,
                total: Some(100),
            },
        ));
        assert!(preview.busy());
        preview.update(Message::CancelOperation);
        assert_eq!(preview.slot.phase(), Phase::CancelRequested(id));
        preview.update(Message::WorkerFinished(id, Completion::Unconfirmed));
        assert!(!preview.busy());
    }

    #[test]
    fn changing_collision_invalidates_review_and_cancel_clears_it() {
        let mut preview = Preview::default();
        assert_eq!(preview.collision, Collision::Skip);
        preview.update(Message::ReviewReceive);
        assert!(preview.receive.is_some());
        preview.update(Message::SetCollision(Collision::Rename));
        assert!(preview.receive.is_none());
        preview.update(Message::ReviewReceive);
        preview.update(Message::Cancel);
        preview.update(Message::ConfirmReceive);
        assert_eq!(preview.status, "");
    }
}
