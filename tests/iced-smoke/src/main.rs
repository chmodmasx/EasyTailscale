//! Isolated Iced feasibility executable; no daemon or real login.
mod design;
mod model;
mod views;

use iced::{Element, Subscription, Task, Theme};
use model::{Demo, Message};

fn boot() -> (Demo, Task<Message>) {
    (Demo::new(), iced::system::theme().map(Message::SystemTheme))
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

fn main() -> iced::Result {
    iced::application(boot, update, view)
        .title("EasyTailscale — Iced smoke")
        .subscription(subscription)
        .theme(theme)
        .window_size((800.0, 560.0))
        .run()
}
