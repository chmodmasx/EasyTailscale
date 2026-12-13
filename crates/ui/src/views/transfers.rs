//! Real application page. No synthetic recipient, path or completed job.
use crate::model::{Demo, Message};
use crate::readout::{StatusReport, diagnostic_summary};
use easy_tailscale_core::{Availability, BackendState};
use easy_tailscale_design_system::{self as design, Palette};
use iced::widget::{button, column, container, text};
use iced::{Element, Fill};

fn reason(report: Option<&StatusReport>, reading: bool) -> &'static str {
    if reading {
        return "Checking local daemon status";
    }
    let summary = diagnostic_summary(report);
    match (summary.availability, summary.state) {
        (Availability::Missing, _) => "Tailscale is not installed",
        (Availability::PermissionDenied, _) => "Local daemon access is denied",
        (Availability::Ready, BackendState::Running) => "Safe profile binding is unavailable",
        (Availability::Ready, BackendState::Stopped) => "Tailscale is disconnected",
        (Availability::Ready, BackendState::NeedsLogin) => "Sign-in is required",
        (Availability::Ready, BackendState::NeedsMachineAuth) => "Device approval is required",
        _ => "No confirmed running daemon",
    }
}

pub fn view(state: &Demo, palette: Palette) -> Element<'_, Message> {
    column![
        text("Transfers").size(28),
        text("Send and receive files with the official Tailscale daemon.")
            .size(14)
            .color(palette.muted),
        container(
            column![
                text(reason(state.report.as_ref(), state.reading)).size(20),
                text("File transfers are disabled in this development build."),
                text("A transfer must be bound to the confirmed account before any file is opened or dispatched.")
                    .size(14)
                    .color(palette.muted),
                text("No files have been accessed or transferred by this page.")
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Page;
    use crate::readout::DaemonReport;
    use easy_tailscale_core::{BackendError, Health};

    #[test]
    fn running_daemon_does_not_enable_transfer() {
        let report = Ok(DaemonReport {
            state: BackendState::Running,
            health: Health::Healthy,
            observed_at: 1,
            devices: Ok(None),
        });
        assert_eq!(
            reason(Some(&report), false),
            "Safe profile binding is unavailable"
        );
        assert_eq!(reason(Some(&report), true), "Checking local daemon status");
        assert_eq!(
            reason(Some(&Err(BackendError::Missing)), false),
            "Tailscale is not installed"
        );
    }

    #[test]
    fn page_is_live_only_and_cannot_start_daemon_action() {
        let mut state = Demo::new(false);
        state.update(Message::Navigate(Page::Transfers));
        assert_eq!(state.page, Page::Transfers);
        assert!(state.begin_read());
        assert!(state.local_action_state().is_none());
        let mut preview = Demo::new(true);
        preview.update(Message::Navigate(Page::Transfers));
        assert_ne!(preview.page, Page::Transfers);
    }
}
