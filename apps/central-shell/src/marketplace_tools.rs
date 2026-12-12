//! Dewey: `MKT.TOL.210.101.DSK`, `MKT.TOL.210.201.DSK`, `MKT.TOL.310.101.DSK`,
//! `MKT.TOL.910.101.DSK` — Marketplace Tools tab (`category = tools` registry rows only).

use slint::{ComponentHandle, ModelRc, VecModel};

use central_plugin_sdk::manifest::Category;
use central_plugin_sdk::registry::CatalogEntry;

use crate::marketplace_plugins::{
    install_packs, listing, pack_offer, plugin_name, run_and_refresh,
};
use crate::plugins::PluginRuntime;
use crate::{CentralShell, MarketplaceState, MktListing};

fn is_tool(entry: &CatalogEntry) -> bool {
    entry.category == Category::Tools
}

/// Registry rows whose manifest category is `tools`.
pub fn fill_marketplace_tools(window: &CentralShell, catalog: &[CatalogEntry]) {
    let state = window.global::<MarketplaceState>();
    let rows: Vec<MktListing> = catalog.iter().filter(|e| is_tool(e)).map(listing).collect();
    let order: Vec<&str> = catalog
        .iter()
        .filter(|e| is_tool(e))
        .map(|e| e.id.as_str())
        .collect();
    state.set_tools(ModelRc::new(VecModel::from(rows)));
    state.set_tool_order(order.join("|").into());
}

/// Fills the Tools tab and wires install/uninstall (same host runtime as plugins).
pub fn wire_marketplace_tools(window: &CentralShell, runtime: &'static PluginRuntime) {
    fill_marketplace_tools(window, &runtime.host().catalog());
    let state = window.global::<MarketplaceState>();

    let weak = window.as_weak();
    state.on_install_tool(move |id| {
        let id = id.to_string();
        match pack_offer(runtime, &id) {
            Ok(None) => run_and_refresh(runtime, weak.clone(), id, true, String::new(), false),
            Ok(Some(lines)) => {
                if let Some(window) = weak.upgrade() {
                    let state = window.global::<MarketplaceState>();
                    state.set_tool_offer_packs(lines.into());
                    state.set_tool_offer_name(plugin_name(runtime, &id).into());
                    state.set_tool_offer_id(id.into());
                }
            }
            Err(status) => set_tool_status(&weak, status),
        }
    });

    let weak = window.as_weak();
    state.on_confirm_tool_install(move |id| {
        let id = id.to_string();
        clear_tool_offer(&weak);
        match install_packs(runtime, &id) {
            Ok(added) => {
                if let (Some(window), Some(vault)) =
                    (weak.upgrade(), runtime.backend().connected_vault())
                {
                    if let Ok(v) = vault.lock() {
                        crate::marketplace_packs::mark_installed(&window, &v);
                    }
                }
                run_and_refresh(runtime, weak.clone(), id, true, added, false);
            }
            Err(status) => set_tool_status(&weak, status),
        }
    });

    let weak = window.as_weak();
    state.on_cancel_tool_install(move || clear_tool_offer(&weak));

    let weak = window.as_weak();
    state.on_uninstall_tool(move |id| {
        run_and_refresh(
            runtime,
            weak.clone(),
            id.to_string(),
            false,
            String::new(),
            false,
        );
    });
}

fn clear_tool_offer(weak: &slint::Weak<CentralShell>) {
    if let Some(window) = weak.upgrade() {
        let state = window.global::<MarketplaceState>();
        state.set_tool_offer_id("".into());
        state.set_tool_offer_name("".into());
        state.set_tool_offer_packs("".into());
    }
}

fn set_tool_status(weak: &slint::Weak<CentralShell>, status: String) {
    if let Some(window) = weak.upgrade() {
        window
            .global::<MarketplaceState>()
            .set_tool_status(status.into());
    }
}
