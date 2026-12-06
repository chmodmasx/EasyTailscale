//! Translate typed adapter signals into UI invalidations only.

use easy_tailscale_core::BackendError;
use easy_tailscale_tailscale_client::{IpnWatchEnd, watch_ipn};
use easy_tailscale_ui::observation_schedule::WatchExit;

pub fn observe(
    cancelled: &mut dyn FnMut() -> bool,
    notify: &mut dyn FnMut() -> Result<(), BackendError>,
) -> WatchExit {
    match watch_ipn(cancelled, |_| notify()) {
        IpnWatchEnd::Closed => WatchExit::Closed,
        IpnWatchEnd::Failed(BackendError::Unsupported) => WatchExit::Unsupported,
        IpnWatchEnd::Failed(BackendError::Cancelled) => WatchExit::Cancelled,
        IpnWatchEnd::Failed(_) => WatchExit::Retryable,
        IpnWatchEnd::Unconfirmed => WatchExit::Unconfirmed,
    }
}
