use crate::model::{Demo, Message, Page};
use crate::{DeviceList, Presence};
use easy_tailscale_core::{BackendError, BackendState, Health};
use easy_tailscale_design_system::{self as design, Palette};
use iced::widget::{button, column, container, row, rule, space, text, toggler};
use iced::{Alignment, Element, Fill};

pub fn view(state: &Demo, palette: Palette) -> Element<'_, Message> {
    if !state.preview {
        let pending: Element<'_, Message> = if state.can_request_pending() {
            button("Check pending sign-in")
                .on_press(Message::RequestPending)
                .into()
        } else {
            space::vertical().height(0).into()
        };
        return column![
            text("My devices").size(28),
            text("Manage your private network")
                .size(14)
                .color(palette.muted),
            container(
                column![
                    text(status_label(state)).size(20),
                    text(health_label(state)).size(14).color(palette.muted),
                ]
                .spacing(8),
            )
            .padding(20)
            .width(Fill)
            .style(move |_| design::card(palette.card)),
            button("Refresh status").on_press_maybe(
                (!state.reading && !state.pending.busy() && !state.action.busy())
                    .then_some(Message::Refresh)
            ),
            super::local_action::view(state, palette),
            pending,
            observed_inventory(state, palette),
        ]
        .spacing(16)
        .into();
    }
    let status = if state.connected {
        "Connected"
    } else {
        "Disconnected"
    };
    let color = if state.connected {
        palette.positive
    } else {
        palette.muted
    };
    let connection = container(
        row![
            column![
                text(status).size(21).color(color),
                text("Connection simulation").size(14).color(palette.muted),
            ]
            .spacing(6),
            space::horizontal(),
            toggler(state.connected).on_toggle(Message::Connected),
        ]
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .padding(20)
    .style(move |_| design::card(palette.card));

    let list = if state.connected {
        column![
            device("PC", "Desktop PC", "This device", palette, true),
            rule::horizontal(1),
            device("LT", "Laptop", "Online", palette, true),
            rule::horizontal(1),
            device("NAS", "NAS", "Online", palette, true),
            rule::horizontal(1),
            device("PH", "Phone", "Offline", palette, false),
        ]
        .spacing(9)
    } else {
        column![
            text("No current peer observations")
                .size(15)
                .color(palette.muted)
        ]
    };

    column![
        text("My devices").size(28),
        text("Manage your private network")
            .size(14)
            .color(palette.muted),
        connection,
        row![
            text("Linked devices").size(17),
            space::horizontal(),
            button(text("+ Link a device").size(14))
                .padding([8, 14])
                .on_press(Message::Navigate(Page::Enrollment)),
        ]
        .align_y(Alignment::Center),
        container(list)
            .width(Fill)
            .padding(16)
            .style(move |_| design::card(palette.card)),
    ]
    .spacing(14)
    .into()
}

fn device<'a>(
    initials: &'a str,
    name: &'a str,
    status: &'a str,
    palette: Palette,
    positive: bool,
) -> Element<'a, Message> {
    let color = if positive {
        palette.positive
    } else {
        palette.muted
    };
    row![
        container(text(initials).size(12).color(palette.text))
            .width(42)
            .height(34)
            .center_x(42)
            .center_y(34)
            .style(move |_| design::card(palette.sidebar)),
        text(name).size(16),
        space::horizontal(),
        text(status).size(13).color(color),
    ]
    .spacing(12)
    .align_y(Alignment::Center)
    .into()
}

fn status_label(state: &Demo) -> &'static str {
    if state.action.busy() {
        return "Local connection request in progress";
    }
    if state.reading && !state.auto_reading {
        return "Reading local daemon…";
    }
    match state.report.as_ref() {
        Some(Ok(report)) => match report.state {
            BackendState::Running => "Tailscale reports Running",
            BackendState::Stopped => "Tailscale stopped",
            BackendState::NeedsLogin => "Sign-in required",
            BackendState::NeedsMachineAuth => "Administrator approval required",
            BackendState::Starting => "Tailscale starting",
            BackendState::NoState | BackendState::Unknown => "Daemon state unknown",
        },
        Some(Err(BackendError::Missing)) => "Tailscale CLI not found",
        Some(Err(BackendError::PermissionDenied)) => "Access denied",
        Some(Err(BackendError::Timeout)) => "Daemon query timed out",
        Some(Err(BackendError::MalformedResponse)) => "Invalid daemon response",
        Some(Err(BackendError::Unsupported)) => "Unsupported local executable",
        Some(Err(_)) => "Daemon status unavailable",
        None => "No daemon observation",
    }
}

fn health_label(state: &Demo) -> &'static str {
    if state.auto_reading {
        return "Refreshing last daemon observation…";
    }
    match state.report.as_ref() {
        Some(Ok(report)) => match report.health {
            Health::Healthy => "No known health problems reported.",
            Health::Degraded => "Daemon reports a health problem.",
            Health::Unknown => "Daemon health unknown.",
        },
        _ => "No daemon health observation.",
    }
}

fn observed_inventory(state: &Demo, palette: Palette) -> Element<'_, Message> {
    let note = |value: &'static str| -> Element<'_, Message> {
        text(value).size(15).color(palette.muted).into()
    };
    let Some(Ok(report)) = state.report.as_ref() else {
        return note("No current device observation.");
    };
    if report.state != BackendState::Running {
        return note("Device list is unavailable while the daemon is not running.");
    }
    if let Some(list) = report.visible_devices() {
        return observed_list(list, palette);
    }
    match &report.devices {
        Err(_) => note("Device inventory could not be read. Status is still available."),
        Ok(_) => note("The daemon did not report an identified network."),
    }
}

fn observed_list(list: &DeviceList, palette: Palette) -> Element<'_, Message> {
    let mut rows = column![device("PC", &list.local.name, "This device", palette, true)];
    for peer in &list.peers {
        let (status, positive) = match peer.presence {
            Presence::ReportedOnline => ("Reported online", true),
            Presence::NotReportedOnline => ("Not reported online", false),
            Presence::Unknown => ("Unknown", false),
        };
        rows = rows
            .push(rule::horizontal(1))
            .push(device("DEV", &peer.name, status, palette, positive));
    }
    column![
        text("Observed devices").size(17),
        container(rows.spacing(9))
            .width(Fill)
            .padding(16)
            .style(move |_| design::card(palette.card)),
        text("Reported presence does not confirm service reachability.")
            .size(13)
            .color(palette.muted),
    ]
    .spacing(8)
    .into()
}
