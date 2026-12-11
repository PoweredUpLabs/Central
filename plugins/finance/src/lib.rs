//! Finance: Central's finance plugin. It pulls bank transactions into the Space as ledger
//! objects through two labelled options, SimpleFIN and Plaid with your own keys
//! (`PLG.BNK`, issue #212). Bank code lives here, never in Central's core.

use central_plugin_sdk::{export_plugin, Manifest, Plugin};

pub mod bank_sync;
pub mod catalog;

export_plugin!(Finance::default);

#[derive(Default)]
pub struct Finance;

impl Plugin for Finance {
    fn manifest(&self) -> &Manifest {
        plugin_manifest()
    }
}
