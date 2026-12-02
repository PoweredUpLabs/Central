//! Dewey: `SHL.SPC.220.203.DSK` — show empty types (sprint 51 rebind).

use db_core::{ObjectType, VaultManager};
use ui_bridge::{SidebarIntent, UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

pub fn shl_spc_220_203_show_empty_types_toggle() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    vault
        .create_custom_type(SPACE, "EmptyKind", Vec::new())
        .unwrap();
    vault
        .create_object(SPACE, ObjectType::Note, "Present", None)
        .unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    assert!(snapshot
        .sidebar_session
        .types_digest
        .contains("show-empty:0"));
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::SetShowEmptyTypes { show: true }),
    );
    assert!(snapshot
        .sidebar_session
        .types_digest
        .contains("show-empty:1"));
    assert!(snapshot
        .ui_object_types
        .iter()
        .any(|t| t.key == "emptykind"));
}
