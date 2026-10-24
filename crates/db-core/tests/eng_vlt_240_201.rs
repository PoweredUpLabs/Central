//! Dewey: `ENG.VLT.240.201.COR`
//! A query object evaluates a live source of types and properties.
//! A collection object stores an ordered membership list.

use db_core::{ObjectType, PropertyValue, QueryCapability, QuerySource, VaultManager};
use tempfile::tempdir;

fn space() -> &'static str {
    "space-personal-vault"
}

/// Dewey: `ENG.VLT.240.201.COR`
#[test]
fn eng_vlt_240_201_query_evaluates_live_source_collection_stores_order() {
    let dir = tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();

    let alpha = vault
        .create_object(space(), ObjectType::Task, "Alpha", Some("Todo"))
        .expect("alpha");
    let beta = vault
        .create_object(space(), ObjectType::Task, "Beta", Some("Todo"))
        .expect("beta");
    let note = vault
        .create_object(space(), ObjectType::Note, "Scratch", None)
        .expect("note");

    let source = QuerySource {
        types: vec![ObjectType::Task, ObjectType::Note],
        properties: vec!["status".to_string(), "priority".to_string()],
    };
    let query = vault
        .create_query_object(space(), "Open work", &source)
        .expect("query");
    assert_eq!(query.object_type, ObjectType::Query);
    assert!(!query.public_properties.contains_key("members"));

    let first = vault
        .evaluate_query_object(&query.id, Some(&owner))
        .expect("evaluate");
    assert_eq!(first.source, source);
    let titles = titles_of(&first.objects);
    assert!(titles.contains(&"Alpha".to_string()));
    assert!(titles.contains(&"Beta".to_string()));
    assert!(titles.contains(&"Scratch".to_string()));
    assert!(!titles.contains(&"Open work".to_string()));

    let hidden = vault
        .evaluate_query_object(&query.id, None)
        .expect("missing capability");
    assert!(hidden.objects.is_empty());
    assert_eq!(hidden.source.properties, source.properties);

    let stored_before = vault.get_object(&query.id).expect("query").expect("some");
    vault
        .set_object_property(&alpha.id, "status", "select", "Done", true)
        .expect("status");
    let gamma = vault
        .create_object(space(), ObjectType::Task, "Gamma", Some("Todo"))
        .expect("gamma");
    let stored_after = vault.get_object(&query.id).expect("query").expect("some");
    assert_eq!(
        stored_before.public_properties,
        stored_after.public_properties
    );
    assert_eq!(stored_before.updated_at, stored_after.updated_at);

    let live = vault
        .evaluate_query_object(&query.id, Some(&owner))
        .expect("live");
    let live_titles = titles_of(&live.objects);
    assert!(live_titles.contains(&"Gamma".to_string()));
    let alpha_now = live
        .objects
        .iter()
        .find(|doc| doc.id == alpha.id)
        .expect("alpha still live");
    assert_eq!(
        alpha_now.public_properties.get("status"),
        Some(&PropertyValue::Select("Done".to_string()))
    );

    let collection = vault
        .create_collection_object(space(), "Pinned", &[beta.id.clone(), alpha.id.clone()])
        .expect("collection");
    assert_eq!(collection.object_type, ObjectType::Collection);
    assert_eq!(
        collection.public_properties.get("members"),
        Some(&PropertyValue::MultiSelect(vec![
            beta.id.clone(),
            alpha.id.clone()
        ]))
    );

    let members = vault
        .collection_members(&collection.id, Some(&owner))
        .expect("members");
    assert_eq!(
        titles_of(&members),
        vec!["Beta".to_string(), "Alpha".to_string()]
    );
    assert!(vault
        .collection_members(&collection.id, None)
        .expect("no capability")
        .is_empty());

    vault
        .set_object_property(&beta.id, "title", "text", "Beta revised", true)
        .expect("touch beta");
    let after_touch = vault
        .collection_members(&collection.id, Some(&owner))
        .expect("order holds");
    assert_eq!(
        after_touch
            .iter()
            .map(|doc| doc.id.clone())
            .collect::<Vec<_>>(),
        vec![beta.id.clone(), alpha.id.clone()]
    );
    assert!(after_touch
        .iter()
        .all(|doc| doc.id != gamma.id && doc.id != note.id));

    let collection_doc = vault
        .get_object(&collection.id)
        .expect("col")
        .expect("some");
    assert_eq!(
        collection_doc.public_properties.get("members"),
        Some(&PropertyValue::MultiSelect(vec![
            beta.id.clone(),
            alpha.id.clone()
        ]))
    );

    vault
        .set_collection_order(&collection.id, &[alpha.id.clone(), beta.id.clone()])
        .expect("reorder");
    let reordered = vault
        .collection_members(&collection.id, Some(&owner))
        .expect("reordered");
    assert_eq!(
        reordered
            .iter()
            .map(|doc| doc.id.clone())
            .collect::<Vec<_>>(),
        vec![alpha.id.clone(), beta.id.clone()]
    );
}

fn titles_of(docs: &[db_core::ObjectDoc]) -> Vec<String> {
    docs.iter().map(|doc| doc.title().to_string()).collect()
}
