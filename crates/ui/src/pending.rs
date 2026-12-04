//! Presentation-only lifecycle for an explicitly requested pending QR.

use std::fmt;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use easy_tailscale_core::BackendError;
use iced::widget::qr_code;

pub(crate) const DISPLAY_TIME: Duration = Duration::from_secs(45);

/// Transported only within an explicitly requested QR lifecycle. Debug is redacted.
#[derive(Clone)]
pub struct PendingQr(String);

impl PendingQr {
    pub fn from_verified_url(url: &str) -> Self {
        Self(url.into())
    }
}

impl fmt::Debug for PendingQr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PendingQr([redacted])")
    }
}

pub type PendingReport = Result<Option<PendingQr>, BackendError>;

/// A short retry window is used only after explicit sign-in consent, not
/// on startup or ordinary status refresh. Cancel stops further reads.
pub(crate) fn read_requested_pending(
    mut probe: impl FnMut() -> PendingReport,
    cancel: &Receiver<()>,
    wait_for_challenge: bool,
) -> PendingReport {
    let attempts = if wait_for_challenge { 5 } else { 1 };
    for index in 0..attempts {
        let report = probe();
        if !matches!(&report, Ok(None)) || index + 1 == attempts {
            return report;
        }
        if !matches!(
            cancel.recv_timeout(Duration::from_millis(300)),
            Err(RecvTimeoutError::Timeout)
        ) {
            return Ok(None);
        }
    }
    Ok(None)
}

pub(crate) enum Display {
    Idle,
    Reading,
    NoneAvailable,
    Failed(BackendError),
    Visible(qr_code::Data, Instant, PendingQr),
    Expired,
}

pub(crate) struct PendingView {
    next: u64,
    active: Option<u64>,
    reading: Option<u64>,
    observing: Option<u64>,
    cancel_timer: Option<Sender<()>>,
    pub display: Display,
}

impl Default for PendingView {
    fn default() -> Self {
        Self {
            next: 0,
            active: None,
            reading: None,
            observing: None,
            cancel_timer: None,
            display: Display::Idle,
        }
    }
}

impl PendingView {
    pub fn busy(&self) -> bool {
        self.reading.is_some() || self.observing.is_some()
    }

    /// Observe only an explicitly displayed, unexpired challenge. The gate
    /// remains held until the worker returns, even after navigation or expiry.
    pub fn begin_observation(&mut self) -> Option<u64> {
        if self.busy() || self.data().is_none() {
            return None;
        }
        let id = self.active?;
        self.observing = Some(id);
        Some(id)
    }

    pub fn finish_observation(&mut self, id: u64) -> bool {
        if self.observing != Some(id) {
            return false;
        }
        self.observing = None;
        self.active == Some(id) && self.data().is_some()
    }

    pub fn begin(&mut self, cancel_timer: Sender<()>) -> Option<u64> {
        if self.busy() {
            return None;
        }
        self.clear();
        self.next = self.next.checked_add(1)?;
        self.active = Some(self.next);
        self.reading = Some(self.next);
        self.cancel_timer = Some(cancel_timer);
        self.display = Display::Reading;
        Some(self.next)
    }

    pub fn clear(&mut self) {
        self.active = None;
        self.cancel_timer = None;
        self.display = Display::Idle;
        // Keep in-flight lookup and observation gates until actual completion.
    }

    pub fn read(&mut self, id: u64, report: PendingReport, deadline: Instant) {
        if self.reading != Some(id) {
            return;
        }
        self.reading = None;
        if self.active != Some(id) {
            return;
        }
        self.display = match report {
            Ok(Some(payload)) if Instant::now() < deadline => {
                match qr_code::Data::new(&payload.0) {
                    Ok(data) => Display::Visible(data, deadline, payload),
                    Err(_) => Display::Failed(BackendError::MalformedResponse),
                }
            }
            Ok(Some(_)) => Display::Expired,
            Ok(None) => Display::NoneAvailable,
            Err(error) => Display::Failed(error),
        };
        if !matches!(self.display, Display::Visible(..)) {
            self.cancel_timer = None;
        }
    }

    pub fn expire(&mut self, id: u64) {
        if self.active == Some(id) {
            self.active = None;
            self.cancel_timer = None;
            self.display = Display::Expired;
        }
    }

    /// Borrow only while the explicitly displayed challenge is still visible.
    pub(crate) fn expected_url(&self) -> Option<&str> {
        match &self.display {
            Display::Visible(_, deadline, payload) if Instant::now() < *deadline => {
                Some(payload.0.as_str())
            }
            _ => None,
        }
    }

    pub fn data(&self) -> Option<&qr_code::Data> {
        match &self.display {
            Display::Visible(data, deadline, _) if Instant::now() < *deadline => Some(data),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start(view: &mut PendingView) -> u64 {
        let (tx, _rx) = std::sync::mpsc::channel();
        view.begin(tx).unwrap()
    }

    fn payload() -> PendingReport {
        Ok(Some(PendingQr::from_verified_url(
            "https://example.invalid/synthetic",
        )))
    }

    #[test]
    fn manual_lookup_does_not_retry_and_cancel_stops_sign_in_lookup() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut reads = 0;
        let result = read_requested_pending(
            || {
                reads += 1;
                Ok(None)
            },
            &rx,
            false,
        );
        assert!(matches!(result, Ok(None)));
        assert_eq!(reads, 1);
        drop(tx);
        let result = read_requested_pending(
            || {
                reads += 1;
                Ok(None)
            },
            &rx,
            true,
        );
        assert!(matches!(result, Ok(None)));
        assert_eq!(reads, 2);
    }

    #[test]
    fn provider_error_is_not_retried() {
        let (_tx, rx) = std::sync::mpsc::channel();
        let mut reads = 0;
        let result = read_requested_pending(
            || {
                reads += 1;
                Err(BackendError::Unsupported)
            },
            &rx,
            true,
        );
        assert!(matches!(result, Err(BackendError::Unsupported)));
        assert_eq!(reads, 1);
    }

    #[test]
    fn closed_view_cannot_accept_late_read() {
        let mut view = PendingView::default();
        let id = start(&mut view);
        view.clear();
        assert!(view.busy());
        view.read(id, payload(), Instant::now() + DISPLAY_TIME);
        assert!(!view.busy());
        assert!(view.data().is_none());
    }

    #[test]
    fn expiry_and_stale_timers_do_not_expose_old_qr() {
        let mut view = PendingView::default();
        let first = start(&mut view);
        view.read(first, payload(), Instant::now() + DISPLAY_TIME);
        assert!(view.data().is_some());
        view.expire(first);
        assert!(view.data().is_none());
        let second = start(&mut view);
        view.read(second, payload(), Instant::now() + DISPLAY_TIME);
        view.expire(first);
        assert!(view.data().is_some());
        view.expire(second);
        assert!(view.data().is_none());
    }

    #[test]
    fn expired_result_never_renders_and_debug_is_redacted() {
        let mut view = PendingView::default();
        let id = start(&mut view);
        assert!(!format!("{:?}", payload()).contains("synthetic"));
        view.read(id, payload(), Instant::now());
        assert!(view.data().is_none());
    }
}
