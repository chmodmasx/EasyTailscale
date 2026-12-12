//! Read-only local diagnostic view, no network probes or exported identifiers.
use crate::model::{Demo, Message};
use crate::readout::diagnostic_summary;
use easy_tailscale_core::{Availability, BackendState, Health};
use easy_tailscale_design_system::{self as design, Palette};
use iced::widget::{button, column, container, text};
use iced::{Element, Fill};

pub fn view(state: &Demo, palette: Palette) -> Element<'_, Message> {
    let summary = diagnostic_summary(state.report.as_ref());
    let availability = match summary.availability {
        Availability::Ready => "Local daemon responded",
        Availability::Missing => "Tailscale CLI not installed",
        Availability::PermissionDenied => "Access denied",
        Availability::Unavailable => "Local status unavailable",
        Availability::Unknown => "No confirmed observation",
    };
    let backend = match summary.state {
        BackendState::Running => "Running",
        BackendState::Stopped => "Stopped",
        BackendState::NeedsLogin => "Sign-in required",
        BackendState::NeedsMachineAuth => "Approval required",
        BackendState::Starting => "Starting",
        BackendState::NoState | BackendState::Unknown => "Unknown",
    };
    let health = match summary.health {
        Health::Healthy => "No known problems reported",
        Health::Degraded => "Daemon reports a health problem",
        Health::Unknown => "Unknown",
    };
    column![
        text("Diagnostics").size(28),
        text("Local observations only. No network probes or account data.")
            .size(14)
            .color(palette.muted),
        container(
            column![
                text(availability).size(20),
                text(format!("Daemon state: {backend}")),
                text(format!("Reported health: {health}")),
                text("This does not establish peer connectivity or permissions.")
                    .size(13)
                    .color(palette.muted),
            ]
            .spacing(12),
        )
        .padding(20)
        .width(Fill)
        .style(move |_| design::card(palette.card)),
        button("Refresh local status").on_press_maybe(
            (!state.preview && !state.reading && !state.pending.busy() && !state.action.busy())
                .then_some(Message::Refresh)
        ),
    ]
    .spacing(16)
    .into()
}
