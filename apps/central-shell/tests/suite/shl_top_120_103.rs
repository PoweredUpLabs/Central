//! Dewey: `SHL.TOP.120.103.DSK` — search every readable Space.

use db_core::{ObjectType, QueryCapability, SearchOpts, VaultManager};
use ui_bridge::{apply_search_intent, SearchIntent, SearchPaletteState};

pub fn shl_top_120_103_search_every_space_then_one_author() {
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let personal = "space-personal-vault";
    let shared = vault.create_space("Shared Lab", false).expect("space");

    for i in 0..25 {
        vault
            .create_object(
                personal,
                ObjectType::Note,
                &format!("Personal {i:02}"),
                None,
            )
            .expect("p");
        vault
            .create_object(
                &shared.space_id,
                ObjectType::Note,
                &format!("Shared {i:02}"),
                None,
            )
            .expect("s");
    }
    vault
        .create_object(personal, ObjectType::Note, "Cross space alpha", None)
        .expect("a");
    vault
        .create_object(&shared.space_id, ObjectType::Note, "Cross space beta", None)
        .expect("b");

    let all = vault
        .search(
            "Cross space",
            SearchOpts::default(),
            Some(&QueryCapability::owner()),
        )
        .expect("all spaces");
    assert!(
        all.len() >= 2,
        "cross-space search should return both: {all:?}"
    );

    let mut state = SearchPaletteState::default();
    apply_search_intent(
        &vault,
        &mut state,
        SearchIntent::SetQuery("Cross space".into()),
        &QueryCapability::owner(),
    )
    .expect("palette");
    apply_search_intent(
        &vault,
        &mut state,
        SearchIntent::SetSpaceFilter(shared.space_id.clone()),
        &QueryCapability::owner(),
    )
    .expect("filter space");
    assert!(
        state.hits.iter().all(|h| h.space_id == shared.space_id),
        "space filter should narrow palette: {:?}",
        state.hits
    );
}
