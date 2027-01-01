//! Dewey: `EXT.MKT.113.101.DSK`, `EXT.MKT.213.101.DSK`, `EXT.MKT.213.201.DSK`,
//! `EXT.MKT.313.101.DSK`, `EXT.MKT.913.101.DSK` — the Marketplace Plugins tab, filled from the
//! plugin registry (excludes `category = tools` — those list on **`EXT.MKT.214`**).
//!
//! `EXT.MKT.212.203.DSK`: a plugin that names type packs in `[requires] packs` gets an
//! offer for the packs the Space lacks before it installs; confirming installs the packs,
//! then the plugin. Uninstalling a plugin leaves its packs.

use std::sync::{Arc, Mutex};

use central_plugin_sdk::registry::CatalogEntry;
use central_plugin_sdk::Category;
use db_core::VaultManager;
use installed_surfaces::{install_required_packs, missing_packs, PERSONAL_SPACE};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::plugins::PluginRuntime;
use crate::{CentralShell, MarketplaceState, MktListing};

pub(crate) fn is_plugin(entry: &CatalogEntry) -> bool {
    entry.category != Category::Tools
}

/// One registry row as a Marketplace listing card.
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

/// Puts non-tool registry rows into `MarketplaceState.plugins`, in catalog order.
pub fn fill_marketplace_plugins(window: &CentralShell, catalog: &[CatalogEntry]) {
    let state = window.global::<MarketplaceState>();
    let rows: Vec<MktListing> = catalog
        .iter()
        .filter(|e| is_plugin(e))
        .map(listing)
        .collect();
    let order: Vec<&str> = catalog
        .iter()
        .filter(|e| is_plugin(e))
        .map(|e| e.id.as_str())
        .collect();
    state.set_plugins(ModelRc::new(VecModel::from(rows)));
    state.set_plugin_order(order.join("|").into());
}

/// Fills the Plugins tab and wires Install and Uninstall to `runtime`.
pub fn wire_marketplace_plugins(window: &CentralShell, runtime: &'static PluginRuntime) {
    let catalog = runtime.host().catalog();
    crate::refresh_marketplace_installables(window, &catalog);
    let state = window.global::<MarketplaceState>();

    let weak = window.as_weak();
    state.on_install_plugin(move |id| {
        let id = id.to_string();
        match pack_offer(runtime, &id) {
            Ok(None) => run_and_refresh(runtime, weak.clone(), id, true, String::new(), true),
            Ok(Some(lines)) => {
                if let Some(window) = weak.upgrade() {
                    let state = window.global::<MarketplaceState>();
                    state.set_plugin_offer_packs(lines.into());
                    state.set_plugin_offer_name(plugin_name(runtime, &id).into());
                    state.set_plugin_offer_id(id.into());
                }
            }
            Err(status) => set_plugin_status(&weak, status),
        }
    });
    let weak = window.as_weak();
    state.on_confirm_plugin_install(move |id| {
        let id = id.to_string();
        clear_plugin_offer(&weak);
        match install_packs(runtime, &id) {
            Ok(added) => {
                if let (Some(window), Some(vault)) =
                    (weak.upgrade(), runtime.backend().connected_vault())
                {
                    if let Ok(v) = vault.lock() {
                        crate::marketplace_packs::mark_installed(&window, &v);
                    }
                }
                run_and_refresh(runtime, weak.clone(), id, true, added, true);
            }
            Err(status) => set_plugin_status(&weak, status),
        }
    });
    let weak = window.as_weak();
    state.on_cancel_plugin_install(move || clear_plugin_offer(&weak));
    let weak = window.as_weak();
    state.on_uninstall_plugin(move |id| {
        run_and_refresh(
            runtime,
            weak.clone(),
            id.to_string(),
            false,
            String::new(),
            true,
        );
    });
}

fn required_packs(runtime: &PluginRuntime, id: &str) -> Vec<String> {
    runtime
        .host()
        .catalog()
        .into_iter()
        .find(|entry| entry.id == id)
        .map(|entry| entry.required_packs)
        .unwrap_or_default()
}

