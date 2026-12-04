//! Dewey: `SHL.SPC.240.201.DSK` — bin lists soft-deleted objects (sprint 51 rebind).
//! Run from the Bin page test (`shl_spc_240_201_bin_page`), so the code has one test.

mod common;

use db_core::ObjectType;
use ui_bridge::{SidebarIntent, UiIntent, UiViewportSnapshot};

pub fn bin_lists_soft_deleted_objects() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = db_core::VaultManager::init_or_load(dir.path()).unwrap();
    let task = vault
        .create_object(common::SPACE, ObjectType::Task, "Archive me", None)
        .unwrap();
    vault.move_object_to_bin(&task.id).unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, common::SPACE);
    snapshot.apply_intent_with_vault(&mut vault, &UiIntent::Sidebar(SidebarIntent::OpenBin));
    assert!(
        snapshot.sidebar_session.bin_digest.contains("Archive me"),
        "{}",
        snapshot.sidebar_session.bin_digest
    );
    assert!(snapshot.space_bin_summary.contains("Archive me"));
    assert_eq!(vault.list_bin_items(common::SPACE).unwrap().len(), 1);
}
