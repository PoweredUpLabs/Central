//! Dewey: `CVS.QRY.010.203.DSK` — a new view copies the current view's filters, sorts, and columns.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::{
    FilterOperator, FilterPredicate, ObjectType, PropertyValue, SortOrder, SortRule, VaultManager,
};
use support::{drive, owner, show, SPACE};

pub fn cvs_qry_010_203_new_view_copies_filters_sorts_and_columns() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let _keep_owner = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let filters = vec![FilterPredicate {
        property_key: "status".to_string(),
        operator: FilterOperator::Eq,
        value: PropertyValue::Select("Open".to_string()),
    }];
    let sorts = vec![SortRule {
        property_key: "priority".to_string(),
        order: SortOrder::Desc,
    }];
    let columns = vec![
        "title".to_string(),
        "status".to_string(),
        "priority".to_string(),
    ];
    let source = vault
        .save_sprint28_view(
            SPACE,
            None,
            "Open tasks",
            Some(&ObjectType::Task),
            &filters,
            &sorts,
            &columns,
        )
        .expect("source");
    let copied = vault
        .copy_current_view(&source.view_id, "Open tasks copy")
        .expect("copy");
    assert_ne!(copied.view_id, source.view_id);
    assert_eq!(copied.filters, source.filters);
    assert_eq!(copied.sorts, source.sorts);
    assert_eq!(copied.columns, source.columns);
    let source_doc = vault
        .get_object(&source.view_id)
        .expect("source")
        .expect("source");
    let copy_doc = vault
        .get_object(&copied.view_id)
        .expect("copy")
        .expect("copy");
    let source_type = source_doc
        .public_properties
        .get("s28_target_type")
        .and_then(PropertyValue::as_text);
    let copy_type = copy_doc
        .public_properties
        .get("s28_target_type")
        .and_then(PropertyValue::as_text);
    assert_eq!(source_type, Some("task"));
    assert_eq!(copy_type, Some("task"));
    let summary = format!(
        "filters:{}|sorts:{}|columns:{}|same:no|type:task",
        copied.filters.len(),
        copied.sorts.len(),
        copied.columns.len()
    );
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                view_copy: summary,
                ..Sprint28Surface::default()
            },
            "CVS.QRY.010.203.DSK",
            &expected,
        )
    });
}
