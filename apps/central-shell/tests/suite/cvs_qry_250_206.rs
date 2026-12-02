//! Dewey: `CVS.QRY.250.206.DSK` — list rows show chosen properties beside or before the name.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::sprint28::{ListPropertyLayout, ListPropertyPlace};
use db_core::{ObjectType, PropertyValue, VaultManager};
use support::{drive, owner, show, SPACE};

pub fn cvs_qry_250_206_list_rows_show_properties_beside_or_before_name() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let view = vault
        .save_sprint28_view(SPACE, None, "List", Some(&ObjectType::Task), &[], &[], &[])
        .expect("view");
    let row = vault
        .create_object(SPACE, ObjectType::Task, "Alpha", None)
        .expect("row");
    vault
        .save_list_layout(
            &view.view_id,
            &ListPropertyLayout {
                keys: vec!["status".to_string()],
                place: ListPropertyPlace::Before,
            },
        )
        .expect("before");
    let before = vault
        .list_row_faces(&view.view_id, Some(&cap))
        .expect("faces");
    assert_eq!(before[0].title, "Alpha");
    assert_eq!(before[0].before, vec!["status=Backlog".to_string()]);
    assert!(before[0].beside.is_empty());
    let edited = vault
        .edit_list_property_in_place(
            &view.view_id,
            &row.id,
            "status",
            PropertyValue::Select("Done".to_string()),
            Some(&cap),
        )
        .expect("edit");
    assert_eq!(edited.before, vec!["status=Done".to_string()]);
    vault
        .save_list_layout(
            &view.view_id,
            &ListPropertyLayout {
                keys: vec!["priority".to_string()],
                place: ListPropertyPlace::Beside,
            },
        )
        .expect("beside");
    let beside = vault
        .list_row_faces(&view.view_id, Some(&cap))
        .expect("beside");
    assert!(beside[0].before.is_empty());
    assert_eq!(beside[0].beside, vec!["priority=Medium".to_string()]);
    assert_eq!(beside[0].title, "Alpha");
    let summary = "before:status=Done|name:Alpha|beside:priority=Medium".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                list_properties: summary,
                ..Sprint28Surface::default()
            },
            "CVS.QRY.250.206.DSK",
            &expected,
        )
    });
}
