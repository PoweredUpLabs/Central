//! Dewey: `SHL.SPC.240.203.DSK` — permanently purge from bin (sprint 51 rebind).

mod common;

use db_core::ObjectType;
use ui_bridge::{SidebarIntent, UiIntent, UiViewportSnapshot};

pub fn shl_spc_240_203_purge_from_bin() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = db_core::VaultManager::init_or_load(dir.path()).unwrap();
    let task = vault
        .create_object(common::SPACE, ObjectType::Task, "Gone forever", None)
        .unwrap();
    vault.move_object_to_bin(&task.id).unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, common::SPACE);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::PurgeFromBin {
            ids: vec![task.id.clone()],
        }),
    );
    assert!(vault.get_object(&task.id).unwrap().is_none());
    assert!(vault.list_bin_items(common::SPACE).unwrap().is_empty());
    assert!(
        !snapshot.sidebar_session.bin_digest.contains("Gone forever"),
        "{}",
        snapshot.sidebar_session.bin_digest
    );
}
