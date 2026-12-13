use crate::model::{Demo, Message, Page, ThemeChoice};
use crate::sidebar_focus::Target;
use easy_tailscale_design_system::{self as design, Palette};
use iced::widget::{button, column, container, space, text};
use iced::{Element, Fill};

pub fn view(state: &Demo, palette: Palette) -> Element<'_, Message> {
    container(
        column![
            text("EasyTailscale").size(21),
            text("PRIVATE NETWORK").size(12).color(palette.muted),
            navigation(
                "Devices",
                Page::Devices,
                state.page,
                state.sidebar_focus.is(Target::Page(Page::Devices)),
                palette,
            ),
            if state.preview {
                navigation(
                    "Link a device",
                    Page::Enrollment,
                    state.page,
                    state.sidebar_focus.is(Target::Page(Page::Enrollment)),
                    palette,
                )
            } else {
                text("Sign-in uses the local daemon")
                    .size(12)
                    .color(palette.muted)
                    .into()
            },
            if state.preview {
                space::vertical().height(0).into()
            } else {
                navigation(
                    "Diagnostics",
                    Page::Diagnostics,
                    state.page,
                    state.sidebar_focus.is(Target::Page(Page::Diagnostics)),
                    palette,
                )
            },
            if state.preview {
                space::vertical().height(0).into()
            } else {
                navigation(
                    "Transfers",
                    Page::Transfers,
                    state.page,
                    state.sidebar_focus.is(Target::Page(Page::Transfers)),
                    palette,
                )
            },
            space::vertical(),
            text("Appearance").size(13).color(palette.muted),
            appearance(
                "System",
                ThemeChoice::System,
                state.choice,
                state.sidebar_focus.is(Target::Theme(ThemeChoice::System)),
                palette,
            ),
            appearance(
                "Light",
                ThemeChoice::Light,
                state.choice,
                state.sidebar_focus.is(Target::Theme(ThemeChoice::Light)),
                palette,
            ),
            appearance(
                "Dark",
                ThemeChoice::Dark,
                state.choice,
                state.sidebar_focus.is(Target::Theme(ThemeChoice::Dark)),
                palette,
            ),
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
    focused: bool,
    palette: Palette,
) -> Element<'static, Message> {
    button(text(label).size(15))
        .padding([10, 12])
        .width(Fill)
        .style(move |_, status| focus_style(palette, current == page, focused, status))
        .on_press(Message::Navigate(page))
        .into()
}

fn appearance(
    label: &'static str,
    choice: ThemeChoice,
    current: ThemeChoice,
    focused: bool,
    palette: Palette,
) -> Element<'static, Message> {
    button(text(label).size(13))
        .padding([6, 12])
        .width(Fill)
        .style(move |_, status| focus_style(palette, current == choice, focused, status))
        .on_press(Message::Theme(choice))
        .into()
}

fn focus_style(
    palette: Palette,
    selected: bool,
    focused: bool,
    status: button::Status,
) -> button::Style {
    let mut style = design::navigation(palette, selected, status);
    if focused {
        style.border.width = 2.0;
        style.border.color = if selected {
            iced::Color::WHITE
        } else {
            palette.text
        };
    }
    style
}
