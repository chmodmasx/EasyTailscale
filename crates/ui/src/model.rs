//! Presentation state. Normal mode accepts only a redacted daemon report.
use crate::enrollment_observation::EnrollmentObservation;
use crate::ipn_runtime::Runtime;
use crate::local_action::ActionView;
use crate::observation_schedule::{WatchExit, WatchId};
use crate::pending::PendingView;
use crate::{ActionReport, LocalAction, PendingReport, StatusReport};
use easy_tailscale_core::BackendState;
use iced::{theme::Mode, widget::qr_code};
use std::time::Instant;

pub const SAMPLE: &str = "https://example.invalid/easy-tailscale-smoke";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeChoice {
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Devices,
    Enrollment,
    Diagnostics,
    Transfers,
}

#[derive(Clone, Debug)]
pub enum Message {
    Theme(ThemeChoice),
    SystemTheme(Mode),
    Navigate(Page),
    FocusStep(bool),
    FocusActivate,
    FocusClear,
    Connected(bool),
    Refresh,
    AutoRefresh,
    RefreshClockEnded,
    IpnSignal(WatchId),
    IpnFinished(WatchId, WatchExit),
    StatusRead(StatusReport),
    RequestPending,
    PendingRead(u64, PendingReport, Instant),
    EnrollmentObserved(u64, EnrollmentObservation),
    PendingExpired(u64),
    PendingTimerEnded,
    ProposeLocalAction,
    ConfirmLocalAction,
    CancelLocalAction,
    LocalActionFinished(ActionReport),
}

pub struct Demo {
    pub preview: bool,
    pub choice: ThemeChoice,
    pub sidebar_focus: crate::sidebar_focus::Focus,
    pub system_dark: bool,
    pub page: Page,
    pub connected: bool,
    pub data: qr_code::Data,
    pub report: Option<StatusReport>,
    pub reading: bool,
    pub auto_reading: bool,
    pub pending: PendingView,
    pub action: ActionView,
    pub ipn: Option<Runtime>,
}

impl Demo {
    pub fn new(preview: bool) -> Self {
        if !preview {
            let mut state = Self::with_choice(ThemeChoice::System, Page::Devices);
            state.preview = false;
            state.connected = false;
            return state;
        }
        let choice = match std::env::var("EASYTAILSCALE_SMOKE_THEME").as_deref() {
            Ok("light") => ThemeChoice::Light,
            Ok("dark") => ThemeChoice::Dark,
            _ => ThemeChoice::System,
        };
        Self::with_choice(
            choice,
            if std::env::var("EASYTAILSCALE_SMOKE_PAGE").as_deref() == Ok("qr") {
                Page::Enrollment
            } else {
                Page::Devices
            },
        )
    }

    fn with_choice(choice: ThemeChoice, page: Page) -> Self {
        Self {
            preview: true,
            choice,
            sidebar_focus: crate::sidebar_focus::Focus::default(),
            system_dark: false,
            page,
            connected: true,
            report: None,
            reading: false,
            auto_reading: false,
            pending: PendingView::default(),
            action: ActionView::default(),
            ipn: None,
            data: qr_code::Data::new(SAMPLE).expect("fixed synthetic QR"),
        }
    }

    pub fn dark(&self) -> bool {
        match self.choice {
            ThemeChoice::System => self.system_dark,
            ThemeChoice::Light => false,
            ThemeChoice::Dark => true,
        }
    }

    fn can_begin_read(&self) -> bool {
        !self.preview
            && !self.reading
            && !self.pending.busy()
            && !self.action.busy()
            && matches!(
                self.page,
                Page::Devices | Page::Diagnostics | Page::Transfers
            )
    }

    pub fn begin_read(&mut self) -> bool {
        if !self.can_begin_read() {
            return false;
        }
        self.action.clear();
        self.report = None;
        self.reading = true;
        self.auto_reading = false;
        true
    }

