//! Dewey: `SHL.SPC.420.202.DSK` — Open type in New object row menu.

use db_core::{ObjectType, VaultManager};
use ui_bridge::{UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

pub fn shl_spc_420_202_open_type_page() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    vault
        .create_object(SPACE, ObjectType::Task, "Ship alpha", None)
        .unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);

    // Open type routes through SelectTypeSet to the type's query_view page.
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::SelectTypeSet {
            type_key: "task".into(),
        },
    );
    assert_eq!(snapshot.active_view_mode_str, "query_view");
    assert_eq!(snapshot.selected_type_key, "task");
    assert!(
        snapshot
            .ui_query_objects
            .iter()
            .any(|row| row.title == "Ship alpha"),
        "type page must list objects of that type"
    );
}
