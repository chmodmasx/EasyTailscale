//! Opt-in Iced daemon shell. The ordinary desktop application is unchanged.
//! A Wayland surface is destroyed/recreated rather than hidden/unminimized.

use super::{ActionProbe, EnrollmentProbe, PendingProbe, Probe, model};
use crate::tray_notifications::Runtime as NotificationRuntime;
use crate::tray_settings::{Settings, persisted_theme, theme_choice};
use easy_tailscale_configuration::{Error as ConfigError, Preferences};
use easy_tailscale_system_integration::session::notify;
use easy_tailscale_system_integration::tray::TrayItem;
use easy_tailscale_system_integration::{CloseDecision, TrayAvailability, close_decision};
use iced::{Element, Subscription, Task, Theme, window};
use std::{fmt, sync::Arc, time::Instant};

#[derive(Clone)]
struct Handle(Arc<TrayItem>);

impl fmt::Debug for Handle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TrayHandle")
    }
}

#[derive(Clone, Debug)]
enum Message {
    Ui(model::Message),
    Registered(Option<Handle>),
    Sample(bool, bool),
    Opened(window::Id),
    CloseRequested(window::Id),
    Closed(window::Id),
    Quit,
    Notifications(bool),
    NoticeCompleted,
    CloseToTray(bool),
    SaveSettings,
    SettingsSaved(Preferences, Result<(), ConfigError>),
}

struct State {
    demo: model::Demo,
    window: Option<window::Id>,
    tray: Option<Handle>,
    registered: bool,
    notifications: NotificationRuntime,
    started: Instant,
    close_to_tray: bool,
    settings: Option<Settings>,
}

impl State {
    fn open(&mut self) -> Task<Message> {
        if self.window.is_some() {
            return Task::none();
        }
        let (id, task) = window::open(window::Settings {
            size: iced::Size::new(800.0, 560.0),
            exit_on_close_request: false,
            ..window::Settings::default()
        });
        self.window = Some(id);
        task.map(Message::Opened)
    }

    fn sample(&self) -> Task<Message> {
        let Some(handle) = self.tray.clone() else {
            return Task::none();
        };
        Task::perform(
            async move { handle.0.next_sample().await },
            |(registered, activated)| Message::Sample(registered, activated),
        )
    }

    fn notify_observation(&mut self) -> Task<Message> {
        let elapsed = u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX);
        match self
            .notifications
            .observe(self.demo.report.as_ref(), elapsed)
        {
            Some(notice) => Task::perform(notify(notice), |_| Message::NoticeCompleted),
            None => Task::none(),
        }
    }

    fn preferences(&self) -> Preferences {
        Preferences {
            theme: persisted_theme(self.demo.choice),
            close_to_tray: self.close_to_tray,
            notifications: self.notifications.enabled(),
        }
    }

    fn saving(&self) -> bool {
        self.settings
            .as_ref()
            .is_some_and(|settings| settings.saving)
    }

    fn can_hide(&self) -> bool {
        self.close_to_tray
            && matches!(
                self.demo.page,
                model::Page::Devices | model::Page::Diagnostics | model::Page::Transfers
            )
            && !self.demo.action.busy()
            && !self.demo.action.confirming()
            && !self.demo.pending.busy()
    }
}

fn boot(
    probe: Probe,
    notifications_enabled: bool,
    settings: Option<Settings>,
) -> (State, Task<Message>) {
    let (demo, initial) = super::boot(false, probe, None);
    let mut state = State {
        demo,
        window: None,
        tray: None,
        registered: false,
        notifications: NotificationRuntime::default(),
        started: Instant::now(),
        close_to_tray: true,
        settings,
    };
    if let Some(settings) = &state.settings {
        state.close_to_tray = settings.saved.close_to_tray;
        state.demo.choice = theme_choice(settings.saved.theme);
        state
            .notifications
            .set_enabled(settings.saved.notifications);
    } else {
        state.notifications.set_enabled(notifications_enabled);
    }
    let open = state.open();
    let register = Task::perform(
        async {
            TrayItem::register()
                .await
                .map(|item| Handle(Arc::new(item)))
        },
        Message::Registered,
    );
    (
        state,
        Task::batch([open, initial.map(Message::Ui), register]),
    )
}

