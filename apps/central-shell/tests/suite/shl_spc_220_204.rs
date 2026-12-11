//! Dewey: `SHL.SPC.220.204.DSK` — sidebar New object offers Task and opens it.

use db_core::{ObjectType, PropertyValue, VaultManager};
use ui_bridge::{SidebarIntent, UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

/// Sidebar New object → Task creates a task, opens it, and starts it in Backlog.
pub fn shl_spc_220_204_new_object_creates_and_opens_task() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);

    assert!(
        snapshot
            .ui_create_types
            .iter()
            .any(|t| t.key == "task" && t.name == "Task"),
        "create menu must offer Task: {:?}",
        snapshot
            .ui_create_types
            .iter()
            .map(|t| t.key.as_str())
            .collect::<Vec<_>>()
    );
    assert!(
        snapshot.ui_object_types.iter().any(|t| t.key == "task"),
        "Task stays visible in the sidebar type list"
    );

    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::CreateObject {
            type_id: "task".into(),
            template_id: None,
        }),
    );
    assert!(
        snapshot.sidebar_session.last_error.is_empty(),
        "{}",
        snapshot.sidebar_session.last_error
    );
    let created_id = snapshot.sidebar_session.create_result_id.clone();
    assert!(!created_id.is_empty(), "create must return an object id");
    assert_eq!(snapshot.sidebar_session.create_type_key, "task");
    assert!(!snapshot.sidebar_session.create_menu_open);

    let created = vault
        .get_object(&created_id)
        .unwrap()
        .expect("created task");
    assert_eq!(created.object_type, ObjectType::Task);
    assert_eq!(
        created.public_properties.get("status"),
        Some(&PropertyValue::Select("Backlog".into()))
    );
    assert_eq!(
        created.public_properties.get("done"),
        Some(&PropertyValue::Boolean(false))
    );
    assert!(
        !matches!(
            created.public_properties.get("due_date"),
            Some(PropertyValue::Text(_))
        ),
        "due_date must be Date-empty, not Text(\"\")"
    );

    assert_eq!(snapshot.active_view_mode_str, "object_editor");
    let open = snapshot.active_object_card.expect("opened object");
    assert_eq!(open.id, created_id);
    assert_eq!(open.type_key, "task");
    assert!(!open.is_done);
    assert_eq!(open.status, "Backlog");
}
