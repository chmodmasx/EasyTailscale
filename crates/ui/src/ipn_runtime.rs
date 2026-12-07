//! Experimental IPN worker ownership and bounded invalidation delivery.
//! No dependency on a concrete daemon adapter or private event data.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Instant;

use easy_tailscale_core::BackendError;
use iced::Task;

use crate::model::Message;
use crate::observation_schedule::{DeviceRead, ObservationSchedule, WatchExit, WatchId};

pub type WatchProbe =
    fn(&mut dyn FnMut() -> bool, &mut dyn FnMut() -> Result<(), BackendError>) -> WatchExit;

#[derive(Default)]
struct Wake(AtomicBool);

impl Wake {
    fn notify(&self, send: impl FnOnce() -> Result<(), BackendError>) -> Result<(), BackendError> {
        if self.0.swap(true, Ordering::AcqRel) {
            return Ok(());
        }
        send()
    }

    fn acknowledge(&self) {
        self.0.store(false, Ordering::Release);
    }
}

struct Worker {
    id: WatchId,
    cancel: Arc<AtomicBool>,
    wake: Arc<Wake>,
    thread: Option<JoinHandle<()>>,
    ready: bool,
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub(crate) struct Runtime {
    schedule: ObservationSchedule,
    probe: WatchProbe,
    worker: Option<Worker>,
}

impl Runtime {
    pub fn new(probe: WatchProbe) -> Self {
        Self {
            schedule: ObservationSchedule::new(Instant::now()),
            probe,
            worker: None,
        }
    }

    pub fn start(&mut self) -> Task<Message> {
        if self.worker.is_some() {
            return Task::none();
        }
        let Some(id) = self.schedule.begin_watch(Instant::now()) else {
            return Task::none();
        };
        let (mut tx, rx) = iced::futures::channel::mpsc::channel::<()>(1);
        let (done_tx, done_rx) = iced::futures::channel::oneshot::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let wake = Arc::new(Wake::default());
        let worker_cancel = Arc::clone(&cancel);
        let worker_wake = Arc::clone(&wake);
        let probe = self.probe;
        let thread = std::thread::Builder::new()
            .name("ipn-observer".into())
            .spawn(move || {
                let exit = probe(&mut || worker_cancel.load(Ordering::Acquire), &mut || {
                    worker_wake.notify(|| tx.try_send(()).map_err(|_| BackendError::Cancelled))
                });
                drop(tx);
                let _ = done_tx.send(exit);
            });
        let Ok(thread) = thread else {
            self.schedule
                .finish_watch(id, WatchExit::Retryable, Instant::now());
            return Task::none();
        };
        self.worker = Some(Worker {
            id,
            cancel,
            wake,
            thread: Some(thread),
            ready: false,
        });
        Task::batch([
            Task::run(rx, move |()| Message::IpnSignal(id)),
            Task::perform(
                async move { done_rx.await.unwrap_or(WatchExit::Unconfirmed) },
                move |exit| Message::IpnFinished(id, exit),
            ),
        ])
    }

    pub fn signal(&mut self, id: WatchId) {
        if let Some(worker) = self.worker.as_mut().filter(|worker| worker.id == id) {
            // A notification arriving before this acknowledgement is covered
            // by the dirty bit; one arriving after it sends a new wake.
            worker.wake.acknowledge();
            if self.schedule.signal(id) && !worker.ready {
                worker.ready = true;
                eprintln!("IPN_DESKTOP: watch-ready");
            }
        }
    }

    pub fn finished(&mut self, id: WatchId, exit: WatchExit) {
        if !self.worker.as_ref().is_some_and(|worker| worker.id == id) {
            return;
        }
        // The worker owner joins before releasing the scheduling gate.
        self.worker = None;
        if self.schedule.finish_watch(id, exit, Instant::now()) {
            eprintln!("IPN_DESKTOP: watch-ended");
        }
    }

    pub fn note_safety_tick(&mut self) {
        self.schedule.note_safety_tick(Instant::now());
    }

    pub fn take_device_read(&mut self, allowed: bool) -> Option<DeviceRead> {
        self.schedule.take_device_read(Instant::now(), allowed)
    }

    pub fn finish_device_read(&mut self, failed: bool) {
        if self.schedule.finish_device_read(Instant::now(), failed) {
            if failed {
                eprintln!("IPN_DESKTOP: safety-unavailable");
            } else {
                eprintln!("IPN_DESKTOP: safety-completed");
            }
        }
    }

    pub fn take_refresh(&mut self, allowed: bool) -> bool {
        self.schedule.take_refresh(Instant::now(), allowed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn wake_is_bounded_until_ui_acknowledges() {
        let wake = Wake::default();
        let sent = Cell::new(0);
        for _ in 0..10_000 {
            wake.notify(|| {
                sent.set(sent.get() + 1);
                Ok(())
            })
            .unwrap();
        }
        assert_eq!(sent.get(), 1);
        wake.acknowledge();
        wake.notify(|| {
            sent.set(sent.get() + 1);
            Ok(())
        })
        .unwrap();
        assert_eq!(sent.get(), 2);
    }

    #[test]
    fn dropped_receiver_reports_cancellation() {
        let wake = Wake::default();
        assert_eq!(
            wake.notify(|| Err(BackendError::Cancelled)),
            Err(BackendError::Cancelled)
        );
    }
}
