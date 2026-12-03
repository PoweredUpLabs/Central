//! Dewey: `CVS.SCM.260.203.DSK` — one collection is the object's primary face in search and in the graph.

use db_core::{ObjectType, VaultManager};

const SPACE: &str = "space-personal-vault";

fn owner() -> db_core::QueryCapability {
    db_core::QueryCapability::owner()
}

pub fn cvs_scm_260_203_one_collection_is_the_primary_face() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let whiskers = vault
        .create_object(SPACE, ObjectType::Note, "Whiskers", None)
        .expect("note");
    let cats = vault
        .create_collection_object(SPACE, "Cats", std::slice::from_ref(&whiskers.id))
        .expect("cats");
    let dogs = vault
        .create_collection_object(SPACE, "Dogs", std::slice::from_ref(&whiskers.id))
        .expect("dogs");
    vault
        .set_primary_collection(&whiskers.id, &cats.id, Some(&cap))
        .expect("primary");
    let search = vault
        .search_primary_faces(SPACE, "whiskers", Some(&cap))
        .expect("search");
    assert_eq!(search.len(), 1);
    assert_eq!(search[0].object_id, whiskers.id);
    assert_eq!(search[0].collection_id, cats.id);
    assert_eq!(search[0].collection_title, "Cats");
    assert_ne!(search[0].collection_id, dogs.id);
    let graph = vault.graph_primary_faces(SPACE, Some(&cap)).expect("graph");
    let face = graph
        .iter()
        .find(|face| face.object_id == whiskers.id)
        .expect("face");
    assert_eq!(face.collection_id, cats.id);
    assert_eq!(face.collection_title, search[0].collection_title);
    assert_ne!(face.collection_title, "Dogs");
}