    pub fn can_event_read(&self) -> bool {
        match self.page {
            Page::Devices | Page::Diagnostics | Page::Transfers => {
                self.can_begin_read() && !self.action.confirming()
            }
            Page::Enrollment => {
                !self.preview
                    && !self.reading
                    && !self.pending.busy()
                    && !self.action.busy()
                    && !self.action.confirming()
                    && self.pending.data().is_some()
            }
        }
    }

    pub fn begin_auto_read(&mut self) -> bool {
        if !self.can_begin_read() || self.action.confirming() {
            return false;
        }
        // Keep the previous observation visible until the bounded read
        // completes. Mutations and pending requests remain serialized.
        self.reading = true;
        self.auto_reading = true;
        true
    }

    pub fn begin_enrollment_observation(&mut self) -> Option<u64> {
        if self.preview
            || self.page != Page::Enrollment
            || self.reading
            || self.action.busy()
            || self.action.confirming()
        {
            return None;
        }
        self.pending.begin_observation()
    }

    fn enrollment_observed(&mut self, id: u64, observation: EnrollmentObservation) {
        if !self.pending.finish_observation(id) || self.preview || self.page != Page::Enrollment {
            return;
        }
        let EnrollmentObservation::Changed(report) = observation else {
            return;
        };
        // This describes the current daemon, not proof that this particular
        // QR or profile was authorized. A different/missing URL also hides it.
        self.pending.clear();
        self.action.clear();
        self.report = Some(report);
        self.page = Page::Devices;
    }

    pub fn can_request_pending(&self) -> bool {
        !self.preview
            && self.page == Page::Devices
            && !self.reading
            && !self.pending.busy()
            && !self.action.busy()
            && !self.action.confirming()
            && matches!(&self.report, Some(Ok(report)) if report.state == BackendState::NeedsLogin)
    }

    pub fn local_action_state(&self) -> Option<BackendState> {
        if self.preview
            || self.reading
            || self.pending.busy()
            || self.action.busy()
            || self.page != Page::Devices
        {
            return None;
        }
        self.report
            .as_ref()?
            .as_ref()
            .ok()
            .map(|report| report.state)
    }

    pub fn begin_local_action(&mut self) -> Option<(LocalAction, BackendState)> {
        let state = self.local_action_state()?;
        let action = self.action.confirm(state)?;
        self.report = None;
        Some((action, state))
    }

