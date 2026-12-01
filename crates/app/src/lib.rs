//! Composition of independent worker-facing services.

use easy_tailscale_core::{
    BackendError, ConnectionAction, ConnectionControl, Snapshot, StatusSource,
};
use easy_tailscale_devices::{Inventory, InventoryError};
use easy_tailscale_network::{Controller, Outcome, Rejection};

/// Inventory failures do not disable the connection controller.
pub struct Session<B> {
    network: Controller<B>,
    inventory: Inventory,
    inventory_error: Option<InventoryError>,
}

impl<B: StatusSource> Session<B> {
    pub fn new(backend: B) -> Self {
        Self {
            network: Controller::new(backend),
            inventory: Inventory::default(),
            inventory_error: None,
        }
    }

    pub fn current(&self) -> Option<&Snapshot> {
        self.network.current()
    }

    pub fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    pub fn inventory_error(&self) -> Option<InventoryError> {
        self.inventory_error
    }

    pub fn refresh(&mut self) -> Result<(), BackendError> {
        let result = self.network.refresh();
        self.sync_inventory();
        result
    }

    fn sync_inventory(&mut self) {
        self.inventory_error = None;
        if let Some(snapshot) = self.network.current() {
            self.inventory_error = self.inventory.replace(snapshot).err();
        } else {
            self.inventory.clear();
        }
    }
}

impl<B: StatusSource + ConnectionControl> Session<B> {
    pub fn change(&mut self, action: ConnectionAction) -> Result<Outcome, Rejection> {
        let result = self.network.change(action);
        self.sync_inventory();
        result
    }
}
