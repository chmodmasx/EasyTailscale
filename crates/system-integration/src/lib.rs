//! Desktop integration contracts, independent of Iced and D-Bus.

#[cfg(feature = "session-dbus")]
pub mod file_picker;
#[cfg(feature = "session-dbus")]
pub mod session;
#[cfg(feature = "session-dbus")]
pub mod tray;

/// A watcher name alone is insufficient: a registered host must be present.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayAvailability {
    Unknown,
    Unavailable,
    RegisteredHost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseDecision {
    Exit,
    Hide,
}

/// Never make the application inaccessible if no tray host is available.
/// Explicit Quit always exits the UI and never changes the VPN service.
pub fn close_decision(
    keep_in_tray: bool,
    availability: TrayAvailability,
    item_registered: bool,
    explicit_quit: bool,
) -> CloseDecision {
    if keep_in_tray
        && availability == TrayAvailability::RegisteredHost
        && item_registered
        && !explicit_quit
    {
        CloseDecision::Hide
    } else {
        CloseDecision::Exit
    }
}

/// If the host disappears while hidden, the window must be restored.
/// A real transport must deliver host loss and registration failure.
pub fn must_restore_window(
    hidden: bool,
    availability: TrayAvailability,
    item_registered: bool,
) -> bool {
    hidden && (availability != TrayAvailability::RegisteredHost || !item_registered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_confirmed_registration_can_hide() {
        for availability in [
            TrayAvailability::Unknown,
            TrayAvailability::Unavailable,
            TrayAvailability::RegisteredHost,
        ] {
            for registered in [false, true] {
                let expected = if availability == TrayAvailability::RegisteredHost && registered {
                    CloseDecision::Hide
                } else {
                    CloseDecision::Exit
                };
                assert_eq!(
                    close_decision(true, availability, registered, false),
                    expected
                );
                assert_eq!(
                    close_decision(false, availability, registered, false),
                    CloseDecision::Exit
                );
                assert_eq!(
                    close_decision(true, availability, registered, true),
                    CloseDecision::Exit
                );
            }
        }
    }

    #[test]
    fn host_loss_restores_only_hidden_window() {
        assert!(must_restore_window(true, TrayAvailability::Unknown, true));
        assert!(must_restore_window(
            true,
            TrayAvailability::RegisteredHost,
            false
        ));
        assert!(!must_restore_window(
            true,
            TrayAvailability::RegisteredHost,
            true
        ));
        assert!(!must_restore_window(
            false,
            TrayAvailability::Unavailable,
            false
        ));
    }
}
