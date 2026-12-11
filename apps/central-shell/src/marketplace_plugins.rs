//! Dewey: `MKT.TPL.110.101.DSK`, `MKT.TPL.210.101.DSK`, `MKT.TPL.210.201.DSK`,
//! `MKT.TPL.310.101.DSK`, `MKT.TPL.910.101.DSK` — the Marketplace Plugins tab, filled from the
//! plugin registry. Install and Uninstall run on the plugin worker and persist in
//! `plugins.toml`.

use central_plugin_sdk::registry::CatalogEntry;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::plugins::PluginRuntime;
use crate::{CentralShell, MarketplaceState, MktListing};

/// One registry row as the Plugins tab shows it.
pub fn listing(entry: &CatalogEntry) -> MktListing {
    MktListing {
        listing_id: entry.id.clone().into(),
        name: entry.name.clone().into(),
        version: entry.version.clone().into(),
        summary: entry.summary.clone().into(),
        installed: entry.installed,
        tier: entry.tier.key().into(),
        tier_label: entry.tier.label().into(),
        category: entry.category.key().into(),
        category_label: entry.category.label().into(),
        connects_to: entry.connects_to.join(", ").into(),
        compatible: entry.compatible,
        reason: entry.reason.clone().unwrap_or_default().into(),
    }
}

/// Puts the registry's catalog into `MarketplaceState.plugins`, in catalog order.
pub fn fill_marketplace_plugins(window: &CentralShell, catalog: &[CatalogEntry]) {
    let state = window.global::<MarketplaceState>();
    let rows: Vec<MktListing> = catalog.iter().map(listing).collect();
    let order: Vec<&str> = catalog.iter().map(|e| e.id.as_str()).collect();
    state.set_plugins(ModelRc::new(VecModel::from(rows)));
    state.set_plugin_order(order.join("|").into());
}

/// Fills the Plugins tab and wires Install and Uninstall to `runtime`.
pub fn wire_marketplace_plugins(window: &CentralShell, runtime: &'static PluginRuntime) {
    fill_marketplace_plugins(window, &runtime.host().catalog());
    let state = window.global::<MarketplaceState>();

    let weak = window.as_weak();
    state.on_install_plugin(move |id| {
        run_and_refresh(runtime, weak.clone(), id.to_string(), true);
    });
    let weak = window.as_weak();
    state.on_uninstall_plugin(move |id| {
        run_and_refresh(runtime, weak.clone(), id.to_string(), false);
    });
}

fn run_and_refresh(
    runtime: &'static PluginRuntime,
    weak: slint::Weak<CentralShell>,
    id: String,
    install: bool,
) {
    runtime.worker().run_then(
        move |_| {
            let result = if install {
                runtime.install(&id)
            } else {
                runtime.uninstall(&id)
            };
            let status = match result {
                Ok(()) if install => format!("{id}: installed"),
                Ok(()) => format!("{id}: uninstalled"),
                Err(e) => format!("{id}: {e}"),
            };
            (status, runtime.host().catalog())
        },
        move |(status, catalog)| {
            if let Some(window) = weak.upgrade() {
                fill_marketplace_plugins(&window, &catalog);
                window
                    .global::<MarketplaceState>()
                    .set_plugin_status(status.into());
            }
        },
    );
}