    /// Only an acknowledged, explicitly confirmed sign-in may open the QR
    /// page automatically. Normal status reads never request a challenge.
    pub fn should_open_pending(&self, report: &ActionReport) -> bool {
        !self.preview
            && self.page == Page::Devices
            && self.action.signing_in()
            && report.request.is_ok()
            && matches!(&report.observation, Ok(status) if status.state == BackendState::NeedsLogin)
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Theme(choice) => self.choice = choice,
            Message::FocusStep(backward) => self.sidebar_focus.step(self.preview, backward),
            Message::FocusClear => self.sidebar_focus.clear(),
            Message::FocusActivate => {}
            Message::SystemTheme(mode) => {
                self.system_dark = matches!(mode, Mode::Dark);
            }
            Message::Navigate(page)
                if (self.preview && page != Page::Transfers)
                    || (!self.preview
                        && matches!(page, Page::Devices | Page::Diagnostics | Page::Transfers)
                        && !self.action.busy()) =>
            {
                if !self.preview {
                    self.pending.clear();
                    self.action.clear();
                }
                self.page = page;
            }
            Message::Connected(value) if self.preview => self.connected = value,
            Message::StatusRead(report) if self.reading && !self.preview => {
                if self.auto_reading {
                    let previous = self.report.as_ref().map(|report| {
                        report
                            .as_ref()
                            .map(|status| status.state)
                            .map_err(|error| *error)
                    });
                    let current = report
                        .as_ref()
                        .map(|status| status.state)
                        .map_err(|error| *error);
                    if previous != Some(current) {
                        // An external state change supersedes the old action
                        // result, but an unchanged state preserves its feedback.
                        self.action.clear();
                    }
                }
                self.report = Some(report);
                self.reading = false;
                self.auto_reading = false;
            }
            Message::PendingRead(id, report, deadline) => self.pending.read(id, report, deadline),
            Message::PendingExpired(id) => self.pending.expire(id),
            Message::EnrollmentObserved(id, report) => self.enrollment_observed(id, report),
            Message::ProposeLocalAction => {
                if let Some(state) = self.local_action_state() {
                    self.action.propose(state);
                }
            }
            Message::CancelLocalAction => self.action.clear(),
            Message::LocalActionFinished(report) if !self.preview => {
                if self.action.complete(report.request) {
                    self.report = Some(report.observation);
                }
            }
            Message::RequestPending
            | Message::PendingTimerEnded
            | Message::ConfirmLocalAction
            | Message::LocalActionFinished(_) => {}
            Message::Navigate(_)
            | Message::Connected(_)
            | Message::Refresh
            | Message::AutoRefresh
            | Message::RefreshClockEnded
            | Message::IpnSignal(_)
            | Message::IpnFinished(..)
            | Message::StatusRead(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DaemonReport, DeviceList, DeviceRow, Presence};
    use easy_tailscale_core::{BackendError, BackendState, Health};

    fn running_report() -> DaemonReport {
        DaemonReport {
            state: BackendState::Running,
            health: Health::Unknown,
            observed_at: 1,
            devices: Ok(Some(DeviceList {
                local: DeviceRow {
                    name: "Synthetic local".into(),
                    presence: Presence::Unknown,
                },
                peers: Vec::new(),
            })),
        }
    }

    #[test]
    fn normal_launch_does_not_invent_connection_or_allow_demo_actions() {
        let mut state = Demo::new(false);
        assert!(!state.preview);
        assert!(!state.connected);
        assert_eq!(state.page, Page::Devices);
        state.update(Message::Connected(true));
        state.update(Message::Navigate(Page::Enrollment));
        assert!(!state.connected);
        assert_eq!(state.page, Page::Devices);
    }

    #[test]
    fn normal_read_is_serialized_and_failure_clears_old_status() {
        let mut state = Demo::new(false);
        assert!(state.begin_read());
        assert!(!state.begin_read());
        state.update(Message::StatusRead(Ok(running_report())));
        assert!(!state.reading);
        assert_eq!(state.report, Some(Ok(running_report())));
        assert!(
            state
                .report
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap()
                .visible_devices()
                .is_some()
        );
        assert!(state.begin_read());
        assert!(state.report.is_none());
        state.update(Message::StatusRead(Err(BackendError::Unavailable)));
        assert_eq!(state.report, Some(Err(BackendError::Unavailable)));
    }

    #[test]
    fn preview_never_starts_or_accepts_real_status() {
        let mut state = Demo::with_choice(ThemeChoice::System, Page::Devices);
        assert!(!state.begin_read());
        state.update(Message::StatusRead(Err(BackendError::Missing)));
        assert!(state.report.is_none());
    }

    #[test]
    fn normal_action_requires_confirmation_and_serializes_operations() {
        let mut state = Demo::new(false);
        assert!(state.begin_read());
        state.update(Message::StatusRead(Ok(running_report())));
        assert_eq!(state.begin_local_action(), None);
        state.update(Message::ProposeLocalAction);
        state.update(Message::CancelLocalAction);
        assert_eq!(state.begin_local_action(), None);
        state.update(Message::ProposeLocalAction);
        assert_eq!(
            state.begin_local_action(),
            Some((LocalAction::Disable, BackendState::Running))
        );
        assert!(state.report.is_none());
        assert!(!state.begin_read());
        assert!(!state.can_request_pending());
        assert_eq!(state.begin_local_action(), None);

        state.update(Message::LocalActionFinished(ActionReport {
            request: Err(crate::ActionError::WriteUnconfirmed),
            observation: Err(BackendError::Unavailable),
        }));
        assert!(!state.action.busy());
        assert_eq!(state.report, Some(Err(BackendError::Unavailable)));
        assert_eq!(state.begin_local_action(), None);
        assert!(state.begin_read());
    }

    #[test]
    fn refresh_invalidates_confirmation_and_preview_cannot_write() {
        let mut state = Demo::new(false);
        assert!(state.begin_read());
        state.update(Message::StatusRead(Ok(running_report())));
        state.update(Message::ProposeLocalAction);
        assert!(state.begin_read());
        state.update(Message::StatusRead(Ok(running_report())));
        assert_eq!(state.begin_local_action(), None);

        let mut preview = Demo::with_choice(ThemeChoice::System, Page::Devices);
        preview.update(Message::ProposeLocalAction);
        assert_eq!(preview.begin_local_action(), None);
    }

    #[test]
    fn only_confirmed_successful_sign_in_can_open_pending_page() {
        let mut state = Demo::new(false);
        let mut status = running_report();
        status.state = BackendState::NeedsLogin;
        let report = ActionReport {
            request: Ok(()),
            observation: Ok(status.clone()),
        };
        assert!(state.begin_read());
        state.update(Message::StatusRead(Ok(status)));
        assert!(!state.should_open_pending(&report));
        state.update(Message::ProposeLocalAction);
        assert!(!state.should_open_pending(&report));
        assert_eq!(
            state.begin_local_action(),
            Some((LocalAction::SignIn, BackendState::NeedsLogin))
        );
        let denied = ActionReport {
            request: Err(crate::ActionError::AccessUnverified),
            observation: report.observation.clone(),
        };
        assert!(!state.should_open_pending(&denied));
        let running = ActionReport {
            request: Ok(()),
            observation: Ok(running_report()),
        };
        assert!(!state.should_open_pending(&running));
        assert!(state.should_open_pending(&report));
        state.update(Message::LocalActionFinished(report.clone()));
        assert!(state.can_request_pending());
        assert!(!state.should_open_pending(&report));
    }

    #[test]
    fn automatic_read_keeps_observation_but_serializes_all_operations() {
        let mut state = Demo::new(false);
        assert!(state.begin_read());
        state.update(Message::StatusRead(Ok(running_report())));
        assert!(state.begin_auto_read());
        assert!(state.auto_reading);
        assert_eq!(state.report, Some(Ok(running_report())));
        assert!(!state.begin_auto_read());
        assert!(!state.begin_read());
        assert!(!state.can_request_pending());
        state.update(Message::ProposeLocalAction);
        assert!(!state.action.confirming());
        assert_eq!(state.begin_local_action(), None);
        state.update(Message::StatusRead(Err(BackendError::Unavailable)));
        assert!(!state.reading);
        assert!(!state.auto_reading);
        assert_eq!(state.report, Some(Err(BackendError::Unavailable)));
    }

    #[test]
    fn automatic_read_preserves_consent_dialog_and_never_opens_enrollment() {
        let mut state = Demo::new(false);
        assert!(state.begin_read());
        state.update(Message::StatusRead(Ok(running_report())));
        state.update(Message::ProposeLocalAction);
        assert!(!state.begin_auto_read());
        assert!(state.action.confirming());
        state.update(Message::CancelLocalAction);
        assert!(state.begin_auto_read());
        let mut status = running_report();
        status.state = BackendState::NeedsLogin;
        state.update(Message::StatusRead(Ok(status)));
        assert_eq!(state.page, Page::Devices);
        assert!(state.can_request_pending());
        let (tx, _rx) = std::sync::mpsc::channel();
        state.pending.begin(tx).unwrap();
        state.page = Page::Enrollment;
        assert!(!state.begin_auto_read());
    }

    #[test]
    fn automatic_read_retains_action_feedback_until_state_changes() {
        let mut state = Demo::new(false);
        assert!(state.begin_read());
        state.update(Message::StatusRead(Ok(running_report())));
        state.update(Message::ProposeLocalAction);
        assert!(state.begin_local_action().is_some());
        assert!(!state.begin_auto_read());
        state.update(Message::LocalActionFinished(ActionReport {
            request: Err(crate::ActionError::AccessUnverified),
            observation: Ok(running_report()),
        }));
        assert!(state.begin_auto_read());
        state.update(Message::StatusRead(Ok(running_report())));
        assert!(matches!(
            state.action,
            ActionView::Complete(Err(crate::ActionError::AccessUnverified))
        ));
        assert!(state.begin_auto_read());
        let mut stopped = running_report();
        stopped.state = BackendState::Stopped;
        state.update(Message::StatusRead(Ok(stopped)));
        assert!(matches!(state.action, ActionView::Idle));
        assert_eq!(state.local_action_state(), Some(BackendState::Stopped));
    }

    #[test]
    fn automatic_read_is_disabled_in_preview() {
        let mut state = Demo::with_choice(ThemeChoice::System, Page::Devices);
        assert!(!state.begin_auto_read());
        assert!(!state.reading);
    }

    fn visible_enrollment() -> (Demo, u64, std::sync::mpsc::Receiver<()>) {
        let mut state = Demo::new(false);
        let mut status = running_report();
        status.state = BackendState::NeedsLogin;
        assert!(state.begin_read());
        state.update(Message::StatusRead(Ok(status)));
        assert!(state.can_request_pending());
        let (tx, rx) = std::sync::mpsc::channel();
        let id = state.pending.begin(tx).unwrap();
        state.page = Page::Enrollment;
        state.update(Message::PendingRead(
            id,
            Ok(Some(crate::PendingQr::from_verified_url(SAMPLE))),
            Instant::now() + crate::pending::DISPLAY_TIME,
        ));
        assert!(state.pending.data().is_some());
        (state, id, rx)
    }

    #[test]
    fn enrollment_observes_only_an_explicit_visible_code() {
        let mut normal = Demo::new(false);
        assert_eq!(normal.begin_enrollment_observation(), None);
        let mut preview = Demo::with_choice(ThemeChoice::System, Page::Enrollment);
        assert_eq!(preview.begin_enrollment_observation(), None);
        let (mut state, id, _rx) = visible_enrollment();
        assert_eq!(state.begin_enrollment_observation(), Some(id));
        assert_eq!(state.begin_enrollment_observation(), None);
        assert!(!state.begin_read());
        assert!(!state.begin_auto_read());
        assert!(!state.can_request_pending());
        assert_eq!(state.begin_local_action(), None);
        state.update(Message::EnrollmentObserved(
            id,
            EnrollmentObservation::Unchanged,
        ));
        assert_eq!(state.page, Page::Enrollment);
        assert!(state.pending.data().is_some());
        assert_eq!(state.begin_enrollment_observation(), Some(id));
    }

    #[test]
    fn enrollment_returns_to_devices_with_observed_daemon_state() {
        for backend in [
            BackendState::Running,
            BackendState::NeedsMachineAuth,
            BackendState::Starting,
            BackendState::Stopped,
            BackendState::NoState,
            BackendState::Unknown,
        ] {
            let (mut state, id, rx) = visible_enrollment();
            assert_eq!(state.begin_enrollment_observation(), Some(id));
            let mut status = running_report();
            status.state = backend;
            state.update(Message::EnrollmentObserved(
                id,
                EnrollmentObservation::Changed(Ok(status.clone())),
            ));
            assert_eq!(state.page, Page::Devices);
            assert_eq!(state.report, Some(Ok(status)));
            assert!(state.pending.data().is_none());
            assert!(!state.pending.busy());
            assert!(matches!(
                rx.try_recv(),
                Err(std::sync::mpsc::TryRecvError::Disconnected)
            ));
            assert!(state.begin_auto_read());
        }
    }

    #[test]
    fn changed_or_missing_challenge_hides_code_without_starting_another() {
        let (mut state, id, _rx) = visible_enrollment();
        assert_eq!(state.pending.expected_url(), Some(SAMPLE));
        assert_eq!(state.begin_enrollment_observation(), Some(id));
        let mut status = running_report();
        status.state = BackendState::NeedsLogin;
        state.update(Message::EnrollmentObserved(
            id,
            EnrollmentObservation::Changed(Ok(status.clone())),
        ));
        assert_eq!(state.page, Page::Devices);
        assert_eq!(state.report, Some(Ok(status)));
        assert!(state.pending.data().is_none());
        assert!(state.pending.expected_url().is_none());
        assert_eq!(state.begin_enrollment_observation(), None);
        assert!(state.can_request_pending());
    }

    #[test]
    fn enrollment_error_hides_code_and_preserves_actual_error() {
        let (mut state, id, _rx) = visible_enrollment();
        assert_eq!(state.begin_enrollment_observation(), Some(id));
        state.update(Message::EnrollmentObserved(
            id,
            EnrollmentObservation::Changed(Err(BackendError::Unavailable)),
        ));
        assert_eq!(state.page, Page::Devices);
        assert_eq!(state.report, Some(Err(BackendError::Unavailable)));
        assert!(state.pending.data().is_none());
        assert!(state.begin_auto_read());
    }

    #[test]
    fn enrollment_navigation_retains_gate_and_ignores_late_report() {
        let (mut state, id, _rx) = visible_enrollment();
        let original = state.report.clone();
        assert_eq!(state.begin_enrollment_observation(), Some(id));
        state.update(Message::Navigate(Page::Devices));
        assert!(state.pending.data().is_none());
        assert!(state.pending.busy());
        assert!(!state.begin_read());
        assert!(!state.can_request_pending());
        assert_eq!(state.begin_local_action(), None);
        state.update(Message::EnrollmentObserved(
            id,
            EnrollmentObservation::Changed(Ok(running_report())),
        ));
        assert_eq!(state.report, original);
        assert!(!state.pending.busy());
        assert!(state.begin_read());
    }

    #[test]
    fn enrollment_expiry_and_stale_generation_do_not_reopen_or_redirect() {
        let (mut state, first, _rx) = visible_enrollment();
        assert_eq!(state.begin_enrollment_observation(), Some(first));
        state.update(Message::PendingExpired(first));
        assert!(state.pending.data().is_none());
        assert!(state.pending.busy());
        state.update(Message::EnrollmentObserved(
            first,
            EnrollmentObservation::Changed(Ok(running_report())),
        ));
        assert_eq!(state.page, Page::Enrollment);
        assert_eq!(state.begin_enrollment_observation(), None);
        state.update(Message::Navigate(Page::Devices));
        let (tx, _second_rx) = std::sync::mpsc::channel();
        let second = state.pending.begin(tx).unwrap();
        state.page = Page::Enrollment;
        state.update(Message::PendingRead(
            second,
            Ok(Some(crate::PendingQr::from_verified_url(SAMPLE))),
            Instant::now() + crate::pending::DISPLAY_TIME,
        ));
        assert_eq!(state.begin_enrollment_observation(), Some(second));
        state.update(Message::EnrollmentObserved(
            first,
            EnrollmentObservation::Changed(Ok(running_report())),
        ));
        assert_eq!(state.page, Page::Enrollment);
        assert!(state.pending.data().is_some());
        assert!(state.pending.busy());
        state.update(Message::EnrollmentObserved(
            second,
            EnrollmentObservation::Changed(Ok(running_report())),
        ));
        assert_eq!(state.page, Page::Devices);
    }

    #[test]
    fn system_theme_changes_are_followed() {
        let mut state = Demo::with_choice(ThemeChoice::System, Page::Devices);
        state.update(Message::SystemTheme(Mode::Dark));
        assert!(state.dark());
        state.update(Message::SystemTheme(Mode::Light));
        assert!(!state.dark());
    }

    #[test]
    fn explicit_theme_overrides_system_until_reset() {
        let mut state = Demo::with_choice(ThemeChoice::Light, Page::Devices);
        state.update(Message::SystemTheme(Mode::Dark));
        assert!(!state.dark());
        state.update(Message::Theme(ThemeChoice::System));
        assert!(state.dark());
    }

    #[test]
    fn navigation_and_theme_do_not_change_connection() {
        let mut state = Demo::with_choice(ThemeChoice::System, Page::Devices);
        state.update(Message::Connected(false));
        state.update(Message::Navigate(Page::Enrollment));
        state.update(Message::Theme(ThemeChoice::Dark));
        assert_eq!(state.page, Page::Enrollment);
        assert!(!state.connected);
    }
}
