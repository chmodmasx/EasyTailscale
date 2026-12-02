use crate::model::{Demo, Message, Page};
use crate::pending::Display;
use easy_tailscale_design_system::{self as design, Palette};
use iced::widget::{button, column, container, qr_code, text};
use iced::{Color, Element, Fill};

pub fn view(state: &Demo, palette: Palette) -> Element<'_, Message> {
    if !state.preview {
        let body: Element<'_, Message> = if let Some(data) = state.pending.data() {
            column![
                container(
                    qr_code::QRCode::new(data)
                        .cell_size(5)
                        .style(|_| design::qr_style()),
                )
                .padding(24)
                .style(|_| design::surface(Color::WHITE)),
                text("Scan with your phone to continue the existing Tailscale authorization.")
                    .size(14),
                text("This code is displayed for up to 45 seconds. Closing it does not cancel authorization.")
                    .size(13)
                    .color(palette.muted),
            ]
            .spacing(12)
            .into()
        } else {
            let label = match &state.pending.display {
                Display::Reading => "Checking for a pending authorization…",
                Display::NoneAvailable => {
                    "No pending authorization was reported yet. Return to devices and check again."
                }
                Display::Failed(easy_tailscale_core::BackendError::Unsupported) => {
                    "The authorization provider is not supported."
                }
                Display::Failed(_) => "Could not read the pending authorization.",
                Display::Expired | Display::Visible(..) => {
                    "Code hidden. Return to devices and check again."
                }
                Display::Idle => "No authorization code displayed.",
            };
            text(label).size(15).into()
        };
        return column![
            text("Pending authorization").size(28),
            text("This page only reads an existing authorization; it does not change the login.")
                .size(14)
                .color(palette.muted),
            container(body)
                .width(Fill)
                .padding(16)
                .style(move |_| design::card(palette.card)),
            button("Back to devices").on_press(Message::Navigate(Page::Devices)),
        ]
        .spacing(16)
        .into();
    }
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
