//! Dewey: `SHL.SPC.260.301.DSK` — drag a wiki page to a new parent or sibling position.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::{click_value, prepare};
use common::{label_value, SPACE};
use db_core::VaultManager;

#[test]
fn shl_spc_260_301_drag_a_wiki_page_to_a_new_parent_or_position() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    vault.create_wiki_page(SPACE, "Alpha", None).expect("alpha");
    let beta = vault.create_wiki_page(SPACE, "Beta", None).expect("beta");
    vault.create_wiki_page(SPACE, "Gamma", None).expect("gamma");
    let archive = vault.create_wiki_folder(SPACE, "Archive").expect("archive");
    let beta_id = beta.id.clone();
    let archive_id = archive.id.clone();
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "SHL.SPC.260.301.DSK");
        click_value(&window, "SHL.SPC.260.301.DSK", "row:Beta").await;
        click_value(&window, "SHL.SPC.260.301.DSK", "row:Archive").await;
        click_value(&window, "SHL.SPC.260.301.DSK", "row:Gamma").await;
        click_value(&window, "SHL.SPC.260.301.DSK", "row:Alpha").await;
        assert_eq!(
            label_value(&window, "SHL.SPC.260.301.DSK#button"),
            "Alpha>root#1,Archive>root#2,Beta>Archive#0,Gamma>root#0"
        );
        let nodes = vault_ui.borrow().wiki_nodes(SPACE).expect("wiki");
        let beta = nodes.iter().find(|node| node.id == beta_id).expect("beta");
        assert_eq!(beta.parent_id.as_deref(), Some(archive_id.as_str()));
    });
}
