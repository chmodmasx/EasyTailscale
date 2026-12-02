use crate::local_action::ActionView;
use crate::model::{Demo, Message};
use crate::{ActionError, LocalAction};
use easy_tailscale_design_system::{self as design, Palette};
use iced::widget::{button, column, container, row, space, text};
use iced::{Element, Fill};

pub fn view(state: &Demo, palette: Palette) -> Element<'_, Message> {
    match &state.action {
        ActionView::Confirm(action, _) => {
            let title = match action {
                LocalAction::SignIn => "Start Tailscale sign-in on this computer?",
                LocalAction::Enable => "Enable Tailscale on this computer?",
                LocalAction::Disable => "Disconnect Tailscale on this computer?",
            };
            container(column![
                text(title).size(17),
                text(if *action == LocalAction::SignIn {
                    "This requests sign-in for the local daemon's active profile and displays an official Tailscale QR if available. Do not switch profiles in another app during this operation."
                } else {
                    "This acts on the local daemon's active profile at execution time, not on a named device or account. Do not switch profiles in another app during this operation."
                }).size(14).color(palette.muted),
                row![
                    button("Cancel").on_press(Message::CancelLocalAction),
                    button("Confirm").on_press(Message::ConfirmLocalAction),
                ].spacing(8),
            ].spacing(10))
            .padding(16)
            .width(Fill)
            .style(move |_| design::card(palette.card))
            .into()
        }
        ActionView::Working(_) => {
            text("Applying local connection request and reading daemon status…")
                .size(14)
                .color(palette.muted)
                .into()
        }
        _ => {
            let action = state.local_action_state().and_then(LocalAction::for_state);
            let control: Element<'_, Message> = match action {
                Some(LocalAction::SignIn) => button("Start sign-in")
                    .on_press(Message::ProposeLocalAction)
                    .into(),
                Some(LocalAction::Enable) => button("Enable local Tailscale")
                    .on_press(Message::ProposeLocalAction)
                    .into(),
                Some(LocalAction::Disable) => button("Disconnect local Tailscale")
                    .on_press(Message::ProposeLocalAction)
                    .into(),
                None => space::vertical().height(0).into(),
            };
            if let ActionView::Complete(result) = &state.action {
                let label = match result {
                    Ok(()) => {
                        "Request accepted. The latest daemon observation is shown above. If the transition is still in progress, refresh status."
                    }
                    Err(ActionError::AccessUnverified) => {
                        "Management access could not be verified. An existing Tailscale operator or administrator is required."
                    }
                    Err(ActionError::UnsupportedRelease) => {
                        "This development build supports connection changes only with client and daemon 1.104.7."
                    }
                    Err(ActionError::StateChanged) => {
                        "The local daemon state changed. No request was sent."
                    }
                    Err(ActionError::Query(_)) => {
                        "Unable to verify the daemon. No request was sent."
                    }
                    Err(ActionError::WriteUnconfirmed) => {
                        "The request outcome is unconfirmed. Review the latest daemon status before retrying."
                    }
                };
                column![text(label).size(13).color(palette.muted), control]
                    .spacing(8)
                    .into()
            } else {
                control
            }
        }
    }
}
