use crate::model::{Demo, Message, Page};
use easy_tailscale_design_system::{self as design, Palette};
use iced::widget::{button, column, container, row, rule, space, text, toggler};
use iced::{Alignment, Element, Fill};

pub fn view(state: &Demo, palette: Palette) -> Element<'_, Message> {
    if !state.preview {
        return column![
            text("My devices").size(28),
            text("Manage your private network")
                .size(14)
                .color(palette.muted),
            container(
                column![
                    text("Backend integration pending").size(20),
                    text("This development build does not read or change Tailscale yet.")
                        .size(14)
                        .color(palette.muted),
                ]
                .spacing(8),
            )
            .padding(20)
            .width(Fill)
            .style(move |_| design::card(palette.card)),
            text("No device observations available")
                .size(15)
                .color(palette.muted),
        ]
        .spacing(16)
        .into();
    }
    let status = if state.connected {
        "Connected"
    } else {
        "Disconnected"
    };
    let color = if state.connected {
        palette.positive
    } else {
        palette.muted
    };
    let connection = container(
        row![
            column![
                text(status).size(21).color(color),
                text("Connection simulation").size(14).color(palette.muted),
            ]
            .spacing(6),
            space::horizontal(),
            toggler(state.connected).on_toggle(Message::Connected),
        ]
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .padding(20)
    .style(move |_| design::card(palette.card));

    let list = if state.connected {
        column![
            device("PC", "Desktop PC", "This device", palette, true),
            rule::horizontal(1),
            device("LT", "Laptop", "Online", palette, true),
            rule::horizontal(1),
            device("NAS", "NAS", "Online", palette, true),
            rule::horizontal(1),
            device("PH", "Phone", "Offline", palette, false),
        ]
        .spacing(9)
    } else {
        column![
            text("No current peer observations")
                .size(15)
                .color(palette.muted)
        ]
    };

    column![
        text("My devices").size(28),
        text("Manage your private network")
            .size(14)
            .color(palette.muted),
        connection,
        row![
            text("Linked devices").size(17),
            space::horizontal(),
            button(text("+ Link a device").size(14))
                .padding([8, 14])
                .on_press(Message::Navigate(Page::Enrollment)),
        ]
        .align_y(Alignment::Center),
        container(list)
            .width(Fill)
            .padding(16)
            .style(move |_| design::card(palette.card)),
    ]
    .spacing(14)
    .into()
}

fn device<'a>(
    initials: &'a str,
    name: &'a str,
    status: &'a str,
    palette: Palette,
    positive: bool,
) -> Element<'a, Message> {
    let color = if positive {
        palette.positive
    } else {
        palette.muted
    };
    row![
        container(text(initials).size(12).color(palette.text))
            .width(42)
            .height(34)
            .center_x(42)
            .center_y(34)
            .style(move |_| design::card(palette.sidebar)),
        text(name).size(16),
        space::horizontal(),
        text(status).size(13).color(color),
    ]
    .spacing(12)
    .align_y(Alignment::Center)
    .into()
}
