//! Dewey: `ENG.VLT.230.207.COR`
//! Setting a multi-value property back to one value keeps the stored extras.
//! The row shows the first value with a count.

use db_core::sprint22::collapsed_from_doc;
use db_core::{ObjectType, PropertyValue, QueryCapability, VaultManager};

#[test]
fn eng_vlt_230_207_multi_value_keeps_extras_and_shows_count() {
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    let owner = QueryCapability::owner();
    let task = vault
        .create_object(space, ObjectType::Task, "Paint", Some("Todo"))
        .expect("task");
    vault
        .set_typed_property(
            &task.id,
            "tags",
            PropertyValue::MultiSelect(vec![
                "red".to_string(),
                "green".to_string(),
                "blue".to_string(),
            ]),
            true,
        )
        .expect("tags");

    let collapsed = vault
        .collapse_multi_value(&task.id, "tags", "green")
        .expect("collapse");
    assert_eq!(collapsed.shown, "green");
    assert_eq!(collapsed.count, 3);
    assert_eq!(
        collapsed.extras,
        vec!["red".to_string(), "blue".to_string()]
    );
    assert_eq!(
        collapsed.stored,
        vec!["green".to_string(), "red".to_string(), "blue".to_string()]
    );
    assert_eq!(collapsed.label(), "green|count:3|extras:red,blue");

    let rows = vault
        .query_objects(space, Some(&ObjectType::Task), &[], Some(&owner))
        .expect("query");
    let row = rows.iter().find(|doc| doc.id == task.id).expect("row");
    assert_eq!(
        row.public_properties.get("tags"),
        Some(&PropertyValue::MultiSelect(vec![
            "green".to_string(),
            "red".to_string(),
            "blue".to_string(),
        ]))
    );
    let shown = collapsed_from_doc(row, "tags").expect("marked single row");
    assert_eq!(shown.label(), collapsed.label());
    assert!(vault
        .query_objects(space, Some(&ObjectType::Task), &[], None)
        .expect("no capability")
        .is_empty());
}
