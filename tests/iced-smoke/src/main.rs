//! Isolated Iced feasibility executable; all displayed devices are synthetic.
mod design;

use iced::widget::{button, column, container, qr_code, row, space, text};
use iced::{Element, Fill, Theme};

const SAMPLE: &str = "https://example.invalid/easy-tailscale-smoke";

struct Demo {
    dark: bool,
    qr: bool,
    data: qr_code::Data,
}

impl Demo {
    fn new() -> Self {
        Self {
            dark: std::env::var("EASYTAILSCALE_SMOKE_THEME").as_deref() == Ok("dark"),
            qr: std::env::var("EASYTAILSCALE_SMOKE_PAGE").as_deref() == Ok("qr"),
            data: qr_code::Data::new(SAMPLE).expect("fixed synthetic QR"),
        }
    }
}

#[derive(Clone, Debug)]
enum Message {
    ToggleTheme,
    Devices,
    Qr,
}

fn update(state: &mut Demo, message: Message) {
    match message {
        Message::ToggleTheme => state.dark = !state.dark,
        Message::Devices => state.qr = false,
        Message::Qr => state.qr = true,
    }
}

fn view(state: &Demo) -> Element<'_, Message> {
    let palette = design::Palette::new(state.dark);
    let sidebar = container(
        column![
            text("EasyTailscale").size(21),
            text("Design preview").size(13).color(palette.muted),
            button("Devices").on_press(Message::Devices).width(Fill),
            button("Enrollment demo").on_press(Message::Qr).width(Fill),
            space::vertical(),
            text("Synthetic data").size(13).color(palette.muted),
            button(if state.dark { "Light theme" } else { "Dark theme" })
                .on_press(Message::ToggleTheme)
                .width(Fill),
        ]
        .spacing(14),
    )
    .padding(20)
    .width(210)
    .height(Fill)
    .style(move |_| design::surface(palette.sidebar));

    let content: Element<'_, Message> = if state.qr {
        column![
            text("Link a device").size(28),
            text("QR rendering test — not a real login.").color(palette.muted),
            container(
                qr_code::QRCode::new(&state.data)
                    .cell_size(5)
                    .style(|_| design::qr_style()),
            )
                .padding(24)
                .style(|_| design::surface(iced::Color::WHITE)),
            button("Back").on_press(Message::Devices),
        ]
        .spacing(18)
        .into()
    } else {
        let card = container(
            column![
                text("Connected (simulated)").size(20).color(palette.positive),
                text("Your private network").color(palette.muted),
            ]
            .spacing(6),
        )
        .width(Fill)
        .padding(20)
        .style(move |_| design::card(palette.card));
        let list = container(
            column![
                device("Desktop PC", "This device", palette),
                device("Laptop", "Online", palette),
                device("NAS", "Online", palette),
                device("Phone", "Offline", palette),
            ]
            .spacing(14),
        )
        .width(Fill)
        .padding(20)
        .style(move |_| design::card(palette.card));
        column![
            text("My devices").size(28),
            card,
            text("Linked devices").size(17),
            list,
            button("Link a device").on_press(Message::Qr).width(Fill),
        ]
        .spacing(16)
        .into()
    };

    row![sidebar, container(content).padding(28).width(Fill).height(Fill)]
        .height(Fill)
        .into()
}

fn device<'a>(
    name: &'a str,
    status: &'a str,
    palette: design::Palette,
) -> Element<'a, Message> {
    row![
        text(name).size(17),
        space::horizontal(),
        text(status).size(14).color(palette.muted),
    ]
    .into()
}

fn theme(state: &Demo) -> Theme {
    design::Palette::new(state.dark).theme()
}

fn main() -> iced::Result {
    iced::application(Demo::new, update, view)
        .title("EasyTailscale — Iced smoke")
        .theme(theme)
        .window_size((800.0, 560.0))
        .run()
}
