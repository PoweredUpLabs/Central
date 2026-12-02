//! Dewey: `ENG.VLT.260.201.COR` — readable history that can restore forward.

use db_core::{ObjectType, PropertyValue, QueryCapability, VaultManager};

fn object_name(vault: &VaultManager, space_id: &str, object_id: &str) -> String {
    let docs = vault
        .query_objects(space_id, None, &[], Some(&QueryCapability::owner()))
        .unwrap();
    let doc = docs.iter().find(|doc| doc.id == object_id).unwrap();
    doc.public_properties
        .get("name")
        .and_then(PropertyValue::as_text)
        .unwrap_or("")
        .to_string()
}

#[test]
fn eng_vlt_260_201_readable_history_restores_forward() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = vault.create_space("History", true).unwrap();
    let note = vault
        .create_object(&space.space_id, ObjectType::Note, "Log", None)
        .unwrap();
    vault
        .set_object_property(&note.id, "name", "text", "Alpha", true)
        .unwrap();
    vault
        .set_object_property(&note.id, "name", "text", "Beta", true)
        .unwrap();

    let history = vault.list_object_history(&note.id).unwrap();
    assert!(history.len() >= 3);
    let alpha = history
        .iter()
        .find(|revision| revision.summary.contains("Alpha"))
        .expect("alpha revision");
    let beta = history
        .iter()
        .find(|revision| revision.summary.contains("Beta"))
        .expect("beta revision");
    assert!(alpha.summary.contains("Changed name"));
    assert!(beta.summary.contains("Changed name"));
    assert!(alpha.index < beta.index);
    assert!(!alpha.summary.contains("automerge"));

    vault
        .restore_object_history(&note.id, &alpha.revision_id)
        .unwrap();
    assert_eq!(object_name(&vault, &space.space_id, &note.id), "Alpha");
    let kept = vault.list_object_history(&note.id).unwrap();
    assert!(kept
        .iter()
        .any(|revision| revision.revision_id == beta.revision_id));

    vault.restore_object_history_forward(&note.id).unwrap();
    assert_eq!(object_name(&vault, &space.space_id, &note.id), "Beta");
}
