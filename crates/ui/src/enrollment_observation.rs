//! Bounded, read-only observation of the current daemon during explicit QR display.

use crate::StatusReport;
use crate::model::{Demo, Message};
use easy_tailscale_core::BackendError;
use iced::Task;

/// A comparison verdict, never a replacement URL or proof of profile identity.
#[derive(Clone, Debug)]
pub enum EnrollmentObservation {
    Unchanged,
    Changed(StatusReport),
}

pub(crate) fn read_task(
    state: &mut Demo,
    probe: fn(&str) -> EnrollmentObservation,
) -> Task<Message> {
    let Some(expected) = state.pending.expected_url().map(str::to_owned) else {
        return Task::none();
    };
    let Some(id) = state.begin_enrollment_observation() else {
        return Task::none();
    };
    let (sender, receiver) = iced::futures::channel::oneshot::channel();
    let unavailable = || EnrollmentObservation::Changed(Err(BackendError::Unavailable));
    if std::thread::Builder::new()
        .name("enrollment-status".into())
        .spawn(move || {
            let _ = sender.send(probe(&expected));
        })
        .is_err()
    {
        return Task::done(Message::EnrollmentObserved(id, unavailable()));
    }
    Task::perform(
        async move { receiver.await.unwrap_or_else(|_| unavailable()) },
        move |report| Message::EnrollmentObserved(id, report),
    )
}
