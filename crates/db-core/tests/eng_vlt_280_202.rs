//! Dewey: `ENG.VLT.280.202.COR` — copy/move objects into another space.

use db_core::{ObjectType, PropertyValue, QueryCapability, SpaceTransferMode, VaultManager};

#[test]
fn eng_vlt_280_202_copy_move_objects_into_another_space() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let source = vault.create_space("Source", true).unwrap();

    let a = vault
        .create_object(&source.space_id, ObjectType::Page, "Alpha", None)
        .unwrap();
    let b = vault
        .create_object(&source.space_id, ObjectType::Page, "Beta", None)
        .unwrap();
    vault
        .set_typed_property(
            &a.id,
            "links",
            PropertyValue::MultiSelect(vec![b.id.clone()]),
            true,
        )
        .unwrap();
    vault
        .set_typed_property(
            &b.id,
            "parent",
            PropertyValue::Relation(a.id.clone()),
            true,
        )
        .unwrap();

    let (new_space, copied) = vault
        .create_space_with_import(
            "Imported",
            true,
            &[a.id.clone(), b.id.clone()],
            SpaceTransferMode::Copy,
        )
        .unwrap();
    assert_eq!(copied.len(), 2);
    assert_ne!(copied[0].id, a.id);
    let alpha = copied.iter().find(|doc| doc.title() == "Alpha").unwrap();
    let beta = copied.iter().find(|doc| doc.title() == "Beta").unwrap();
    match alpha.public_properties.get("links") {
        Some(PropertyValue::MultiSelect(links)) => {
            assert_eq!(links, &vec![beta.id.clone()]);
        }
        other => panic!("expected rewritten links, got {other:?}"),
    }
    assert_eq!(
        beta.public_properties.get("parent"),
        Some(&PropertyValue::Relation(alpha.id.clone()))
    );

    let pages = vault
        .query_objects(
            &new_space.space_id,
            Some(&ObjectType::Page),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert_eq!(pages.len(), 2);

    let target = vault.create_space("Target", true).unwrap();
    let moved = vault
        .transfer_objects_to_space(
            &[a.id.clone()],
            &target.space_id,
            SpaceTransferMode::Move,
        )
        .unwrap();
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0].id, a.id);
    assert_eq!(moved[0].space_id, target.space_id);
}
