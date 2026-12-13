//! Iced lifecycle and bounded worker dispatch; no CLI dependency.

#[cfg(feature = "experimental-tray")]
#[path = "tray_desktop.rs"]
mod tray_desktop;
#[cfg(feature = "experimental-tray")]
pub use tray_desktop::{run as run_experimental_tray, run_settings};

use crate::enrollment_observation::EnrollmentObservation;
use crate::ipn_runtime::{Runtime, WatchProbe};
use crate::observation_schedule::DeviceRead;
use crate::pending::{DISPLAY_TIME, read_requested_pending};
use crate::{ActionError, ActionReport, LocalAction, PendingReport, StatusReport};
use crate::{model, views};
use easy_tailscale_core::{BackendError, BackendState};
use easy_tailscale_design_system as design;
use iced::{Element, Subscription, Task, Theme};
use model::{Demo, Message};
use std::sync::mpsc;
use std::time::Instant;

type Probe = fn() -> StatusReport;
type PendingProbe = fn() -> PendingReport;
type EnrollmentProbe = fn(&str) -> EnrollmentObservation;
type ActionProbe = fn(LocalAction, BackendState) -> ActionReport;

fn read_task(state: &mut Demo, probe: Probe, automatic: bool) -> Task<Message> {
    let started = if automatic {
        state.begin_auto_read()
    } else {
        state.begin_read()
    };
    if !started {
        return Task::none();
    }
    if automatic && std::env::var_os("EASYTAILSCALE_LAB_METRICS").is_some() {
        eprintln!("LAB_STATUS: automatic-read");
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

fn pending_task(state: &mut Demo, probe: PendingProbe, wait_for_challenge: bool) -> Task<Message> {
    if !state.can_request_pending() {
        return Task::none();
    }
    let (cancel_tx, cancel_rx) = mpsc::channel();
    let Some(id) = state.pending.begin(cancel_tx) else {
        return Task::none();
    };
    state.page = model::Page::Enrollment;
    let (result_tx, result_rx) = iced::futures::channel::oneshot::channel();
    let (timer_tx, timer_rx) = iced::futures::channel::oneshot::channel();
    if std::thread::Builder::new()
        .name("pending-authorization".into())
        .spawn(move || {
            let report = read_requested_pending(probe, &cancel_rx, wait_for_challenge);
            let has_qr = matches!(&report, Ok(Some(_)));
            let deadline = Instant::now() + DISPLAY_TIME;
            if result_tx.send((report, deadline)).is_ok()
                && has_qr
                && matches!(
                    cancel_rx.recv_timeout(deadline.saturating_duration_since(Instant::now())),
                    Err(mpsc::RecvTimeoutError::Timeout)
                )
            {
                let _ = timer_tx.send(());
            }
        })
        .is_err()
    {
        return Task::done(Message::PendingRead(
            id,
            Err(BackendError::Unavailable),
            Instant::now(),
        ));
    }
    Task::batch([
        Task::perform(
            async move {
                result_rx
                    .await
                    .unwrap_or((Err(BackendError::Unavailable), Instant::now()))
            },
            move |(report, deadline)| Message::PendingRead(id, report, deadline),
        ),
        Task::perform(async move { timer_rx.await.is_ok() }, move |expired| {
            if expired {
                Message::PendingExpired(id)
            } else {
                Message::PendingTimerEnded
            }
        }),
    ])
}

fn action_task(state: &mut Demo, action: ActionProbe) -> Task<Message> {
    let Some((intent, observed)) = state.begin_local_action() else {
        return Task::none();
    };
    let (tx, rx) = iced::futures::channel::oneshot::channel();
    let unavailable = || ActionReport {
        request: Err(ActionError::WriteUnconfirmed),
        observation: Err(BackendError::Unavailable),
    };
    if std::thread::Builder::new()
        .name("local-daemon-intent".into())
        .spawn(move || {
            let _ = tx.send(action(intent, observed));
        })
        .is_err()
    {
        return Task::done(Message::LocalActionFinished(unavailable()));
    }
    Task::perform(
        async move { rx.await.unwrap_or_else(|_| unavailable()) },
        Message::LocalActionFinished,
    )
}

fn boot(preview: bool, probe: Probe, watch: Option<WatchProbe>) -> (Demo, Task<Message>) {
    let mut state = Demo::new(preview);
    if !preview {
        state.ipn = watch.map(Runtime::new);
    }
    let task = Task::batch([
        iced::system::theme().map(Message::SystemTheme),
        read_task(&mut state, probe, false),
        state.ipn.as_mut().map_or_else(Task::none, Runtime::start),
        if preview {
            Task::none()
        } else {
            crate::refresh_clock::next_tick()
        },
    ]);
    (state, task)
}

fn update(
    state: &mut Demo,
    message: Message,
    probe: Probe,
    pending: PendingProbe,
    enrollment: EnrollmentProbe,
    action: ActionProbe,
) -> Task<Message> {
    let message = if matches!(message, Message::FocusActivate) {
        let Some(message) = state.sidebar_focus.action(state.preview) else {
            return Task::none();
        };
        message
    } else {
        message
    };
    if matches!(message, Message::Refresh) {
        return read_task(state, probe, false);
    }
    if matches!(message, Message::AutoRefresh) {
        if state.preview {
            return Task::none();
        }
        return Task::batch([
            if state.page == model::Page::Enrollment {
                crate::enrollment_observation::read_task(state, enrollment)
            } else if state.ipn.is_none() {
                read_task(state, probe, true)
            } else {
                // IPN Devices reads are arbitrated after the ordinary update.
                Task::none()
            },
            crate::refresh_clock::next_tick(),
        ]);
    }
    if matches!(message, Message::RequestPending) {
        return pending_task(state, pending, false);
    }
    if matches!(message, Message::ConfirmLocalAction) {
        return action_task(state, action);
    }
    let leaving_authorization = !state.preview
        && state.page == model::Page::Enrollment
        && matches!(
            message,
            Message::Navigate(
                model::Page::Devices | model::Page::Diagnostics | model::Page::Transfers
            )
        );
    let pending_finished = !state.preview
        && state.page == model::Page::Devices
        && matches!(
            message,
            Message::PendingRead(..) | Message::EnrollmentObserved(..)
        );
    let open_pending = matches!(
        &message,
        Message::LocalActionFinished(report) if state.should_open_pending(report)
    );
    state.update(message);
    if open_pending {
        return pending_task(state, pending, true);
    }
    if leaving_authorization || pending_finished {
        return read_task(state, probe, false);
    }
    Task::none()
}

// The established read/action gate remains authoritative. Event notifications
// only request a new observation, never a mutation or a pending URL lookup.
fn update_with_events(
    state: &mut Demo,
    message: Message,
    probe: Probe,
    pending: PendingProbe,
    enrollment: EnrollmentProbe,
    action: ActionProbe,
) -> Task<Message> {
    let tick = matches!(message, Message::AutoRefresh);
    if state.reading && matches!(&message, Message::StatusRead(_)) {
        if std::env::var_os("EASYTAILSCALE_LAB_METRICS").is_some()
            && matches!(&message, Message::StatusRead(Err(_)))
        {
            eprintln!("LAB_STATUS: read-failed");
        }
        if let Some(runtime) = &mut state.ipn {
            let failed = matches!(&message, Message::StatusRead(Err(_)));
            runtime.finish_device_read(failed);
            if failed {
                eprintln!("IPN_DESKTOP: status-unavailable");
            }
        }
    }
    match &message {
        Message::IpnSignal(id) => {
            if let Some(runtime) = &mut state.ipn {
                runtime.signal(*id);
            }
        }
        Message::IpnFinished(id, exit) => {
            if let Some(runtime) = &mut state.ipn {
                runtime.finished(*id, *exit);
            }
        }
        _ => {}
    }
    let ordinary = update(state, message, probe, pending, enrollment, action);
    let allowed = state.can_event_read();
    let observation = match state.page {
        model::Page::Devices | model::Page::Diagnostics | model::Page::Transfers => {
            let requested = state.ipn.as_mut().and_then(|runtime| {
                if tick {
                    runtime.note_safety_tick();
                }
                runtime.take_device_read(allowed)
            });
            match requested {
                Some(DeviceRead::Safety) => {
                    eprintln!("IPN_DESKTOP: safety-read");
                    read_task(state, probe, true)
                }
                Some(DeviceRead::Event) => {
                    eprintln!("IPN_DESKTOP: event-read");
                    read_task(state, probe, true)
                }
                None => Task::none(),
            }
        }
        model::Page::Enrollment => {
            if state
                .ipn
                .as_mut()
                .is_some_and(|runtime| runtime.take_refresh(allowed))
            {
                eprintln!("IPN_DESKTOP: event-read");
                crate::enrollment_observation::read_task(state, enrollment)
            } else {
                Task::none()
            }
        }
    };
    // Deferred invalidations and reconnects are also revisited by the
    // existing five-second clock. No new periodic GUI timer is required.
    let restart = if tick {
        state.ipn.as_mut().map_or_else(Task::none, Runtime::start)
    } else {
        Task::none()
    };
    Task::batch([ordinary, observation, restart])
}

fn subscription(_: &Demo) -> Subscription<Message> {
    Subscription::batch([
        iced::system::theme_changes().map(Message::SystemTheme),
        iced::keyboard::listen().filter_map(crate::sidebar_focus::keyboard_message),
    ])
}

fn view(state: &Demo) -> Element<'_, Message> {
    views::view(state)
}

fn theme(state: &Demo) -> Theme {
    design::Palette::new(state.dark()).theme()
}

pub fn run(
    preview: bool,
    probe: Probe,
    pending: PendingProbe,
    enrollment: EnrollmentProbe,
    action: ActionProbe,
    watch: Option<WatchProbe>,
) -> iced::Result {
    iced::application(
        move || boot(preview, probe, watch),
        move |state: &mut Demo, message| {
            update_with_events(state, message, probe, pending, enrollment, action)
        },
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
