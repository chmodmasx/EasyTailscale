//! Local daemon adapter. Explicit local intent is separate from profile control.

#[cfg(all(feature = "cli", target_os = "linux"))]
mod command;
#[cfg(all(feature = "cli", target_os = "linux"))]
mod status;

#[cfg(all(feature = "cli", target_os = "linux"))]
pub use status::{CliStatus, decode_status};

#[cfg(all(feature = "cli", target_os = "linux"))]
mod version;
#[cfg(all(feature = "cli", target_os = "linux"))]
pub use version::{Release, VersionReport};

#[cfg(all(feature = "cli", target_os = "linux"))]
mod inventory;
#[cfg(all(feature = "cli", target_os = "linux"))]
pub use inventory::{
    ObservedDevice, ObservedNetwork, ReportedPresence, decode_inventory, decode_taildrop_candidates,
};

#[cfg(all(feature = "cli", target_os = "linux"))]
mod observation;
#[cfg(all(feature = "cli", target_os = "linux"))]
pub use observation::{ReadObservation, decode_enrollment_observation, decode_observation};

#[cfg(all(feature = "cli", target_os = "linux"))]
mod enrollment_stream;
#[cfg(all(feature = "cli", target_os = "linux"))]
pub use enrollment_stream::{AuthChallenge, EnrollmentEvent, EnrollmentStream, StreamError};

#[cfg(all(feature = "cli", target_os = "linux"))]
mod process;

#[cfg(all(feature = "cli", target_os = "linux"))]
mod pending_authorization;
#[cfg(all(feature = "cli", target_os = "linux"))]
pub use pending_authorization::decode_pending_authorization;

#[cfg(all(feature = "cli", target_os = "linux"))]
mod local_intent;
#[cfg(all(feature = "cli", target_os = "linux"))]
pub use local_intent::{LocalIntent, LocalIntentError, request_local_intent};

#[cfg(all(feature = "cli", target_os = "linux"))]
mod ipn_watch;
#[cfg(all(feature = "cli", target_os = "linux"))]
pub use ipn_watch::{IpnSignal, IpnWatchEnd, watch_ipn};