pub(crate) fn plugin_name(runtime: &PluginRuntime, id: &str) -> String {
    runtime
        .host()
        .catalog()
        .into_iter()
        .find(|entry| entry.id == id)
        .map(|entry| entry.name)
        .unwrap_or_else(|| id.to_string())
}

fn vault_for_packs(runtime: &PluginRuntime) -> Option<Arc<Mutex<VaultManager>>> {
    runtime.backend().connected_vault()
}

/// `Ok(None)`: nothing to offer, install now. `Ok(Some(lines))`: one "Pack: Type, Type"
/// line per missing pack. `Err`: status text (unknown pack, vault error).
pub(crate) fn pack_offer(runtime: &PluginRuntime, id: &str) -> Result<Option<String>, String> {
    let packs = required_packs(runtime, id);
    if packs.is_empty() {
        return Ok(None);
    }
    let Some(vault) = vault_for_packs(runtime) else {
        return Err(format!("{id}: open a vault first, it needs packs"));
    };
    let v = vault.lock().map_err(|_| format!("{id}: vault busy"))?;
    let missing =
        missing_packs(&v, PERSONAL_SPACE, &packs).map_err(|e| format!("{id}: needs {e}"))?;
    if missing.is_empty() {
        return Ok(None);
    }
    let lines: Vec<String> = missing
        .iter()
        .map(|pack| {
            let types: Vec<&str> = pack.types.iter().map(|t| t.name.as_str()).collect();
            format!("{}: {}", pack.name, types.join(", "))
        })
        .collect();
    Ok(Some(lines.join("\n")))
}

/// Installs the listing's missing packs; returns "; added packs a, b" for the status line.
pub(crate) fn install_packs(runtime: &PluginRuntime, id: &str) -> Result<String, String> {
    let packs = required_packs(runtime, id);
    let Some(vault) = vault_for_packs(runtime) else {
        return Err(format!("{id}: open a vault first, it needs packs"));
    };
    let v = vault.lock().map_err(|_| format!("{id}: vault busy"))?;
    let report = install_required_packs(&v, PERSONAL_SPACE, &packs)
        .map_err(|e| format!("{id}: packs not installed, {e}"))?;
    let summary = report.summary();
    Ok(if summary.is_empty() {
        summary
    } else {
        format!("; {summary}")
    })
}

fn clear_plugin_offer(weak: &slint::Weak<CentralShell>) {
    if let Some(window) = weak.upgrade() {
        let state = window.global::<MarketplaceState>();
        state.set_plugin_offer_id("".into());
        state.set_plugin_offer_name("".into());
        state.set_plugin_offer_packs("".into());
    }
}

pub(crate) fn set_plugin_status(weak: &slint::Weak<CentralShell>, status: String) {
    if let Some(window) = weak.upgrade() {
        window
            .global::<MarketplaceState>()
            .set_plugin_status(status.into());
    }
}

pub(crate) fn run_and_refresh(
    runtime: &'static PluginRuntime,
    weak: slint::Weak<CentralShell>,
    id: String,
    install: bool,
    suffix: String,
    plugin_status: bool,
) {
    runtime.worker().run_then(
        move |_| {
            let result = if install {
                runtime.install(&id)
            } else {
                runtime.uninstall(&id)
            };
            let status = match result {
                Ok(()) if install => format!("{id}: installed{suffix}"),
                Ok(()) => format!("{id}: uninstalled"),
                Err(e) => format!("{id}: {e}"),
            };
            (status, runtime.host().catalog(), plugin_status)
        },
        move |(status, catalog, plugin_status)| {
            if let Some(window) = weak.upgrade() {
                crate::refresh_marketplace_installables(&window, &catalog);
                // EXT.MGR: a hub already open under the Marketplace shows the change.
                if window.global::<crate::ExtensionHubBridge>().get_open() {
                    crate::extension_hub::refresh(&window, runtime);
                }
                let state = window.global::<MarketplaceState>();
                if plugin_status {
                    state.set_plugin_status(status.into());
                } else {
                    state.set_tool_status(status.into());
                }
            }
        },
    );
}
