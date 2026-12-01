//! Iced application lifecycle.
use crate::{model, views};
use easy_tailscale_design_system as design;

use iced::{Element, Subscription, Task, Theme};
use model::{Demo, Message};

fn boot(preview: bool) -> (Demo, Task<Message>) {
    (
        Demo::new(preview),
        iced::system::theme().map(Message::SystemTheme),
    )
}

fn update(state: &mut Demo, message: Message) {
    state.update(message);
}

fn subscription(_: &Demo) -> Subscription<Message> {
    iced::system::theme_changes().map(Message::SystemTheme)
}

fn view(state: &Demo) -> Element<'_, Message> {
    views::view(state)
}

fn theme(state: &Demo) -> Theme {
    design::Palette::new(state.dark()).theme()
}

pub fn run(preview: bool) -> iced::Result {
    iced::application(move || boot(preview), update, view)
        .title(if preview {
            "EasyTailscale — Preview"
        } else {
            "EasyTailscale"
        })
        .subscription(subscription)
        .theme(theme)
        .window_size((800.0, 560.0))
        .run()
}
