//! Dewey: `SHL.TOP.120.302.DSK` — choosing a body hit opens the object at the matching block.

use db_core::{ObjectType, QueryCapability, SearchOpts, VaultManager};
use ui_bridge::{apply_search_intent, SearchIntent, SearchPaletteState};

pub fn shl_top_120_302_body_hit_opens_block() {
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    let note = vault
        .create_object(space, ObjectType::Note, "Quiet title", None)
        .expect("note");
    vault
        .append_body_block(&note.id, "open the matching-block phrase here")
        .expect("body");

    let hits = vault
        .search(
            "matching-block",
            SearchOpts {
                space_id: Some(space.into()),
                ..SearchOpts::default()
            },
            Some(&QueryCapability::owner()),
        )
        .expect("search");
    let hit = hits
        .iter()
        .find(|h| h.object_id == note.id)
        .expect("body hit");
    assert!(
        hit.block_id.is_some(),
        "body hit should carry a block id: {hit:?}"
    );
    assert!(hit.snippet.to_lowercase().contains("matching-block"));

    let mut state = SearchPaletteState::default();
    apply_search_intent(
        &vault,
        &mut state,
        SearchIntent::SetQuery("matching-block".into()),
        &QueryCapability::owner(),
    )
    .expect("palette");
    apply_search_intent(
        &vault,
        &mut state,
        SearchIntent::OpenSelected { beside: false },
        &QueryCapability::owner(),
    )
    .expect("open");
    assert_eq!(state.open_object_id, note.id);
    assert_eq!(
        state.open_block_id,
        hit.block_id.clone().unwrap_or_default()
    );
}
