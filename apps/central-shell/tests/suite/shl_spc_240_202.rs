//! Dewey: `SHL.SPC.240.202.DSK` — restore an object from the bin (sprint 51 rebind).

mod common;

use db_core::ObjectType;
use ui_bridge::{SidebarIntent, UiIntent, UiViewportSnapshot};

pub fn shl_spc_240_202_restore_from_bin() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = db_core::VaultManager::init_or_load(dir.path()).unwrap();
    let task = vault
        .create_object(common::SPACE, ObjectType::Task, "Bring back", None)
        .unwrap();
    vault.move_object_to_bin(&task.id).unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, common::SPACE);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::RestoreFromBin {
            ids: vec![task.id.clone()],
        }),
    );
    assert!(vault.get_object(&task.id).unwrap().is_some());
    assert!(!vault.is_object_archived(&task.id).unwrap());
    assert!(vault.list_bin_items(common::SPACE).unwrap().is_empty());
    assert!(
        !snapshot.sidebar_session.bin_digest.contains("Bring back"),
        "{}",
        snapshot.sidebar_session.bin_digest
    );
}
