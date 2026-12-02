//! Dewey: `CVS.BLK.150.201.DSK` — link two objects from the menu or the graph without inserting a block.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::sprint28::LinkOrigin;
use db_core::{ObjectType, VaultManager};
use support::{drive, owner, show, SPACE};

pub fn cvs_blk_150_201_link_two_objects_without_inserting_a_block() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let menu_source = vault
        .create_object(SPACE, ObjectType::Note, "Menu source", None)
        .expect("menu source");
    let menu_target = vault
        .create_object(SPACE, ObjectType::Note, "Menu target", None)
        .expect("menu target");
    let graph_source = vault
        .create_object(SPACE, ObjectType::Note, "Graph source", None)
        .expect("graph source");
    let graph_target = vault
        .create_object(SPACE, ObjectType::Note, "Graph target", None)
        .expect("graph target");
    let from_menu = vault
        .link_without_block(
            &menu_source.id,
            &menu_target.id,
            LinkOrigin::Menu,
            Some(&cap),
        )
        .expect("menu");
    let from_graph = vault
        .link_without_block(
            &graph_source.id,
            &graph_target.id,
            LinkOrigin::Graph,
            Some(&cap),
        )
        .expect("graph");
    assert_eq!(from_menu.origin, "menu");
    assert_eq!(from_graph.origin, "graph");
    assert!(from_menu.edge_present && from_graph.edge_present);
    assert!(!from_menu.inserted_block && !from_graph.inserted_block);
    assert_eq!(from_menu.blocks_before, from_menu.blocks_after);
    assert_eq!(from_graph.blocks_before, from_graph.blocks_after);
    for id in [&menu_source.id, &graph_source.id] {
        let doc = vault.get_object(id).expect("load").expect("doc");
        assert!(doc.public_properties.get("inline_block").is_none());
    }
    let summary = "menu:edge|graph:edge|blocks:unchanged".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                bare_link: summary,
                ..Sprint28Surface::default()
            },
            "CVS.BLK.150.201.DSK",
            &expected,
        )
    });
}
