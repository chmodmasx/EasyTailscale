use crate::model::{Demo, Message, Page, ThemeChoice};
use easy_tailscale_design_system::{self as design, Palette};
use iced::widget::{button, column, container, space, text};
use iced::{Element, Fill};

pub fn view(state: &Demo, palette: Palette) -> Element<'_, Message> {
    container(
        column![
            text("EasyTailscale").size(21),
            text("PRIVATE NETWORK").size(12).color(palette.muted),
            navigation("Devices", Page::Devices, state.page, palette),
            if state.preview {
                navigation("Link a device", Page::Enrollment, state.page, palette)
            } else {
                text("Sign-in uses the local daemon")
                    .size(12)
                    .color(palette.muted)
                    .into()
            },
            if state.preview {
                space::vertical().height(0).into()
            } else {
                navigation("Diagnostics", Page::Diagnostics, state.page, palette)
            },
            space::vertical(),
            text("Appearance").size(13).color(palette.muted),
            appearance("System", ThemeChoice::System, state.choice, palette),
            appearance("Light", ThemeChoice::Light, state.choice, palette),
            appearance("Dark", ThemeChoice::Dark, state.choice, palette),
            text(if state.preview {
                "Synthetic preview"
            } else {
                "Development build"
            })
            .size(12)
            .color(palette.muted),
        ]
        .spacing(8),
    )
    .padding(18)
    .width(200)
    .height(Fill)
    .style(move |_| design::surface(palette.sidebar))
    .into()
}

fn navigation(
    label: &'static str,
    page: Page,
    current: Page,
    palette: Palette,
) -> Element<'static, Message> {
    button(text(label).size(15))
        .padding([10, 12])
        .width(Fill)
        .style(move |_, status| design::navigation(palette, current == page, status))
        .on_press(Message::Navigate(page))
        .into()
}

fn appearance(
    label: &'static str,
    choice: ThemeChoice,
    current: ThemeChoice,
    palette: Palette,
) -> Element<'static, Message> {
    button(text(label).size(13))
        .padding([6, 12])
        .width(Fill)
        .style(move |_, status| design::navigation(palette, current == choice, status))
        .on_press(Message::Theme(choice))
        .into()
}
