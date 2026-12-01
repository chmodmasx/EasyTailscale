//! Iced lifecycle and bounded worker dispatch; no CLI dependency.
use crate::{model, views};
use easy_tailscale_core::BackendError;
use easy_tailscale_design_system as design;
use iced::{Element, Subscription, Task, Theme};
use model::{Demo, Message};
use crate::StatusReport;

type Probe = fn() -> StatusReport;

fn read_task(state: &mut Demo, probe: Probe) -> Task<Message> {
    if !state.begin_read() {
        return Task::none();
    }
    let (sender, receiver) = iced::futures::channel::oneshot::channel();
    if std::thread::Builder::new()
        .name("tailscale-status".into())
        .spawn(move || {
            let _ = sender.send(probe());
        })
        .is_err()
    {
        return Task::done(Message::StatusRead(Err(BackendError::Unavailable)));
    }
    Task::perform(
        async move { receiver.await.unwrap_or(Err(BackendError::Unavailable)) },
        Message::StatusRead,
    )
}

fn boot(preview: bool, probe: Probe) -> (Demo, Task<Message>) {
    let mut state = Demo::new(preview);
    let task = Task::batch([
        iced::system::theme().map(Message::SystemTheme),
        read_task(&mut state, probe),
    ]);
    (state, task)
}

fn update(state: &mut Demo, message: Message, probe: Probe) -> Task<Message> {
    if matches!(message, Message::Refresh) {
        return read_task(state, probe);
    }
    state.update(message);
    Task::none()
}

fn subscription(_: &Demo) -> Subscription<Message> {
    iced::system::theme_changes().map(Message::SystemTheme)
}

fn view(state: &Demo) -> Element<'_, Message> {
    views::view(state)
}

fn theme(state: &Demo) -> Theme {
    design::Palette::new(state.dark()).theme()
}

pub fn run(preview: bool, probe: Probe) -> iced::Result {
    iced::application(
        move || boot(preview, probe),
        move |state: &mut Demo, message| update(state, message, probe),
        view,
    )
    .title(if preview {
        "EasyTailscale — Preview"
    } else {
        "EasyTailscale"
    })
    .subscription(subscription)
    .theme(theme)
    .window_size((800.0, 560.0))
    .run()
}
