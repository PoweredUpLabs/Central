//! Dewey: `SHL.TOP.120.102.DSK` — search leads with titles, then a snippet.

use db_core::{ObjectType, QueryCapability, SearchOpts, VaultManager};
use ui_bridge::{apply_search_intent, SearchIntent, SearchPaletteState};

pub fn shl_top_120_102_search_leads_with_title_then_snippet() {
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    for i in 0..50 {
        let title = format!("Corpus {i:02}");
        vault
            .create_object(space, ObjectType::Note, &title, None)
            .expect("seed");
    }
    let titled = vault
        .create_object(space, ObjectType::Note, "Alpha beacon", None)
        .expect("title hit");
    let body = vault
        .create_object(space, ObjectType::Note, "Other page", None)
        .expect("body hit");
    vault
        .append_body_block(&body.id, "mentions alpha in the body")
        .expect("body");

    let hits = vault
        .search(
            "alpha",
            SearchOpts {
                space_id: Some(space.into()),
                ..SearchOpts::default()
            },
            Some(&QueryCapability::owner()),
        )
        .expect("search");
    assert!(hits.len() >= 2);
    assert_eq!(hits[0].object_id, titled.id, "title hit ranks first");
    assert!(hits[0].block_id.is_none());
    let body_hit = hits.iter().find(|h| h.object_id == body.id).expect("body");
    assert!(body_hit.block_id.is_some() || body_hit.snippet.to_lowercase().contains("alpha"));

    let mut state = SearchPaletteState::default();
    apply_search_intent(
        &vault,
        &mut state,
        SearchIntent::SetQuery("alpha".into()),
        &QueryCapability::owner(),
    )
    .expect("palette");
    assert!(state.hits[0].is_title_hit || state.hits[0].object_id == titled.id);
}
