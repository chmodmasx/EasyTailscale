//! A KDE-compatible StatusNotifierItem candidate. Owns a dedicated session
//! connection and reports activation; never controls the daemon or UI.

use crate::session::{WATCHER, bounded, owner};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use zbus::{Connection, Proxy, connection::Builder};

const PATH: &str = "/StatusNotifierItem";
const WATCHER_PATH: &str = "/StatusNotifierWatcher";

struct Item(Arc<AtomicBool>);

#[zbus::interface(name = "org.kde.StatusNotifierItem")]
impl Item {
    #[zbus(property)]
    fn category(&self) -> &str {
        "ApplicationStatus"
    }

    #[zbus(property)]
    fn id(&self) -> &str {
        "easy-tailscale"
    }

    #[zbus(property)]
    fn title(&self) -> &str {
        "EasyTailscale"
    }

    #[zbus(property)]
    fn status(&self) -> &str {
        "Active"
    }

    #[zbus(property)]
    fn icon_name(&self) -> &str {
        "network-vpn"
    }

    #[zbus(property)]
    fn window_id(&self) -> u32 {
        0
    }

    #[zbus(property)]
    fn item_is_menu(&self) -> bool {
        false
    }

    fn activate(&self, _x: i32, _y: i32) {
        self.0.store(true, Ordering::Release);
    }

    fn secondary_activate(&self, _x: i32, _y: i32) {}

    fn context_menu(&self, _x: i32, _y: i32) {}

    fn scroll(&self, _delta: i32, _orientation: &str) {}
}

pub struct TrayItem {
    connection: Connection,
    watcher: String,
    unique_name: String,
    activation: Arc<AtomicBool>,
}

impl TrayItem {
    /// Register only with a currently owned watcher and a registered host.
    /// Require the watcher to list the item before reporting success.
    pub async fn register() -> Option<Self> {
        bounded(async { Self::register_once().await.ok().flatten() }, None).await
    }

    async fn register_once() -> zbus::Result<Option<Self>> {
        let activation = Arc::new(AtomicBool::new(false));
        let connection = Builder::session()?
            .serve_at(PATH, Item(activation.clone()))?
            .build()
            .await?;
        let Some(watcher) = owner(&connection, WATCHER).await? else {
            return Ok(None);
        };
        let Some(unique_name) = connection.unique_name().map(ToString::to_string) else {
            return Ok(None);
        };
        let proxy = Proxy::new(&connection, watcher.as_str(), WATCHER_PATH, WATCHER).await?;
        if !proxy
            .get_property::<bool>("IsStatusNotifierHostRegistered")
            .await?
        {
            return Ok(None);
        }
        // The KDE watcher accepts a service name and uses /StatusNotifierItem.
        let _: () = proxy
            .call("RegisterStatusNotifierItem", &(unique_name.as_str(),))
            .await?;
        drop(proxy);
        let item = Self {
            connection,
            watcher,
            unique_name,
            activation,
        };
        if item.check_once().await? {
            Ok(Some(item))
        } else {
            Ok(None)
        }
    }

    /// Recheck the original owner, host property and exact registration.
    /// A fresh proxy avoids relying on stale cached properties.
    pub async fn is_registered(&self) -> bool {
        bounded(async { self.check_once().await.unwrap_or(false) }, false).await
    }

    async fn check_once(&self) -> zbus::Result<bool> {
        if owner(&self.connection, WATCHER).await?.as_deref() != Some(self.watcher.as_str()) {
            return Ok(false);
        }
        let proxy = Proxy::new(
            &self.connection,
            self.watcher.as_str(),
            WATCHER_PATH,
            WATCHER,
        )
        .await?;
        let host: bool = proxy.get_property("IsStatusNotifierHostRegistered").await?;
        let items: Vec<String> = proxy.get_property("RegisteredStatusNotifierItems").await?;
        let kde_id = format!("{}{}", self.unique_name, PATH);
        let gnome_id = format!("{}@{}", self.unique_name, PATH);
        Ok(host
            && items
                .iter()
                .any(|item| item == &kde_id || item == &gnome_id || item == &self.unique_name))
    }

    /// One bounded, non-overlapping sample, paced without a GUI timer.
    pub async fn next_sample(&self) -> (bool, bool) {
        async_io::Timer::after(std::time::Duration::from_secs(1)).await;
        let registered = self.is_registered().await;
        let activated = self.take_activation();
        (registered, activated)
    }

    pub fn bus_name(&self) -> &str {
        &self.unique_name
    }

    /// Coalesce activation into one window request, never a VPN action.
    pub fn take_activation(&self) -> bool {
        self.activation.swap(false, Ordering::AcqRel)
    }

    /// Closing the dedicated connection removes the exported item.
    pub async fn close(self) -> bool {
        bounded(async { self.connection.close().await.is_ok() }, false).await
    }
}
