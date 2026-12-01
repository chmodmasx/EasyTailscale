//! Read-only, single-response observations. Never mutation authority.

use std::collections::{BTreeSet, HashSet};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use easy_tailscale_core::BackendError;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::CliStatus;

const LIMIT: usize = 8 * 1024 * 1024;
const MAX_PEERS: usize = 4096;
const TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportedPresence {
    Online,
    NotReportedOnline,
    Unknown,
}

/// No public keys, addresses, account details or authorization URLs.
#[derive(Clone, PartialEq, Eq)]
pub struct ObservedDevice {
    pub id: String,
    pub name: String,
    pub presence: ReportedPresence,
}

/// Ephemeral scope within a single CLI observation. IDs are not globally
/// unique across control servers. Do not persist, merge or convert to Profile.
#[derive(Clone, PartialEq, Eq)]
pub struct ObservedNetwork {
    pub tailnet_id: String,
    pub local: ObservedDevice,
    pub peers: Vec<ObservedDevice>,
    pub observed_at: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct NetworkDto {
    backend_state: String,
    current_tailnet: Option<TailnetDto>,
    #[serde(rename = "Self")]
    local: Option<DeviceDto>,
    #[serde(deserialize_with = "peer_map")]
    peer: Option<PeerMap>,
}

#[derive(Deserialize)]
struct TailnetDto {
    #[serde(rename = "StableID")]
    id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct DeviceDto {
    #[serde(rename = "ID")]
    id: Option<String>,
    host_name: Option<String>,
    online: Option<bool>,
    #[serde(default)]
    in_network_map: bool,
    #[serde(default)]
    sharee_node: bool,
}

struct PeerMap(Vec<DeviceDto>);

impl<'de> Deserialize<'de> for PeerMap {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PeerVisitor;
        impl<'de> Visitor<'de> for PeerVisitor {
            type Value = PeerMap;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("bounded peer object with unique keys")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<PeerMap, A::Error> {
                let mut keys = HashSet::new();
                let mut peers = Vec::new();
                while let Some((key, value)) = map.next_entry::<String, DeviceDto>()? {
                    if peers.len() >= MAX_PEERS || !keys.insert(key) {
                        return Err(serde::de::Error::custom("invalid peer map"));
                    }
                    peers.push(value);
                }
                Ok(PeerMap(peers))
            }
        }
        deserializer.deserialize_map(PeerVisitor)
    }
}

// This field is required in the wire object; explicit null is an empty map.
fn peer_map<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<PeerMap>, D::Error> {
    Option::<PeerMap>::deserialize(deserializer)
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 256 && id.bytes().all(|byte| byte.is_ascii_graphic())
}

fn device(dto: DeviceDto) -> Result<ObservedDevice, BackendError> {
    let id = dto
        .id
        .filter(|id| valid_id(id))
        .ok_or(BackendError::MalformedResponse)?;
    let name = dto
        .host_name
        .map(|name| {
            name.chars()
                .filter(|c| {
                    !c.is_control()
                        && !matches!(*c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
                })
                .take(128)
                .collect::<String>()
        })
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "Unnamed device".into());
    let presence = match dto.online {
        Some(true) => ReportedPresence::Online,
        Some(false) => ReportedPresence::NotReportedOnline,
        None => ReportedPresence::Unknown,
    };
    Ok(ObservedDevice { id, name, presence })
}

/// None means no identified running network, not an empty device list.
/// Only current netmap entries are shown; engine-only and ShareeNode
/// entries are excluded. Online is reported control-plane presence,
/// never evidence of a reachable service.
pub fn decode_inventory(
    bytes: &[u8],
    observed_at: u64,
) -> Result<Option<ObservedNetwork>, BackendError> {
    if bytes.len() > LIMIT || bytes.iter().find(|byte| !byte.is_ascii_whitespace()) != Some(&b'{') {
        return Err(BackendError::MalformedResponse);
    }
    let dto: NetworkDto =
        serde_json::from_slice(bytes).map_err(|_| BackendError::MalformedResponse)?;
    if dto.backend_state != "Running" {
        return Ok(None);
    }
    let Some(tailnet_id) = dto
        .current_tailnet
        .and_then(|tailnet| tailnet.id)
        .filter(|id| valid_id(id))
    else {
        return Ok(None);
    };
    let Some(local) = dto
        .local
        .filter(|local| local.in_network_map && local.id.as_deref().is_some_and(valid_id))
    else {
        return Ok(None);
    };
    let local = device(local)?;
    let mut ids = BTreeSet::from([local.id.clone()]);
    let mut peers = Vec::new();
    if let Some(map) = dto.peer {
        for peer in map.0 {
            if !peer.in_network_map || peer.sharee_node {
                continue;
            }
            let peer = device(peer)?;
            if !ids.insert(peer.id.clone()) {
                return Err(BackendError::MalformedResponse);
            }
            peers.push(peer);
        }
    }
    peers.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(Some(ObservedNetwork {
        tailnet_id,
        local,
        peers,
        observed_at,
    }))
}

impl CliStatus {
    /// Separate read from status/version diagnostics. Do not infer that
    /// multiple CLI responses refer to the same profile or time.
    pub fn inventory(&self) -> Result<Option<ObservedNetwork>, BackendError> {
        let bytes =
            crate::command::read_cli(&["status", "--json", "--peers=true"], TIMEOUT, LIMIT)?;
        let observed_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| BackendError::Unknown)?
            .as_secs();
        decode_inventory(&bytes, observed_at)
    }
}
