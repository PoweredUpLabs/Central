//! Dewey: `SHL.TOP.120.201.DSK` — save the current search as a new or existing collection.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::{ObjectType, PropertyValue, VaultManager};
use support::{drive, owner, show, SPACE};

pub fn shl_top_120_201_save_current_search_as_new_or_existing_collection() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let meadow = vault
        .create_object(SPACE, ObjectType::Note, "Meadow walk", None)
        .expect("meadow");
    vault
        .set_typed_property(
            &meadow.id,
            "body",
            PropertyValue::Text("quiet path".to_string()),
            true,
        )
        .expect("body");
    let ridge = vault
        .create_object(SPACE, ObjectType::Note, "Ridge", None)
        .expect("ridge");
    vault
        .append_body_block(&ridge.id, "across the meadow")
        .expect("block");
    let other = vault
        .create_object(SPACE, ObjectType::Note, "Harbor", None)
        .expect("harbor");
    let created = vault
        .save_search_as_collection(SPACE, "meadow", None, "Meadows", Some(&cap))
        .expect("new collection");
    assert!(created.created);
    assert_eq!(created.title, "Meadows");
    assert_eq!(
        created.member_titles,
        vec!["Meadow walk".to_string(), "Ridge".to_string()]
    );
    assert!(!created.member_ids.iter().any(|id| id == &other.id));
    let _night = vault
        .create_object(SPACE, ObjectType::Note, "Meadow night", None)
        .expect("night");
    let updated = vault
        .save_search_as_collection(
            SPACE,
            "meadow",
            Some(&created.collection_id),
            "Meadows",
            Some(&cap),
        )
        .expect("existing");
    assert!(!updated.created);
    assert_eq!(updated.collection_id, created.collection_id);
    assert_eq!(
        updated.member_titles,
        vec![
            "Meadow night".to_string(),
            "Meadow walk".to_string(),
            "Ridge".to_string()
        ]
    );
    let members = vault
        .collection_members(&updated.collection_id, Some(&cap))
        .expect("members");
    assert_eq!(members.len(), 3);
    let summary = "new:Meadow walk,Ridge|existing:Meadow night,Meadow walk,Ridge".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                saved_search: summary,
                ..Sprint28Surface::default()
            },
            "SHL.TOP.120.201.DSK",
            &expected,
        )
    });
}
