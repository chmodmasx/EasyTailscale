//! Shared visual tokens; independent of application state.

use iced::theme::Palette as IcedPalette;
use iced::widget::{button, container};
use iced::{Border, Color, Theme};

#[derive(Clone, Copy)]
pub struct Palette {
    pub window: Color,
    pub sidebar: Color,
    pub card: Color,
    pub text: Color,
    pub muted: Color,
    pub positive: Color,
    pub dark: bool,
}

impl Palette {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                window: rgb(27, 28, 32),
                sidebar: rgb(36, 37, 42),
                card: rgb(42, 43, 49),
                text: rgb(238, 238, 239),
                muted: rgb(184, 187, 197),
                positive: rgb(67, 207, 119),
                dark,
            }
        } else {
            Self {
                window: rgb(247, 247, 250),
                sidebar: rgb(234, 234, 240),
                card: Color::WHITE,
                text: rgb(36, 36, 43),
                muted: rgb(86, 86, 99),
                positive: rgb(21, 115, 63),
                dark,
            }
        }
    }

    pub fn theme(self) -> Theme {
        Theme::custom(
            if self.dark { "Easy Dark" } else { "Easy Light" },
            IcedPalette {
                background: self.window,
                text: self.text,
                primary: rgb(36, 99, 213),
                success: self.positive,
                warning: rgb(190, 120, 25),
                danger: rgb(190, 50, 55),
            },
        )
    }
}

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb8(r, g, b)
}

pub fn surface(color: Color) -> container::Style {
    container::Style::default().background(color)
}

pub fn card(color: Color) -> container::Style {
    surface(color).border(Border {
        radius: 12.0.into(),
        ..Border::default()
    })
}

/// QR contrast is deliberately independent of the desktop theme.
pub fn qr_style() -> iced::widget::qr_code::Style {
    iced::widget::qr_code::Style {
        cell: Color::BLACK,
        background: Color::WHITE,
    }
}

pub fn navigation(palette: Palette, selected: bool, status: button::Status) -> button::Style {
    let active = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let background = if selected {
        Some(rgb(36, 99, 213).into())
    } else if active {
        Some(palette.card.into())
    } else {
        None
    };
    button::Style {
        background,
        text_color: if selected { Color::WHITE } else { palette.text },
        border: Border {
            radius: 8.0.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}
