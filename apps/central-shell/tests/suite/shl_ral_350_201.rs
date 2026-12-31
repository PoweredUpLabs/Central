//! Dewey: `SHL.RAL.350.201.DSK` — bento kinds open targets (sprint 51 rebind).

use db_core::{ObjectType, SidebarBentoKind, VaultManager};
use ui_bridge::{SidebarIntent, UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

pub fn shl_ral_350_201_sidebar_bentos_open_link_tree_or_list() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let daily = vault
        .create_object(SPACE, ObjectType::Note, "Daily", None)
        .unwrap();
    for title in ["Alpha", "Bravo", "Charlie", "Delta"] {
        vault
            .create_object(SPACE, ObjectType::Note, title, None)
            .unwrap();
    }
    vault
        .create_object_with_id("page-guides", SPACE, ObjectType::Page, "Guides", None)
        .unwrap();
    vault
        .create_object_with_id("page-setup", SPACE, ObjectType::Page, "Setup", None)
        .unwrap();
    vault
        .set_wiki_placement("page-guides", "", 0, true)
        .unwrap();
    vault
        .set_wiki_placement("page-setup", "page-guides", 0, false)
        .unwrap();
    let bentos = [
        (
            "bento-single",
            "Daily link",
            SidebarBentoKind::SingleLink,
            daily.id.as_str(),
        ),
        (
            "bento-tree",
            "Page tree",
            SidebarBentoKind::Tree,
            "page-guides",
        ),
        (
            "bento-short",
            "Short notes",
            SidebarBentoKind::ShortList,
            "note",
        ),
        (
            "bento-compact",
            "Compact notes",
            SidebarBentoKind::CompactList,
            "note",
        ),
        ("bento-type", "Tasks", SidebarBentoKind::TypeDefault, "task"),
    ];
    for (index, (id, title, kind, target)) in bentos.into_iter().enumerate() {
        vault
            .upsert_sidebar_bento(SPACE, id, title, kind, target, index as i64)
            .unwrap();
    }

    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    assert!(
        snapshot
            .sidebar_session
            .bento_kinds_digest
            .contains("ready:"),
        "{}",
        snapshot.sidebar_session.bento_kinds_digest
    );

    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::OpenBento {
            bento_id: "bento-single".into(),
        }),
    );
    assert!(
        snapshot.sidebar_session.opened_bento.contains("Daily"),
        "{}",
        snapshot.sidebar_session.opened_bento
    );
}
