//! Dewey: `CVS.QRY.270.101.DSK` — graph of links, including as a Space home.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::{click_label, label, show_sprint17, SPACE};
use db_core::{ObjectType, QueryCapability, VaultManager};

/// Dewey: `CVS.QRY.270.101.DSK`
pub fn cvs_qry_270_101_graph_of_links_including_space_home() {
    let dir = tempfile::tempdir().expect("vault dir");
    let path = dir.path().to_path_buf();
    let vault = VaultManager::init_or_load(&path).expect("vault");
    let owner = QueryCapability::owner();
    let atlas = vault
        .create_object(SPACE, ObjectType::Page, "Atlas", None)
        .expect("atlas");
    let beacon = vault
        .create_object(SPACE, ObjectType::Page, "Beacon", None)
        .expect("beacon");
    let _loose = vault
        .create_object(SPACE, ObjectType::Note, "Loose", None)
        .expect("loose");
    vault
        .set_object_links(&atlas.id, std::slice::from_ref(&beacon.id))
        .expect("link");
    let graph = vault.link_graph(SPACE, Some(&owner)).expect("graph");
    assert_eq!(graph.edges.len(), 1);
    assert_eq!(graph.edges[0].source_title, "Atlas");
    assert_eq!(graph.edges[0].target_title, "Beacon");
    assert!(vault.space_home_kind(SPACE).expect("home").is_none());

    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    let edges = graph.edges.clone();
    common::with_shell(move |window| async move {
        show_sprint17(&window);
        central_shell::publish_graph(&window, false, &edges);
        central_shell::wire_graph_home(&window, vault_ui, SPACE.to_string());
        let control = label(&window, "CVS.QRY.270.101.DSK");
        assert_eq!(control.len(), 1);
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("home:off|Atlas>Beacon")
        );
        assert!(control[0].size().height > 20.0);
        click_label(&window, "CVS.QRY.270.101.DSK").await;
        let control = label(&window, "CVS.QRY.270.101.DSK");
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("home:graph|Atlas>Beacon")
        );
    });

    let vault = match Rc::try_unwrap(vault) {
        Ok(cell) => cell.into_inner(),
        Err(still_held) => {
            panic!(
                "graph-home UI still holds the vault (strong={})",
                Rc::strong_count(&still_held)
            );
        }
    };
    drop(vault);
    let reloaded = VaultManager::init_or_load(&path).expect("reload");
    assert_eq!(
        reloaded.space_home_kind(SPACE).expect("home").as_deref(),
        Some("graph")
    );
}
