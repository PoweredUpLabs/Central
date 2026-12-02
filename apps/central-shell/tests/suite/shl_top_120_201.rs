//! Dewey: `SHL.TOP.120.201.DSK` — save the current search as a new or existing collection.

use db_core::{ObjectType, PropertyValue, QueryCapability, VaultManager};
use ui_bridge::{apply_search_intent, SearchIntent, SearchPaletteState};

pub fn shl_top_120_201_save_search_as_collection() {
    let cap = QueryCapability::owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";

    let meadow = vault
        .create_object(space, ObjectType::Note, "Meadow walk", None)
        .expect("meadow");
    vault
        .set_typed_property(
            &meadow.id,
            "body",
            PropertyValue::Text("quiet path".into()),
            true,
        )
        .expect("body");
    let ridge = vault
        .create_object(space, ObjectType::Note, "Ridge", None)
        .expect("ridge");
    vault
        .append_body_block(&ridge.id, "across the meadow")
        .expect("block");
    let _other = vault
        .create_object(space, ObjectType::Note, "Harbor", None)
        .expect("harbor");

    let mut state = SearchPaletteState {
        filter_space: space.into(),
        query: "meadow".into(),
        ..SearchPaletteState::default()
    };
    apply_search_intent(
        &vault,
        &mut state,
        SearchIntent::SetQuery("meadow".into()),
        &cap,
    )
    .expect("query");
    apply_search_intent(
        &vault,
        &mut state,
        SearchIntent::SaveSearchAsCollection {
            title: "Meadows".into(),
            collection_id: None,
        },
        &cap,
    )
    .expect("save new");
    assert!(!state.save_collection_id.is_empty());
    let created_id = state.save_collection_id.clone();
    let members = vault
        .collection_members(&created_id, Some(&cap))
        .expect("members");
    assert_eq!(members.len(), 2);

    let _night = vault
        .create_object(space, ObjectType::Note, "Meadow night", None)
        .expect("night");
    apply_search_intent(
        &vault,
        &mut state,
        SearchIntent::SetQuery("meadow".into()),
        &cap,
    )
    .expect("requery");
    apply_search_intent(
        &vault,
        &mut state,
        SearchIntent::SaveSearchAsCollection {
            title: "Meadows".into(),
            collection_id: Some(created_id.clone()),
        },
        &cap,
    )
    .expect("save existing");
    assert_eq!(state.save_collection_id, created_id);
    let members = vault
        .collection_members(&created_id, Some(&cap))
        .expect("members");
    assert_eq!(members.len(), 3);
}
