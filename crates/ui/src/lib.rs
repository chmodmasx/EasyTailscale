//! Native Iced presentation; no daemon or privileged operations.

#[cfg(feature = "desktop")]
mod desktop;
#[cfg(feature = "desktop")]
mod model;
#[cfg(feature = "desktop")]
mod views;

#[cfg(feature = "desktop")]
pub use desktop::run;
