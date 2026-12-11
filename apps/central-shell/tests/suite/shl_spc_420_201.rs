//! Dewey: `SHL.SPC.420.201.DSK` — Set as default in New object row menu.

use db_core::{ObjectType, VaultManager};
use ui_bridge::{SidebarIntent, UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

pub fn shl_spc_420_201_set_default_type_and_create() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);

    assert_eq!(snapshot.sidebar_session.default_type_key, "note");

    // Set Task as the Space default type via the row menu intent.
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::SetDefaultType {
            space_id: SPACE.into(),
            type_key: "task".into(),
        }),
    );
    assert_eq!(snapshot.sidebar_session.default_type_key, "task");
    assert_eq!(vault.space_default_type(SPACE).unwrap(), ObjectType::Task);

    // Default create (Ctrl+N / empty type_id) now creates a Task.
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::CreateObject {
            type_id: String::new(),
            template_id: None,
        }),
    );
    let created_id = snapshot.sidebar_session.create_result_id.clone();
    let created = vault.get_object(&created_id).unwrap().expect("created");
    assert_eq!(created.object_type, ObjectType::Task);
}
