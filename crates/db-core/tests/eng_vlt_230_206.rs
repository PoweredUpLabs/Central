//! Dewey: `ENG.VLT.230.206.COR` — values stay stored when a type changes or a
//! collection is removed, and they show again when that schema returns.

use db_core::{
    LibraryPropertyDraft, ObjectType, PropertyFormat, PropertyValue, VaultManager,
};
use std::collections::BTreeMap;

fn draft(name: &str, type_key: &str) -> LibraryPropertyDraft {
    LibraryPropertyDraft {
        name: name.to_string(),
        format: PropertyFormat::Text,
        options: Vec::new(),
        date_includes_time: false,
        relation_type_keys: Vec::new(),
        display_format: None,
        type_keys: vec![type_key.to_string()],
    }
}

#[test]
fn eng_vlt_230_206_values_return_when_schema_returns() {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";

    vault
        .define_library_property(space, draft("Genre", "note"))
        .expect("genre");
    let note = vault
        .create_object(space, ObjectType::Note, "Field journal", None)
        .expect("note");
    vault
        .set_property_value(
            &note.id,
            "genre",
            PropertyValue::Text("field".into()),
            true,
        )
        .expect("set genre");

    let as_task = vault
        .change_type_retain_values(&note.id, ObjectType::Task)
        .expect("change to task");
    assert_eq!(as_task.type_key, "task");
    assert!(!as_task.visible.contains_key("genre"));
    assert_eq!(
        as_task.stored.get("genre"),
        Some(&PropertyValue::Text("field".into()))
    );
    let stored = vault.get_object(&note.id).expect("doc").expect("note");
    assert_eq!(
        stored.public_properties.get("genre"),
        Some(&PropertyValue::Text("field".into()))
    );

    let as_note = vault
        .change_type_retain_values(&note.id, ObjectType::Note)
        .expect("change back");
    assert_eq!(
        as_note.visible.get("genre"),
        Some(&PropertyValue::Text("field".into()))
    );

    let collection = vault
        .create_collection(space, "Reading")
        .expect("collection");
    let mut values = BTreeMap::new();
    values.insert("shelf".to_string(), PropertyValue::Text("north".into()));
    vault
        .file_object_in_collection(&collection.id, &note.id, values)
        .expect("file");

    let filed = vault.schema_value_view(&note.id).expect("filed view");
    assert_eq!(filed.visible_collections.len(), 1);
    assert_eq!(
        filed.visible_collections[0].values.get("shelf"),
        Some(&PropertyValue::Text("north".into()))
    );

    vault
        .remove_collection_retain_values(&collection.id)
        .expect("remove collection");
    let hidden = vault.schema_value_view(&note.id).expect("hidden view");
    assert!(hidden.visible_collections.is_empty());
    assert_eq!(hidden.stored_collections.len(), 1);
    assert_eq!(
        hidden.stored_collections[0].values.get("shelf"),
        Some(&PropertyValue::Text("north".into()))
    );

    vault
        .restore_collection_schema(&collection.id)
        .expect("restore collection");
    let shown = vault.schema_value_view(&note.id).expect("shown view");
    assert_eq!(shown.visible_collections.len(), 1);
    assert_eq!(
        shown.visible_collections[0].values.get("shelf"),
        Some(&PropertyValue::Text("north".into()))
    );
    assert_eq!(
        shown.visible.get("genre"),
        Some(&PropertyValue::Text("field".into()))
    );
}
