//! Dewey: `CVS.QRY.320.201.DSK` — export the current view to a spreadsheet file.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::{FilterOperator, FilterPredicate, ObjectType, PropertyValue, VaultManager};
use support::{drive, owner, show, tick, SPACE};

pub fn cvs_qry_320_201_export_current_view_to_spreadsheet() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let filters = vec![FilterPredicate {
        property_key: "status".to_string(),
        operator: FilterOperator::Eq,
        value: PropertyValue::Select("Open".to_string()),
    }];
    let columns = vec!["title".to_string(), "status".to_string()];
    let view = vault
        .save_sprint28_view(
            SPACE,
            None,
            "Open",
            Some(&ObjectType::Task),
            &filters,
            &[],
            &columns,
        )
        .expect("view");
    let bravo = vault
        .create_object(SPACE, ObjectType::Task, "Bravo", None)
        .expect("bravo");
    vault
        .set_typed_property(
            &bravo.id,
            "status",
            PropertyValue::Select("Open".to_string()),
            true,
        )
        .expect("status");
    let hidden = vault
        .create_object(SPACE, ObjectType::Task, "Hidden", None)
        .expect("hidden");
    assert_eq!(
        hidden
            .public_properties
            .get("status")
            .and_then(PropertyValue::as_text),
        Some("Backlog")
    );
    tick();
    let alpha = vault
        .create_object(SPACE, ObjectType::Task, "Alpha", None)
        .expect("alpha");
    assert!(bravo.created_at < alpha.created_at);
    vault
        .set_typed_property(
            &alpha.id,
            "status",
            PropertyValue::Select("Open".to_string()),
            true,
        )
        .expect("status");
    let path = dir.path().join("open-tasks.csv");
    let exported = vault
        .export_view_spreadsheet(&view.view_id, &path, Some(&cap))
        .expect("export");
    let on_disk = std::fs::read_to_string(&path).expect("read spreadsheet");
    assert_eq!(exported.body, on_disk);
    assert_eq!(exported.columns, columns);
    assert_eq!(exported.rows, 2);
    assert_eq!(on_disk, "title,status\nBravo,Open\nAlpha,Open");
    assert!(!on_disk.contains("Hidden"));
    let summary = "file:csv|rows:2|cols:title,status|order:Bravo,Alpha".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                spreadsheet: summary,
                ..Sprint28Surface::default()
            },
            "CVS.QRY.320.201.DSK",
            &expected,
        )
    });
}
