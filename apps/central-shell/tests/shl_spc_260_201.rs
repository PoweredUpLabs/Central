//! Dewey: `SHL.SPC.260.201.DSK` — create a folder in the wiki tree.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::prepare;
use common::{click_label, label_value, SPACE};
use db_core::VaultManager;

#[test]
fn shl_spc_260_201_create_a_folder_in_the_wiki_tree() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = Rc::new(RefCell::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "SHL.SPC.260.201.DSK");
        assert_eq!(label_value(&window, "SHL.SPC.260.201.DSK"), "folders:");
        click_label(&window, "SHL.SPC.260.201.DSK").await;
        assert_eq!(label_value(&window, "SHL.SPC.260.201.DSK"), "folders:Notes");
        click_label(&window, "SHL.SPC.260.201.DSK").await;
        assert_eq!(
            label_value(&window, "SHL.SPC.260.201.DSK"),
            "folders:Folder 2,Notes"
        );
    });
}
