//! Dewey: `ENG.VLT.230.201.COR` — a template is an object of its target type, filed in a
//! hidden template collection and left out of ordinary queries.

use std::collections::BTreeMap;

use db_core::{
    library::hidden_template_collection_id, ObjectType, PropertyValue, QueryCapability,
    VaultManager, SYSTEM_ROLE_KEY, TEMPLATE_COLLECTION_ROLE,
};

fn notes(value: &str) -> BTreeMap<String, PropertyValue> {
    let mut content = BTreeMap::new();
    content.insert("notes".to_string(), PropertyValue::Text(value.to_string()));
    content
}

#[test]
fn eng_vlt_230_201_template_is_target_type_hidden_from_ordinary_queries() {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    let owner = QueryCapability::owner();

    let template = vault
        .create_type_template(space, "task", "Standup", notes("Bring notes"), false)
        .expect("type template");
    let ship = vault
        .create_object(space, ObjectType::Task, "Ship", None)
        .expect("ordinary task");
    let legacy = vault
        .save_template_bytes(space, None, "Legacy", "task", b"blocks".to_vec())
        .expect("sprint 7 template");

    assert_eq!(template.object_type, ObjectType::Task);
    assert_ne!(template.object_type, ObjectType::Template);
    assert_eq!(legacy.object_type, ObjectType::Template);

    let collection_id = hidden_template_collection_id(space);
    let collection = vault
        .get_object(&collection_id)
        .expect("collection read")
        .expect("hidden template collection");
    assert_eq!(collection.object_type, ObjectType::Collection);
    assert_eq!(
        collection
            .public_properties
            .get(SYSTEM_ROLE_KEY)
            .and_then(PropertyValue::as_text),
        Some(TEMPLATE_COLLECTION_ROLE)
    );

    let filings = vault.filings_for_object(&template.id).expect("filings");
    assert_eq!(filings.len(), 1);
    assert_eq!(filings[0].collection_id, collection_id);
    assert_eq!(
        filings[0]
            .values
            .get("role")
            .and_then(PropertyValue::as_text),
        Some("template")
    );

    let tasks = vault
        .query_objects(space, Some(&ObjectType::Task), &[], Some(&owner))
        .expect("task query");
    assert!(tasks.iter().any(|doc| doc.id == ship.id));
    assert!(tasks.iter().all(|doc| doc.id != template.id));

    let all = vault
        .query_objects(space, None, &[], Some(&owner))
        .expect("space query");
    assert!(all.iter().all(|doc| doc.id != template.id));
    assert!(all.iter().all(|doc| doc.id != collection_id));

    let collections = vault
        .query_objects(space, Some(&ObjectType::Collection), &[], Some(&owner))
        .expect("collection query");
    assert!(collections.iter().all(|doc| doc.id != collection_id));

    let listed = vault
        .list_type_templates(space, "task", &owner)
        .expect("template list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, template.id);
    assert_eq!(listed[0].title(), "Standup");

    let legacy_rows = vault
        .query_objects(space, Some(&ObjectType::Template), &[], Some(&owner))
        .expect("legacy template query");
    assert!(legacy_rows.iter().any(|doc| doc.id == legacy.id));
}
