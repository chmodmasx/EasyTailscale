//! Explicit native XDG FileChooser request. No file contents or daemon I/O.
use futures_lite::{StreamExt, future};
use std::{
    collections::HashMap,
    ffi::OsString,
    os::unix::ffi::OsStringExt,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};
use zbus::{
    Connection, Proxy,
    proxy::CacheProperties,
    zvariant::{OwnedObjectPath, OwnedValue, Value},
};

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";
const CHOOSER: &str = "org.freedesktop.portal.FileChooser";
const REQUEST: &str = "org.freedesktop.portal.Request";
static NEXT: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    File,
    Directory,
}

// Deliberately no Debug: the selected local path may be private.
pub enum Selection {
    Selected(PathBuf),
    Cancelled,
    Unavailable,
    Invalid,
    Unconfirmed,
}

/// Single explicit request. The parent is intentionally empty until a
/// Wayland foreign-toplevel handle is available. No fake parent or X11.
pub async fn choose(kind: Kind) -> Selection {
    future::race(
        choose_once(kind),
        async {
            async_io::Timer::after(Duration::from_secs(135)).await;
            Selection::Unconfirmed
        },
    )
    .await
}

async fn choose_once(kind: Kind) -> Selection {
    match request(kind).await {
        Ok(selection) => selection,
        Err(_) => Selection::Unconfirmed,
    }
}

async fn request(kind: Kind) -> zbus::Result<Selection> {
    let conn = Connection::session().await?;
    // Explicit user action permits the standard portal's normal D-Bus
    // activation. No backend or desktop configuration is modified.
    let chooser = Proxy::new(&conn, PORTAL, PATH, CHOOSER).await?;
    let version: u32 = chooser.get_property("version").await?;
    if version < 3 {
        return Ok(Selection::Unavailable);
    }
    let Some(owner) = crate::session::owner(&conn, PORTAL).await? else {
        return Ok(Selection::Unavailable);
    };
    let Some(unique) = conn.unique_name() else {
        return Ok(Selection::Unavailable);
    };
    let sender = unique.as_str().trim_start_matches(':').replace('.', "_");
    let token = format!(
        "easy_{}_{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let expected = format!("{PATH}/request/{sender}/{token}");
    let request: Proxy<'_> = zbus::proxy::Builder::new(&conn)
        .destination(owner.as_str())?
        .path(expected.as_str())?
        .interface(REQUEST)?
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    // Subscribe BEFORE OpenFile to capture even an immediate response.
    let mut responses = request.receive_signal("Response").await?;
    let title = match kind {
        Kind::File => "Select a file",
        Kind::Directory => "Select a destination folder",
    };
    let options: HashMap<&str, Value<'_>> = HashMap::from([
        ("handle_token", Value::from(token.as_str())),
        ("multiple", Value::from(false)),
        ("directory", Value::from(kind == Kind::Directory)),
        ("modal", Value::from(false)),
    ]);
    let chooser = Proxy::new(&conn, owner.as_str(), PATH, CHOOSER).await?;
    let returned: OwnedObjectPath = chooser.call("OpenFile", &("", title, options)).await?;
    if returned.as_str() != expected.as_str() {
        // Do not accept a response to an unexpected request path.
        let _ = future::race(
            request.call::<_, _, ()>("Close", &()),
            async {
                async_io::Timer::after(Duration::from_secs(2)).await;
                Ok(())
            },
        )
        .await;
        return Ok(Selection::Invalid);
    }
    let response = future::race(responses.next(), async {
        async_io::Timer::after(Duration::from_secs(120)).await;
        None
    })
    .await;
    let Some(response) = response else {
        let _ = future::race(
            request.call::<_, _, ()>("Close", &()),
            async {
                async_io::Timer::after(Duration::from_secs(2)).await;
                Ok(())
            },
        )
        .await;
        return Ok(Selection::Unconfirmed);
    };
    let (code, mut values): (u32, HashMap<String, OwnedValue>) =
        response.body().deserialize()?;
    if code == 1 {
        return Ok(Selection::Cancelled);
    }
    if code != 0 {
        return Ok(Selection::Unconfirmed);
    }
    let Some(uris) = values.remove("uris") else {
        return Ok(Selection::Invalid);
    };
    let Ok(uris) = Vec::<String>::try_from(uris) else {
        return Ok(Selection::Invalid);
    };
    Ok(decode_selection(&uris))
}

fn decode_selection(uris: &[String]) -> Selection {
    let [uri] = uris else {
        return Selection::Invalid;
    };
    match decode_local_uri(uri) {
        Some(path) => Selection::Selected(path),
        None => Selection::Invalid,
    }
}

fn decode_local_uri(uri: &str) -> Option<PathBuf> {
    // Only local absolute file URI, no host, query, fragment or NUL.
    let path = uri.strip_prefix("file://")?;
    if !path.starts_with('/') || path.starts_with("//") || path.len() > 16384 {
        return None;
    }
    let mut decoded = Vec::with_capacity(path.len());
    let mut bytes = path.bytes();
    while let Some(b) = bytes.next() {
        let value = match b {
            b'%' => {
                let hi = char::from(bytes.next()?).to_digit(16)?;
                let lo = char::from(bytes.next()?).to_digit(16)?;
                u8::try_from(hi * 16 + lo).ok()?
            }
            b'?' | b'#' | 0..=32 | 127 => return None,
            b => b,
        };
        if value == 0 {
            return None;
        }
        decoded.push(value);
    }
    if decoded.starts_with(b"//") {
        return None;
    }
    let path = PathBuf::from(OsString::from_vec(decoded));
    path.is_absolute().then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn accepts_single_local_absolute_uri_without_reading_it() {
        assert!(matches!(
            decode_selection(&["file:///tmp/example%20file.txt".into()]),
            Selection::Selected(path) if path == Path::new("/tmp/example file.txt")
        ));
        assert_eq!(
            decode_local_uri("file:///tmp/%C3%B1"),
            Some(PathBuf::from("/tmp/ñ"))
        );
    }

    #[test]
    fn rejects_remote_malformed_or_multiple_selections() {
        for value in [
            "https://example.invalid/a",
            "file://host/tmp/a",
            "file:relative",
            "file:////host/a",
            "file:///%2Fhost/a",
            "file:///tmp/%00",
            "file:///tmp/%zz",
            "file:///tmp/%",
            "file:///tmp/a?b",
            "file:///tmp/a#b",
            "file:///tmp/a b",
        ] {
            assert!(decode_local_uri(value).is_none());
        }
        assert!(matches!(decode_selection(&[]), Selection::Invalid));
        assert!(matches!(
            decode_selection(&["file:///a".into(), "file:///b".into()]),
            Selection::Invalid
        ));
    }
}
