#![cfg(feature = "session-dbus")]

use easy_tailscale_notifications::Notice;
use easy_tailscale_system_integration::{
    TrayAvailability,
    session::{Delivery, discover_tray, notify},
};

#[test]
#[ignore = "requires a disposable hosted CI desktop and private session bus"]
fn native_server_accepts_notice() {
    assert_eq!(
        std::env::var("EASYTAILSCALE_TEST_NATIVE_NOTIFICATION").as_deref(),
        Ok("1")
    );
    assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
    assert_eq!(
        std::env::var("RUNNER_ENVIRONMENT").as_deref(),
        Ok("github-hosted")
    );
    async_io::block_on(async {
        if std::env::var("EASYTAILSCALE_TEST_NO_TRAY").as_deref() == Ok("1") {
            assert_eq!(discover_tray().await, TrayAvailability::Unavailable);
        }
        // Synthetic typed notice. No daemon call or real observation is made.
        assert_eq!(notify(Notice::DaemonStopped).await, Delivery::Accepted);
    });
    println!("Native notification service accepted the actual Rust transport: PASS");
}
