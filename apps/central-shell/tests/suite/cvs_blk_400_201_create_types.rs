//! Dewey: `CVS.BLK.400.201.DSK` — what the New object dialog is given and what Create
//! does: every type a person makes objects of (empty ones too, schema and file types
//! left out) with its default template, and "blank" (`CVS.SCM.400.102.DSK`) creating an
//! empty object even when the type has a default template. Run from the New object
//! dialog test (`cvs_blk_400_201_new_object_dialog`), so the code has one test.

use db_core::{ObjectType, VaultManager};
use std::collections::BTreeMap;
use ui_bridge::{SidebarIntent, UiIntent, UiViewportSnapshot, BLANK_TEMPLATE_ID};

const SPACE: &str = "space-personal-vault";

pub fn create_types_and_blank_start() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let bug = vault
        .create_type_template(SPACE, "task", "Bug report", BTreeMap::new(), true)
        .expect("template");
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);

    // Every creatable type, with the default template on its row.
    let task = snapshot
        .ui_create_types
        .iter()
        .find(|t| t.key == "task")
        .expect("task offered");
    assert_eq!(task.default_template_id, bug.id);
    for gone in ["template", "image", "file", "share_grant"] {
        assert!(
            snapshot.ui_create_types.iter().all(|t| t.key != gone),
            "{gone} is not offered"
        );
    }
    // Empty types are offered even while the sidebar hides them (note/task are always offered).
    let empty = snapshot
        .ui_create_types
        .iter()
        .find(|t| t.object_count == 0 && t.key != "note" && t.key != "task")
        .expect("an empty type is offered");
    assert!(
        snapshot.ui_object_types.iter().all(|t| t.key != empty.key),
        "the sidebar still hides empty {}",
        empty.key
    );

    // An empty template id applies the type's default template.
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::CreateObject {
            type_id: "task".into(),
            template_id: Some(String::new()),
        }),
    );
    assert!(snapshot.sidebar_session.create_used_template);
    assert_eq!(snapshot.sidebar_session.create_template_id, bug.id);

    // Blank skips it and makes an empty task.
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::CreateObject {
            type_id: "task".into(),
            template_id: Some(BLANK_TEMPLATE_ID.into()),
        }),
    );
    assert!(!snapshot.sidebar_session.create_used_template);
    assert!(snapshot.sidebar_session.create_template_id.is_empty());
    let created = vault
        .get_object(&snapshot.sidebar_session.create_result_id)
        .unwrap()
        .expect("created");
    assert_eq!(created.object_type, ObjectType::Task);
    assert_eq!(snapshot.active_view_mode_str, "object_editor");
}
