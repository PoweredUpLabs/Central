//! Dewey: `CVS.QRY.280.202.DSK` — dropping an object onto a view writes the properties that view filters on.

use db_core::{FilterOperator, FilterPredicate, ObjectType, PropertyValue, VaultManager};

const SPACE: &str = "space-personal-vault";

fn owner() -> db_core::QueryCapability {
    db_core::QueryCapability::owner()
}

pub fn cvs_qry_280_202_drop_onto_view_writes_filtered_properties() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let filters = vec![
        FilterPredicate {
            property_key: "status".to_string(),
            operator: FilterOperator::Eq,
            value: PropertyValue::Select("Done".to_string()),
        },
        FilterPredicate {
            property_key: "priority".to_string(),
            operator: FilterOperator::Eq,
            value: PropertyValue::Select("High".to_string()),
        },
    ];
    let view = vault
        .save_sprint28_view(
            SPACE,
            None,
            "Done",
            Some(&ObjectType::Task),
            &filters,
            &[],
            &[],
        )
        .expect("view");
    let task = vault
        .create_object(SPACE, ObjectType::Task, "File the receipt", None)
        .expect("task");
    assert_eq!(
        task.public_properties
            .get("status")
            .and_then(PropertyValue::as_text),
        Some("Backlog")
    );
    let dropped = vault
        .drop_object_onto_view(&task.id, &view.view_id, Some(&cap))
        .expect("drop");
    assert!(dropped.visible);
    assert_eq!(
        dropped.written,
        vec!["status".to_string(), "priority".to_string()]
    );
    let stored = vault.get_object(&task.id).expect("load").expect("task");
    assert_eq!(stored.title(), "File the receipt");
    assert_eq!(
        stored
            .public_properties
            .get("status")
            .and_then(PropertyValue::as_text),
        Some("Done")
    );
    assert_eq!(
        stored
            .public_properties
            .get("priority")
            .and_then(PropertyValue::as_text),
        Some("High")
    );
}
