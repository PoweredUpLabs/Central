//! Dewey: `MKT.TPL.110.101.DSK`, `MKT.TPL.210.101.DSK`, `MKT.TPL.210.201.DSK`,
//! `MKT.TPL.310.101.DSK`, `MKT.TPL.910.101.DSK` — the Marketplace Plugins tab, filled from the
//! plugin registry. Install and Uninstall run on the plugin worker and persist in
//! `plugins.toml`.
//!
//! `MKT.TPK.210.203.DSK`: a plugin that names type packs in `[requires] packs` gets an
//! offer for the packs the Space lacks before it installs; confirming installs the packs,
//! then the plugin. Uninstalling a plugin leaves its packs.

use std::sync::{Arc, Mutex};

use central_plugin_sdk::registry::CatalogEntry;
use db_core::VaultManager;
use installed_surfaces::{install_required_packs, missing_packs, PERSONAL_SPACE};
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
        let id = id.to_string();
        match pack_offer(runtime, &id) {
            Ok(None) => run_and_refresh(runtime, weak.clone(), id, true, String::new()),
            Ok(Some(lines)) => {
                if let Some(window) = weak.upgrade() {
                    let state = window.global::<MarketplaceState>();
                    state.set_plugin_offer_packs(lines.into());
                    state.set_plugin_offer_name(plugin_name(runtime, &id).into());
                    state.set_plugin_offer_id(id.into());
                }
            }
            Err(status) => set_status(&weak, status),
        }
    });
    let weak = window.as_weak();
    state.on_confirm_plugin_install(move |id| {
        let id = id.to_string();
        clear_offer(&weak);
        match install_packs(runtime, &id) {
            Ok(added) => {
                if let (Some(window), Some(vault)) =
                    (weak.upgrade(), runtime.backend().connected_vault())
                {
                    if let Ok(v) = vault.lock() {
                        crate::marketplace_packs::mark_installed(&window, &v);
                    }
                }
                run_and_refresh(runtime, weak.clone(), id, true, added);
            }
            Err(status) => set_status(&weak, status),
        }
    });
    let weak = window.as_weak();
    state.on_cancel_plugin_install(move || clear_offer(&weak));
    let weak = window.as_weak();
    state.on_uninstall_plugin(move |id| {
        run_and_refresh(runtime, weak.clone(), id.to_string(), false, String::new());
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

fn plugin_name(runtime: &PluginRuntime, id: &str) -> String {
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
fn pack_offer(runtime: &PluginRuntime, id: &str) -> Result<Option<String>, String> {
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

/// Installs the plugin's missing packs; returns "; added packs a, b" for the status line.
fn install_packs(runtime: &PluginRuntime, id: &str) -> Result<String, String> {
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

fn clear_offer(weak: &slint::Weak<CentralShell>) {
    if let Some(window) = weak.upgrade() {
        let state = window.global::<MarketplaceState>();
        state.set_plugin_offer_id("".into());
        state.set_plugin_offer_name("".into());
        state.set_plugin_offer_packs("".into());
    }
}

fn set_status(weak: &slint::Weak<CentralShell>, status: String) {
    if let Some(window) = weak.upgrade() {
        window
            .global::<MarketplaceState>()
            .set_plugin_status(status.into());
    }
}

fn run_and_refresh(
    runtime: &'static PluginRuntime,
    weak: slint::Weak<CentralShell>,
    id: String,
    install: bool,
    suffix: String,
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
