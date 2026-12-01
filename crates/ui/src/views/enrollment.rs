use crate::model::{Demo, Message, Page};
use easy_tailscale_design_system::{self as design, Palette};
use iced::widget::{button, column, container, qr_code, text};
use iced::{Color, Element, Fill};

pub fn view(state: &Demo, palette: Palette) -> Element<'_, Message> {
    column![
        text("Link a device").size(28),
        text("QR rendering test — not a real login.")
            .size(14)
            .color(palette.muted),
        container(
            column![
                container(
                    qr_code::QRCode::new(&state.data)
                        .cell_size(5)
                        .style(|_| design::qr_style()),
                )
                .padding(24)
                .style(|_| design::surface(Color::WHITE)),
                text("Scan the synthetic code to test readability.")
                    .size(13)
                    .color(palette.muted),
            ]
            .spacing(12),
        )
        .padding(16)
        .width(Fill)
        .style(move |_| design::card(palette.card)),
        button("Back to devices")
            .padding([8, 14])
            .on_press(Message::Navigate(Page::Devices)),
    ]
    .spacing(16)
    .into()
}
