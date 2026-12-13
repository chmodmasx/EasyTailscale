mod devices;
mod diagnostics;
mod enrollment;
mod local_action;
mod sidebar;
mod transfers;

use crate::model::{Demo, Message, Page};
use easy_tailscale_design_system as design;
use iced::widget::{container, row, scrollable};
use iced::{Element, Fill};

pub fn view(state: &Demo) -> Element<'_, Message> {
    let palette = design::Palette::new(state.dark());
    let content = match state.page {
        Page::Devices => devices::view(state, palette),
        Page::Enrollment => enrollment::view(state, palette),
        Page::Diagnostics => diagnostics::view(state, palette),
        Page::Transfers => transfers::view(state, palette),
    };
    row![
        sidebar::view(state, palette),
        scrollable(container(content).padding(28).width(Fill))
            .width(Fill)
            .height(Fill),
    ]
    .height(Fill)
    .into()
}
