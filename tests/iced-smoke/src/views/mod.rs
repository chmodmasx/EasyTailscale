mod devices;
mod enrollment;
mod sidebar;

use crate::{design, model::{Demo, Message, Page}};
use iced::widget::{container, row, scrollable};
use iced::{Element, Fill};

pub fn view(state: &Demo) -> Element<'_, Message> {
    let palette = design::Palette::new(state.dark());
    let content = match state.page {
        Page::Devices => devices::view(state, palette),
        Page::Enrollment => enrollment::view(state, palette),
    };
    row![
        sidebar::view(state, palette),
        scrollable(container(content).padding(28).width(Fill)).width(Fill).height(Fill),
    ]
    .height(Fill)
    .into()
}