fn update(
    state: &mut State,
    message: Message,
    probe: Probe,
    pending: PendingProbe,
    enrollment: EnrollmentProbe,
    action: ActionProbe,
) -> Task<Message> {
    match message {
        Message::Ui(message) => {
            let accepted = match &message {
                model::Message::StatusRead(_) => state.demo.reading,
                model::Message::LocalActionFinished(_) => state.demo.action.busy(),
                _ => false,
            };
            let ordinary = super::update_with_events(
                &mut state.demo,
                message,
                probe,
                pending,
                enrollment,
                action,
            )
            .map(Message::Ui);
            let notice = if accepted {
                state.notify_observation()
            } else {
                Task::none()
            };
            Task::batch([ordinary, notice])
        }
        Message::Notifications(enabled) => {
            state.notifications.set_enabled(enabled);
            Task::none()
        }
        Message::CloseToTray(enabled) => {
            state.close_to_tray = enabled;
            Task::none()
        }
        Message::SaveSettings => {
            let current = state.preferences();
            state.settings.as_mut().map_or_else(Task::none, |settings| {
                settings
                    .save(current)
                    .map(|(saved, result)| Message::SettingsSaved(saved, result))
            })
        }
        Message::SettingsSaved(saved, result) => {
            if let Some(settings) = &mut state.settings {
                settings.complete(saved, result);
            }
            Task::none()
        }
        Message::NoticeCompleted => {
            state.notifications.completed();
            Task::none()
        }
        Message::Registered(handle) => {
            state.registered = handle.is_some();
            state.tray = handle;
            state.sample()
        }
        Message::Sample(registered, activated) => {
            state.registered = registered;
            if !registered {
                state.tray = None;
                return state.open();
            }
            let restore = if activated {
                state.open()
            } else {
                Task::none()
            };
            Task::batch([restore, state.sample()])
        }
        Message::CloseRequested(id) if state.window == Some(id) => {
            if state.saving() {
                return Task::none();
            }
            let availability = if state.registered {
                TrayAvailability::RegisteredHost
            } else {
                TrayAvailability::Unavailable
            };
            match close_decision(state.can_hide(), availability, state.tray.is_some(), false) {
                CloseDecision::Hide => {
                    state.window = None;
                    window::close(id)
                }
                CloseDecision::Exit => iced::exit(),
            }
        }
        // Unexpected destruction: recover if the process is still reachable.
        Message::Closed(id) if state.window == Some(id) => {
            state.window = None;
            if state.registered {
                state.open()
            } else {
                iced::exit()
            }
        }
        Message::Quit if !state.saving() => iced::exit(),
        Message::Opened(id) => {
            if state.window != Some(id) {
                window::close(id)
            } else {
                Task::none()
            }
        }
        _ => Task::none(),
    }
}

fn view(state: &State, _: window::Id) -> Element<'_, Message> {
    use iced::widget::{button, column, row, text, toggler};
    let label = if state.registered && state.close_to_tray {
        "Tray active (experimental)"
    } else if state.registered {
        "Closing exits"
    } else {
        "Tray unavailable — closing exits"
    };
    if let Some(settings) = &state.settings {
        return column![
            row![
                toggler(state.close_to_tray)
                    .label("Close to tray")
                    .width(156)
                    .on_toggle(Message::CloseToTray),
                toggler(state.notifications.enabled())
                    .label("Notifications")
                    .width(156)
                    .on_toggle(Message::Notifications),
                button("Save preferences").width(184).on_press_maybe(
                    settings
                        .can_save(state.preferences())
                        .then_some(Message::SaveSettings)
                ),
                button("Quit")
                    .width(64)
                    .on_press_maybe((!state.saving()).then_some(Message::Quit)),
            ]
            .spacing(12)
            .padding(8)
            .height(48)
            .align_y(iced::Alignment::Center),
            row![text(label).size(13), text(settings.status).size(13)]
                .spacing(16)
                .padding([0, 8]),
            super::view(&state.demo).map(Message::Ui),
        ]
        .into();
    }
    column![
        row![
            text(label),
            toggler(state.notifications.enabled())
                .label("Notifications")
                .on_toggle(Message::Notifications),
            button("Quit").on_press(Message::Quit)
        ]
        .spacing(12)
        .padding(8),
        super::view(&state.demo).map(Message::Ui),
    ]
    .into()
}

fn subscription(state: &State) -> Subscription<Message> {
    Subscription::batch([
        super::subscription(&state.demo).map(Message::Ui),
        window::close_requests().map(Message::CloseRequested),
        window::close_events().map(Message::Closed),
    ])
}

pub fn run(
    notifications_enabled: bool,
    probe: Probe,
    pending: PendingProbe,
    enrollment: EnrollmentProbe,
    action: ActionProbe,
) -> iced::Result {
    run_mode(
        notifications_enabled,
        None,
        probe,
        pending,
        enrollment,
        action,
    )
}

pub fn run_settings(
    probe: Probe,
    pending: PendingProbe,
    enrollment: EnrollmentProbe,
    action: ActionProbe,
) -> iced::Result {
    run_mode(
        false,
        Some(Settings::load()),
        probe,
        pending,
        enrollment,
        action,
    )
}

fn run_mode(
    notifications_enabled: bool,
    settings: Option<Settings>,
    probe: Probe,
    pending: PendingProbe,
    enrollment: EnrollmentProbe,
    action: ActionProbe,
) -> iced::Result {
    let title = if settings.is_some() {
        "EasyTailscale — Desktop settings"
    } else {
        "EasyTailscale — Tray experiment"
    };
    iced::daemon(
        move || boot(probe, notifications_enabled, settings.clone()),
        move |state: &mut State, message| {
            update(state, message, probe, pending, enrollment, action)
        },
        view,
    )
    .title(title)
    .theme(|state: &State, _| -> Theme { super::theme(&state.demo) })
    .subscription(subscription)
    .run()
}
