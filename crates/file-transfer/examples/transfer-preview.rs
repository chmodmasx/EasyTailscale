//! Synthetic UI candidate; never reads files, calls a daemon or sends bytes.
use easy_tailscale_core::{
    Availability, BackendState, Capability, Health, Observation, Peer, PeerPresence, Profile,
    Snapshot,
};
use easy_tailscale_file_transfer::{Collision, ReceiveIntent, SendIntent, Targets};
use iced::widget::{button, column, container, row, text};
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
}

#[derive(Default)]
struct Preview {
    file_selected: bool,
    peer_selected: bool,
    collision: Collision,
    send: Option<SendIntent>,
    receive: Option<ReceiveIntent>,
    status: &'static str,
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

    fn update(&mut self, message: Message) {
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
                    self.status = if intent.confirm(&snapshot, &targets).is_ok() {
                        "Preview send confirmed — no file was sent."
                    } else {
                        "Preview send rejected."
                    };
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
                    self.status = if intent.confirm(&snapshot, Capability::Available).is_ok() {
                        "Preview receive confirmed — no file was received."
                    } else {
                        "Preview receive rejected."
                    };
                }
            }
            Message::Cancel => self.clear_review(),
            Message::ReviewSend => {}
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let send_ready = self.file_selected && self.peer_selected;
        let send = column![
            text("Send a file").size(22),
            button(if self.file_selected {
                "Selected: fixture.txt"
            } else {
                "Select example file"
            })
            .on_press(Message::SelectFile),
            button(if self.peer_selected {
                "Selected: Example laptop"
            } else {
                "Select example recipient"
            })
            .on_press(Message::SelectPeer),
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
                button("Skip").on_press(Message::SetCollision(Collision::Skip)),
                button("Rename").on_press(Message::SetCollision(Collision::Rename)),
            ]
            .spacing(8),
            button("Review receive").on_press(Message::ReviewReceive),
        ]
        .spacing(12);
        let review = if self.send.is_some() {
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
        assert!(preview.status.contains("no file was sent"));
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
