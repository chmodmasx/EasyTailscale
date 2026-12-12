//! Native Iced presentation; no daemon or privileged operations.

#[cfg(feature = "desktop")]
mod desktop;
#[cfg(feature = "desktop")]
mod model;
#[cfg(feature = "desktop")]
mod sidebar_focus;
#[cfg(feature = "desktop")]
mod views;

#[cfg(feature = "desktop")]
pub use desktop::run;
#[cfg(feature = "experimental-tray")]
pub use desktop::{run_experimental_tray, run_settings};

#[cfg(feature = "desktop")]
mod readout;
#[cfg(feature = "desktop")]
pub use readout::{DaemonReport, DeviceList, DeviceRow, Presence, StatusReport};

#[cfg(feature = "desktop")]
mod pending;
#[cfg(feature = "desktop")]
pub use pending::{PendingQr, PendingReport};

#[cfg(feature = "desktop")]
mod local_action;
#[cfg(feature = "desktop")]
pub use local_action::{ActionError, ActionReport, LocalAction};

#[cfg(feature = "desktop")]
mod refresh_clock;

#[cfg(feature = "desktop")]
mod enrollment_observation;

#[cfg(feature = "desktop")]
pub use enrollment_observation::EnrollmentObservation;

/// Toolkit-independent IPN lifecycle and refresh scheduling policy.
pub mod observation_schedule;

#[cfg(feature = "desktop")]
mod ipn_runtime;
#[cfg(feature = "desktop")]
pub use ipn_runtime::WatchProbe;

#[cfg(feature = "experimental-tray")]
mod tray_notifications;

#[cfg(feature = "experimental-tray")]
mod tray_settings;
