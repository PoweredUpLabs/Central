//! Dewey: `ENG.VLT.290.201.COR` — deleting type/parent can move dependents to bin.

use db_core::{DependentDisposition, ObjectType, PropertyValue, VaultManager};

#[test]
fn eng_vlt_290_201_deleting_type_or_parent_can_move_dependents_to_bin() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";

    let parent = vault
        .create_object(space, ObjectType::Page, "Parent", None)
        .unwrap();
    let child = vault
        .create_object(space, ObjectType::Page, "Child", None)
        .unwrap();
    vault
        .set_typed_property(
            &child.id,
            "parent",
            PropertyValue::Relation(parent.id.clone()),
            true,
        )
        .unwrap();

    let kept = vault
        .delete_parent_with_dependents(&parent.id, DependentDisposition::Keep)
        .unwrap();
    assert!(kept.is_empty() || kept == vec![parent.id.clone()] || !kept.contains(&child.id));
    // Parent binned; child stays.
    assert!(vault
        .list_bin_items(space)
        .unwrap()
        .iter()
        .any(|entry| entry.object_id == parent.id));
    assert!(vault.get_object(&child.id).unwrap().is_some());
    let child_still = vault.get_object(&child.id).unwrap().unwrap();
    assert!(
        !vault
            .list_bin_items(space)
            .unwrap()
            .iter()
            .any(|entry| entry.object_id == child.id),
        "child must stay when disposition is Keep"
    );
    assert_eq!(child_still.title(), "Child");

    let parent2 = vault
        .create_object(space, ObjectType::Page, "Parent2", None)
        .unwrap();
    let child2 = vault
        .create_object(space, ObjectType::Page, "Child2", None)
        .unwrap();
    vault
        .set_typed_property(
            &child2.id,
            "parent",
            PropertyValue::Relation(parent2.id.clone()),
            true,
        )
        .unwrap();
    let moved = vault
        .delete_parent_with_dependents(&parent2.id, DependentDisposition::MoveToBin)
        .unwrap();
    assert!(moved.contains(&parent2.id));
    assert!(moved.contains(&child2.id));

    vault
        .create_custom_type(space, "Vendor", Vec::new())
        .unwrap();
    let vendor = vault
        .create_object(
            space,
            ObjectType::Custom("vendor".to_string()),
            "Northwind",
            None,
        )
        .unwrap();
    let binned_types = vault
        .delete_type_with_dependents(space, "vendor", DependentDisposition::MoveToBin)
        .unwrap();
    assert!(binned_types.contains(&vendor.id));
}
