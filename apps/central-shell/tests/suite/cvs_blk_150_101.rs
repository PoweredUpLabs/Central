//! Dewey: `CVS.BLK.150.101.DSK` — links and backlinks panel for the open object.

mod common;

use common::{label, show_sprint17, SPACE};
use db_core::{ObjectType, QueryCapability, VaultManager};

/// Dewey: `CVS.BLK.150.101.DSK`
pub fn cvs_blk_150_101_links_and_backlinks_panel() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    let atlas = vault
        .create_object(SPACE, ObjectType::Page, "Atlas", None)
        .expect("atlas");
    let beacon = vault
        .create_object(SPACE, ObjectType::Page, "Beacon", None)
        .expect("beacon");
    let index = vault
        .create_object(SPACE, ObjectType::Page, "Index", None)
        .expect("index");
    vault
        .set_object_links(&atlas.id, std::slice::from_ref(&beacon.id))
        .expect("outgoing");
    vault
        .set_object_links(&index.id, std::slice::from_ref(&atlas.id))
        .expect("incoming");
    let panel = vault
        .object_link_panel(&atlas.id, Some(&owner))
        .expect("panel");
    assert_eq!(
        panel
            .links
            .iter()
            .map(|doc| doc.title())
            .collect::<Vec<_>>(),
        vec!["Beacon"]
    );
    assert_eq!(
        panel
            .backlinks
            .iter()
            .map(|doc| doc.title())
            .collect::<Vec<_>>(),
        vec!["Index"]
    );

    common::with_shell(move |window| async move {
        show_sprint17(&window);
        central_shell::publish_links(&window, "Atlas", &panel);
        let control = label(&window, "CVS.BLK.150.101.DSK");
        assert_eq!(control.len(), 1);
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("object:Atlas|links:Beacon|backlinks:Index")
        );
        assert!(control[0].size().width > 20.0);
        assert!(control[0].size().height > 20.0);
    });
}
