//! Low-frequency refresh scheduling without an extra async runtime.
//! Each successful timer produces exactly one tick. No daemon access here.

use crate::model::Message;
use iced::Task;
use std::time::Duration;

const INTERVAL: Duration = Duration::from_secs(5);

pub(crate) fn next_tick() -> Task<Message> {
    let (sender, receiver) = iced::futures::channel::oneshot::channel();
    // Sleep outside the Iced executor. A failed timer allocation leaves
    // manual Refresh available and must not cause a tight retry loop.
    if std::thread::Builder::new()
        .name("status-refresh-clock".into())
        .spawn(move || {
            std::thread::sleep(INTERVAL);
            let _ = sender.send(());
        })
        .is_err()
    {
        return Task::none();
    }
    Task::perform(async move { receiver.await.is_ok() }, |fired| {
        if fired {
            Message::AutoRefresh
        } else {
            Message::RefreshClockEnded
        }
    })
}
