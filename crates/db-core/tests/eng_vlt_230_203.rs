//! Dewey: `ENG.VLT.230.203.COR` — an object has one type and may be filed under many
//! collections. Each collection adds its own property values.

use std::collections::BTreeMap;

use db_core::{ObjectType, PropertyValue, QueryCapability, VaultManager};

fn lane(value: &str) -> BTreeMap<String, PropertyValue> {
    let mut values = BTreeMap::new();
    values.insert("lane".to_string(), PropertyValue::Text(value.to_string()));
    values
}

#[test]
fn eng_vlt_230_203_one_type_many_collection_values() {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    let owner = QueryCapability::owner();

    let task = vault
        .create_object(space, ObjectType::Task, "Shared", None)
        .expect("task");
    let sprint = vault.create_collection(space, "Sprint").expect("sprint");
    let archive = vault.create_collection(space, "Archive").expect("archive");
    assert_eq!(sprint.object_type, ObjectType::Collection);
    assert_eq!(archive.object_type, ObjectType::Collection);

    vault
        .file_object_in_collection(&sprint.id, &task.id, lane("Now"))
        .expect("file sprint");
    vault
        .file_object_in_collection(&archive.id, &task.id, lane("Later"))
        .expect("file archive");

    let loaded = vault.get_object(&task.id).expect("read").expect("task");
    assert_eq!(loaded.object_type, ObjectType::Task);
    assert!(!loaded.public_properties.contains_key("lane"));
    assert!(!loaded.private_properties.contains_key("lane"));

    let filings = vault.filings_for_object(&task.id).expect("filings");
    assert_eq!(filings.len(), 2);
    let sprint_value = filings
        .iter()
        .find(|filing| filing.collection_id == sprint.id)
        .expect("sprint filing");
    let archive_value = filings
        .iter()
        .find(|filing| filing.collection_id == archive.id)
        .expect("archive filing");
    assert_eq!(
        sprint_value
            .values
            .get("lane")
            .and_then(PropertyValue::as_text),
        Some("Now")
    );
    assert_eq!(
        archive_value
            .values
            .get("lane")
            .and_then(PropertyValue::as_text),
        Some("Later")
    );

    let tasks = vault
        .query_objects(space, Some(&ObjectType::Task), &[], Some(&owner))
        .expect("query");
    assert_eq!(tasks.iter().filter(|doc| doc.id == task.id).count(), 1);
    assert_eq!(tasks[0].object_type, ObjectType::Task);
}
