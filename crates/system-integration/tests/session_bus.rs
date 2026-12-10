#![cfg(feature = "session-dbus")]

use easy_tailscale_notifications::Notice;
use easy_tailscale_system_integration::{
    TrayAvailability,
    session::{Delivery, discover_tray, notify},
};
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};
use zbus::{connection::Builder, zvariant::OwnedValue};

struct Notifications(Arc<AtomicUsize>);

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Notifications {
    #[allow(clippy::too_many_arguments)]
    fn notify(
        &self,
        app_name: &str,
        replaces_id: u32,
        app_icon: &str,
        summary: &str,
        body: &str,
        actions: Vec<String>,
        hints: HashMap<String, OwnedValue>,
        expire_timeout: i32,
    ) -> u32 {
        if app_name == "EasyTailscale"
            && replaces_id == 0
            && app_icon.is_empty()
            && summary == "EasyTailscale"
            && body == Notice::DaemonRunning.body()
            && actions.is_empty()
            && hints.is_empty()
            && expire_timeout == -1
        {
            self.0.fetch_add(1, Ordering::SeqCst);
            42
        } else {
            0
        }
    }
}

struct Watcher(Arc<AtomicBool>);

#[zbus::interface(name = "org.kde.StatusNotifierWatcher")]
impl Watcher {
    #[zbus(property, name = "IsStatusNotifierHostRegistered")]
    fn host_registered(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

// Never invoke against a developer's real session bus.
#[test]
#[ignore = "requires an explicitly isolated dbus-run-session"]
fn private_bus_transport() {
    assert_eq!(
        std::env::var("EASYTAILSCALE_TEST_PRIVATE_BUS").as_deref(),
        Ok("1")
    );
    async_io::block_on(async {
        assert_eq!(notify(Notice::DaemonRunning).await, Delivery::Unavailable);
        assert_eq!(discover_tray().await, TrayAvailability::Unavailable);

        let calls = Arc::new(AtomicUsize::new(0));
        let registered = Arc::new(AtomicBool::new(false));
        let _server = Builder::session()
            .unwrap()
            .name("org.freedesktop.Notifications")
            .unwrap()
            .name("org.kde.StatusNotifierWatcher")
            .unwrap()
            .serve_at(
                "/org/freedesktop/Notifications",
                Notifications(calls.clone()),
            )
            .unwrap()
            .serve_at("/StatusNotifierWatcher", Watcher(registered.clone()))
            .unwrap()
            .build()
            .await
            .unwrap();

        assert_eq!(notify(Notice::DaemonRunning).await, Delivery::Accepted);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(discover_tray().await, TrayAvailability::Unavailable);
        registered.store(true, Ordering::SeqCst);
        assert_eq!(discover_tray().await, TrayAvailability::RegisteredHost);
        registered.store(false, Ordering::SeqCst);
        assert_eq!(discover_tray().await, TrayAvailability::Unavailable);
    });
}
