//! Optional, bounded, session-bus-only desktop integration.
//! No daemon operations, service activation, or caller-supplied message text.

use crate::TrayAvailability;
use easy_tailscale_notifications::Notice;
use std::{collections::HashMap, future::Future, time::Duration};
use zbus::{Connection, zvariant::Value};

const LIMIT: Duration = Duration::from_secs(3);
const NOTIFICATIONS: &str = "org.freedesktop.Notifications";
pub(crate) const WATCHER: &str = "org.kde.StatusNotifierWatcher";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    Accepted,
    Unavailable,
    Unconfirmed,
}

pub(crate) async fn bounded<T>(work: impl Future<Output = T>, timeout_value: T) -> T {
    futures_lite::future::race(work, async {
        async_io::Timer::after(LIMIT).await;
        timeout_value
    })
    .await
}

// Resolve the unique bus name first: never activate a missing well-known
// service or accidentally send to a replacement owner during this request.
pub(crate) async fn owner(conn: &Connection, name: &str) -> zbus::Result<Option<String>> {
    let bus = zbus::fdo::DBusProxy::new(conn).await?;
    let name = zbus::names::BusName::try_from(name)?;
    if !bus.name_has_owner(name.clone()).await? {
        return Ok(None);
    }
    Ok(Some(bus.get_name_owner(name).await?.to_string()))
}

/// Acknowledged Notify is not proof of visual presentation. Timeout is
/// unconfirmed and must not be automatically retried.
pub async fn notify(notice: Notice) -> Delivery {
    bounded(
        async {
            match notify_once(notice).await {
                Ok(delivery) => delivery,
                Err(_) => Delivery::Unconfirmed,
            }
        },
        Delivery::Unconfirmed,
    )
    .await
}

async fn notify_once(notice: Notice) -> zbus::Result<Delivery> {
    let conn = Connection::session().await?;
    let Some(owner) = owner(&conn, NOTIFICATIONS).await? else {
        return Ok(Delivery::Unavailable);
    };
    let reply = conn
        .call_method(
            Some(owner.as_str()),
            "/org/freedesktop/Notifications",
            Some(NOTIFICATIONS),
            "Notify",
            &(
                "EasyTailscale",
                0_u32,
                "",
                "EasyTailscale",
                notice.body(),
                Vec::<&str>::new(),
                HashMap::<&str, Value<'_>>::new(),
                -1_i32,
            ),
        )
        .await?;
    let id: u32 = reply.body().deserialize()?;
    Ok(if id == 0 {
        Delivery::Unconfirmed
    } else {
        Delivery::Accepted
    })
}

/// Discovery only. This does not register an item or authorize hiding a
/// window. The KDE-compatible watcher convention is used by common hosts.
pub async fn discover_tray() -> TrayAvailability {
    bounded(
        async { discover_once().await.unwrap_or(TrayAvailability::Unknown) },
        TrayAvailability::Unknown,
    )
    .await
}

async fn discover_once() -> zbus::Result<TrayAvailability> {
    let conn = Connection::session().await?;
    let Some(owner) = owner(&conn, WATCHER).await? else {
        return Ok(TrayAvailability::Unavailable);
    };
    let proxy = zbus::Proxy::new(&conn, owner.as_str(), "/StatusNotifierWatcher", WATCHER).await?;
    let registered: bool = proxy.get_property("IsStatusNotifierHostRegistered").await?;
    Ok(if registered {
        TrayAvailability::RegisteredHost
    } else {
        TrayAvailability::Unavailable
    })
}
