//! Dewey: `EXT.MKT.212.202.DSK` — Marketplace Packs tab installs and removes packs
//! in the live vault.

use std::sync::{Arc, Mutex};

use db_core::VaultManager;
use installed_surfaces::{
    first_party_type_packs, inject_journal_pack, inject_sovereign_crm, install_type_pack,
    installed_type_packs, uninstall_type_pack, CRM_PACK_ID, JOURNAL_PACK_ID, PERSONAL_SPACE,
};
use slint::{ComponentHandle, Model};

use crate::{CentralShell, MarketplaceState};

/// Installs one Marketplace pack and returns the status line.
pub fn install_marketplace_pack(vault: &VaultManager, space_id: &str, pack_id: &str) -> String {
    let result = if pack_id == CRM_PACK_ID {
        inject_sovereign_crm(vault, space_id).map(|_| format!("{pack_id}: installed"))
    } else if pack_id == JOURNAL_PACK_ID {
        inject_journal_pack(vault, space_id).map(|_| format!("{pack_id}: installed"))
    } else if let Some(pack) = first_party_type_packs()
        .into_iter()
        .find(|pack| pack.pack_id == pack_id)
    {
        install_type_pack(vault, space_id, &pack).map(|report| report.summary())
    } else {
        return format!("{pack_id}: not found");
    };
    result.unwrap_or_else(|err| format!("{pack_id}: install failed: {err}"))
}

/// Removes one type pack and returns the status line.
pub fn remove_marketplace_pack(vault: &VaultManager, space_id: &str, pack_id: &str) -> String {
    match uninstall_type_pack(vault, space_id, pack_id) {
        Ok(removal) => format!(
            "{pack_id}: removed {} types, {} properties; stored values kept",
            removal.hidden_types.len(),
            removal.hidden_properties.len()
        ),
        Err(err) => format!("{pack_id}: remove failed: {err}"),
    }
}

/// Marks packs the Space already has as installed.
pub(crate) fn mark_installed(window: &CentralShell, vault: &VaultManager) {
    let installed = installed_type_packs(vault, PERSONAL_SPACE).unwrap_or_default();
    let state = window.global::<MarketplaceState>();
    let packs = state.get_packs();
    for index in 0..packs.row_count() {
        if let Some(mut row) = packs.row_data(index) {
            if row.removable && installed.iter().any(|id| id == row.pack_id.as_str()) {
                row.injected = true;
                packs.set_row_data(index, row);
            }
        }
    }
}

pub fn wire_marketplace_packs(window: &CentralShell, vault: Arc<Mutex<VaultManager>>) {
    if let Ok(v) = vault.lock() {
        mark_installed(window, &v);
    }
    let state = window.global::<MarketplaceState>();

    let ui = window.as_weak();
    let install_vault = vault.clone();
    state.on_install_pack(move |pack_id| {
        let status = match install_vault.lock() {
            Ok(v) => install_marketplace_pack(&v, PERSONAL_SPACE, pack_id.as_str()),
            Err(_) => format!("{pack_id}: vault is busy"),
        };
        if let Some(window) = ui.upgrade() {
            window
                .global::<MarketplaceState>()
                .set_pack_status(status.into());
        }
    });

    let ui = window.as_weak();
    state.on_remove_pack(move |pack_id| {
        let status = match vault.lock() {
            Ok(v) => remove_marketplace_pack(&v, PERSONAL_SPACE, pack_id.as_str()),
            Err(_) => format!("{pack_id}: vault is busy"),
        };
        if let Some(window) = ui.upgrade() {
            window
                .global::<MarketplaceState>()
                .set_pack_status(status.into());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dewey: `EXT.MKT.212.202.DSK` — the Packs tab path installs, then removes, Media library.
    #[test]
    fn ext_mkt_212_202_marketplace_install_and_remove_status() {
        let dir = tempfile::tempdir().expect("temp vault");
        let vault = VaultManager::init_or_load(dir.path()).expect("vault");
        let installed = install_marketplace_pack(&vault, PERSONAL_SPACE, "pack-media-library");
        assert!(
            installed.starts_with("pack-media-library: added 0 types, 3 properties"),
            "Book and Movie are default types now, so the pack reuses them: {installed}"
        );
        assert!(
            installed.contains("reused book, movie, status"),
            "{installed}"
        );
        let removed = remove_marketplace_pack(&vault, PERSONAL_SPACE, "pack-media-library");
        assert!(removed.contains("removed 0 types"), "{removed}");
        assert!(
            install_marketplace_pack(&vault, PERSONAL_SPACE, "pack-nope").contains("not found")
        );
    }
}
