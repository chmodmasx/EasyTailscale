//! Opt-in Iced daemon shell. The ordinary desktop application is unchanged.
//! A Wayland surface is destroyed/recreated rather than hidden/unminimized.

use super::{ActionProbe, EnrollmentProbe, PendingProbe, Probe, model};
use easy_tailscale_system_integration::{CloseDecision, TrayAvailability, close_decision};
use easy_tailscale_system_integration::tray::TrayItem;
use iced::{Element, Subscription, Task, Theme, window};
use std::{fmt, sync::Arc};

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
}

struct State {
    demo: model::Demo,
    window: Option<window::Id>,
    tray: Option<Handle>,
    registered: bool,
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

    fn can_hide(&self) -> bool {
        self.demo.page == model::Page::Devices
            && !self.demo.action.busy()
            && !self.demo.action.confirming()
            && !self.demo.pending.busy()
    }
}

fn boot(probe: Probe) -> (State, Task<Message>) {
    let (demo, initial) = super::boot(false, probe, None);
    let mut state = State {
        demo,
        window: None,
        tray: None,
        registered: false,
    };
    let open = state.open();
    let register = Task::perform(
        async { TrayItem::register().await.map(|item| Handle(Arc::new(item))) },
        Message::Registered,
    );
    (state, Task::batch([open, initial.map(Message::Ui), register]))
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
            super::update_with_events(&mut state.demo, message, probe, pending, enrollment, action)
                .map(Message::Ui)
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
            let availability = if state.registered {
                TrayAvailability::RegisteredHost
            } else {
                TrayAvailability::Unavailable
            };
            match close_decision(
                state.can_hide(),
                availability,
                state.tray.is_some(),
                false,
            ) {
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
        Message::Quit => iced::exit(),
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
    use iced::widget::{button, column, row, text};
    let label = if state.registered {
        "Tray active (experimental)"
    } else {
        "Tray unavailable — closing exits"
    };
    column![
        row![text(label), button("Quit").on_press(Message::Quit)]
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
    probe: Probe,
    pending: PendingProbe,
    enrollment: EnrollmentProbe,
    action: ActionProbe,
) -> iced::Result {
    iced::daemon(
        move || boot(probe),
        move |state: &mut State, message| {
            update(state, message, probe, pending, enrollment, action)
        },
        view,
    )
    .title("EasyTailscale — Tray experiment")
    .theme(|state: &State, _| -> Theme { super::theme(&state.demo) })
    .subscription(subscription)
    .run()
}
