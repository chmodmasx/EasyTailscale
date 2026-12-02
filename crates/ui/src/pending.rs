//! Presentation-only lifecycle for an explicitly requested pending QR.

use std::fmt;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use easy_tailscale_core::BackendError;
use iced::widget::qr_code;

pub(crate) const DISPLAY_TIME: Duration = Duration::from_secs(45);

/// Transported only after explicit user request. No secret in Debug output.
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

pub(crate) enum Display {
    Idle,
    Reading,
    NoneAvailable,
    Failed(BackendError),
    Visible(qr_code::Data, Instant),
    Expired,
}

pub(crate) struct PendingView {
    next: u64,
    active: Option<u64>,
    reading: Option<u64>,
    cancel_timer: Option<Sender<()>>,
    pub display: Display,
}

impl Default for PendingView {
    fn default() -> Self {
        Self {
            next: 0,
            active: None,
            reading: None,
            cancel_timer: None,
            display: Display::Idle,
        }
    }
}

impl PendingView {
    pub fn busy(&self) -> bool {
        self.reading.is_some()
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
        // Keep the in-flight read gate until its actual completion.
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
                    Ok(data) => Display::Visible(data, deadline),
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

    pub fn data(&self) -> Option<&qr_code::Data> {
        match &self.display {
            Display::Visible(data, deadline) if Instant::now() < *deadline => Some(data),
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
