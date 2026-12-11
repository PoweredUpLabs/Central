//! Dewey: `SHL.TOP.130.202.DSK` — default type used by create (sidebar path, sprint 51 rebind).
//! Out of the box the default is Note; changing the setting is what create uses.

use db_core::{ObjectType, VaultManager};
use ui_bridge::{SidebarIntent, UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

pub fn shl_top_130_202_default_type_used_by_create() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    assert_eq!(snapshot.sidebar_session.default_type_key, "note");
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::CreateObject {
            type_id: String::new(),
            template_id: None,
        }),
    );
    assert_eq!(snapshot.sidebar_session.create_type_key, "note");
    let created = vault
        .get_object(&snapshot.sidebar_session.create_result_id)
        .unwrap()
        .expect("created");
    assert_eq!(created.object_type, ObjectType::Note);

    let task_type = vault
        .type_object_by_key(SPACE, "task")
        .unwrap()
        .expect("task type");
    vault.set_space_default_type(SPACE, &task_type.id).unwrap();
    snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    assert_eq!(snapshot.sidebar_session.default_type_key, "task");
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::CreateObject {
            type_id: String::new(),
            template_id: None,
        }),
    );
    assert_eq!(snapshot.sidebar_session.create_type_key, "task");
    let created = vault
        .get_object(&snapshot.sidebar_session.create_result_id)
        .unwrap()
        .expect("created");
    assert_eq!(created.object_type, ObjectType::Task);
}
