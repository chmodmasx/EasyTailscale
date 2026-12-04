//! Bounded, read-only observation of the current daemon during explicit QR display.

use crate::StatusReport;
use crate::model::{Demo, Message};
use easy_tailscale_core::BackendError;
use iced::Task;

pub(crate) fn read_task(state: &mut Demo, probe: fn() -> StatusReport) -> Task<Message> {
    let Some(id) = state.begin_enrollment_observation() else {
        return Task::none();
    };
    let (sender, receiver) = iced::futures::channel::oneshot::channel();
    if std::thread::Builder::new()
        .name("enrollment-status".into())
        .spawn(move || {
            let _ = sender.send(probe());
        })
        .is_err()
    {
        return Task::done(Message::EnrollmentObserved(
            id,
            Err(BackendError::Unavailable),
        ));
    }
    Task::perform(
        async move { receiver.await.unwrap_or(Err(BackendError::Unavailable)) },
        move |report| Message::EnrollmentObserved(id, report),
    )
}
