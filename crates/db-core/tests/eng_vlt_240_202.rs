//! Dewey: `ENG.VLT.240.202.COR`
//! A type can declare a record list that one query reads across every object of that type.

use db_core::sprint22::titles_of;
use db_core::{ObjectType, QueryCapability, VaultManager};

#[test]
fn eng_vlt_240_202_type_record_list_one_query() {
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    let owner = QueryCapability::owner();

    let declared = vault
        .declare_type_record_list(space, &ObjectType::Task, "checklist")
        .expect("declare");
    let query = vault
        .get_object(&declared.query_id)
        .expect("query")
        .expect("stored");
    assert_eq!(query.object_type, ObjectType::Query);
    assert_eq!(declared.list_key, "checklist");
    assert_eq!(declared.object_type, ObjectType::Task);

    let alpha = vault
        .create_object(space, ObjectType::Task, "Alpha", Some("Todo"))
        .expect("alpha");
    let beta = vault
        .create_object(space, ObjectType::Task, "Beta", Some("Todo"))
        .expect("beta");
    let note = vault
        .create_object(space, ObjectType::Note, "Side", None)
        .expect("note");

    vault
        .append_type_record(&alpha.id, "checklist", "Wash")
        .expect("wash");
    vault
        .append_type_record(&alpha.id, "checklist", "Dry")
        .expect("dry");
    vault
        .append_type_record(&beta.id, "checklist", "Fold")
        .expect("fold");
    vault
        .append_type_record(&note.id, "checklist", "Ignore")
        .expect("ignore");

    let rows = vault
        .read_type_record_list(&declared.query_id, Some(&owner))
        .expect("read");
    assert_eq!(
        titles_of(&rows),
        vec!["Wash".to_string(), "Dry".to_string(), "Fold".to_string()]
    );
    assert!(vault
        .read_type_record_list(&declared.query_id, None)
        .expect("no capability")
        .is_empty());

    let tasks = vault
        .query_objects(space, Some(&ObjectType::Task), &[], Some(&owner))
        .expect("tasks");
    let alpha_row = tasks.iter().find(|doc| doc.id == alpha.id).expect("alpha");
    match alpha_row.public_properties.get("checklist") {
        Some(db_core::PropertyValue::MultiSelect(ids)) => assert_eq!(ids.len(), 2),
        other => panic!("expected the stored record list, got {other:?}"),
    }
}
