//! Dewey: `CVS.QRY.250.203.DSK` — drag objects into a collection and reorder the members.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::joined_titles;
use db_core::{ObjectType, QueryCapability, VaultManager};
use support::{drive, show, SPACE};

pub fn cvs_qry_250_203_drag_into_collection_and_reorder() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    let apple = vault
        .create_object(SPACE, ObjectType::Task, "Apple", Some("Todo"))
        .expect("apple");
    let mango = vault
        .create_object(SPACE, ObjectType::Task, "Mango", Some("Todo"))
        .expect("mango");
    let pear = vault
        .create_object(SPACE, ObjectType::Task, "Pear", Some("Todo"))
        .expect("pear");
    let collection = vault
        .create_collection_object(SPACE, "Pins", &[])
        .expect("collection");
    let first = vault
        .place_collection_member(&collection.id, &mango.id, 0, Some(&owner))
        .expect("mango");
    assert_eq!(joined_titles(&first), "Mango");
    let second = vault
        .place_collection_member(&collection.id, &apple.id, 0, Some(&owner))
        .expect("apple");
    assert_eq!(joined_titles(&second), "Apple,Mango");
    let third = vault
        .place_collection_member(&collection.id, &pear.id, 0, Some(&owner))
        .expect("pear");
    assert_eq!(joined_titles(&third), "Pear,Apple,Mango");
    let reordered = vault
        .place_collection_member(&collection.id, &apple.id, 2, Some(&owner))
        .expect("reorder");
    assert_eq!(joined_titles(&reordered), "Pear,Mango,Apple");
    let summary = joined_titles(&reordered);
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                collection_order: summary,
                ..Sprint22Surface::default()
            },
            "CVS.QRY.250.203.DSK",
            &expected,
        )
    });
}
