//! Dewey: `CVS.QRY.280.101.DSK` — a filter can use Current user or This object.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::sprint28::{AnchorFilter, AnchorKind};
use db_core::{ObjectType, PropertyValue, VaultManager};
use support::{drive, owner, show, SPACE};

pub fn cvs_qry_280_101_filter_can_use_current_user_or_this_object() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let view = vault
        .save_sprint28_view(
            SPACE,
            None,
            "People",
            Some(&ObjectType::Task),
            &[],
            &[],
            &[],
        )
        .expect("view");
    let mine = vault
        .create_object(SPACE, ObjectType::Task, "Mine", None)
        .expect("mine");
    let theirs = vault
        .create_object(SPACE, ObjectType::Task, "Theirs", None)
        .expect("theirs");
    vault
        .set_typed_property(
            &mine.id,
            "assignee",
            PropertyValue::Text("ada".to_string()),
            true,
        )
        .expect("ada");
    vault
        .set_typed_property(
            &theirs.id,
            "assignee",
            PropertyValue::Text("bev".to_string()),
            true,
        )
        .expect("bev");
    let focus = vault
        .create_object(SPACE, ObjectType::Page, "Brief", None)
        .expect("focus");
    vault
        .set_typed_property(
            &mine.id,
            "focus",
            PropertyValue::Relation(focus.id.clone()),
            true,
        )
        .expect("focus link");
    vault
        .save_anchor_filter(
            &view.view_id,
            &AnchorFilter {
                property: "assignee".to_string(),
                kind: AnchorKind::CurrentUser,
            },
        )
        .expect("user filter");
    let users = vault
        .rows_for_anchor(&view.view_id, "ada", &focus.id, Some(&cap))
        .expect("users");
    assert_eq!(users.len(), 1);
    assert_eq!(users[0].title(), "Mine");
    vault
        .save_anchor_filter(
            &view.view_id,
            &AnchorFilter {
                property: "focus".to_string(),
                kind: AnchorKind::ThisObject,
            },
        )
        .expect("object filter");
    let objects = vault
        .rows_for_anchor(&view.view_id, "ada", &focus.id, Some(&cap))
        .expect("objects");
    assert_eq!(objects.len(), 1);
    assert_eq!(objects[0].id, mine.id);
    let summary = "user:Mine|object:Mine".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                anchor_filter: summary,
                ..Sprint28Surface::default()
            },
            "CVS.QRY.280.101.DSK",
            &expected,
        )
    });
}
