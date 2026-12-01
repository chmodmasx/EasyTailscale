//! Profile-scoped inventory of observed peers; never a reachability promise.

use std::collections::BTreeMap;

use easy_tailscale_core::{BackendState, Peer, Profile, Snapshot};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventoryError {
    EmptyPeerId,
    DuplicatePeerId,
}

/// A complete replacement of the current authoritative observation.
/// Only running, identified profiles expose their current peers.
/// A missing peer is not evidence of revocation.
#[derive(Default)]
pub struct Inventory {
    profile: Option<Profile>,
    observed_at: Option<u64>,
    peers: BTreeMap<String, Peer>,
}

impl Inventory {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn profile(&self) -> Option<&Profile> {
        self.profile.as_ref()
    }

    pub fn observed_at(&self) -> Option<u64> {
        self.observed_at
    }

    pub fn len(&self) -> usize {
        self.peers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.peers.is_empty()
    }

    /// Returns observed peers in stable ID order, not reachability order.
    pub fn peers(&self) -> impl Iterator<Item = &Peer> {
        self.peers.values()
    }

    pub fn get(&self, profile: &Profile, id: &str) -> Option<&Peer> {
        if self.profile.as_ref() != Some(profile) {
            return None;
        }
        self.peers.get(id)
    }

    /// Clears old observations before validating a replacement. This
    /// prevents retaining another profile's data on failure.
    /// Call only with the latest accepted snapshot from a serialized owner.
    pub fn replace(&mut self, snapshot: &Snapshot) -> Result<(), InventoryError> {
        self.clear();
        let Some(profile) = snapshot.identified_profile() else {
            return Ok(());
        };
        if snapshot.state != BackendState::Running {
            return Ok(());
        }

        let mut peers = BTreeMap::new();
        for peer in &snapshot.peers {
            if peer.id.trim().is_empty() {
                return Err(InventoryError::EmptyPeerId);
            }
            if peers.insert(peer.id.clone(), peer.clone()).is_some() {
                return Err(InventoryError::DuplicatePeerId);
            }
        }
        self.profile = Some(profile.clone());
        self.observed_at = Some(snapshot.observed_at);
        self.peers = peers;
        Ok(())
    }
}
