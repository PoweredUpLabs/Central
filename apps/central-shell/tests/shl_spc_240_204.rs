//! Dewey: `SHL.SPC.240.204.DSK` — restore or purge several bin items in one action.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::{click_value, prepare};
use common::{click_label, label_value, SPACE};
use db_core::{ObjectType, VaultManager};

#[test]
fn shl_spc_240_204_restore_or_purge_several_bin_items() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let mut ids = Vec::new();
    for title in ["Alpha", "Bravo", "Charlie", "Delta"] {
        let doc = vault
            .create_object(SPACE, ObjectType::Note, title, None)
            .expect(title);
        vault.move_object_to_bin(&doc.id).expect("bin");
        ids.push(doc.id);
    }
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    let ids_ui = ids.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "SHL.SPC.240.204.DSK");
        click_value(&window, "SHL.SPC.240.204.DSK", "row:Alpha").await;
        click_value(&window, "SHL.SPC.240.204.DSK", "row:Bravo").await;
        assert_eq!(
            label_value(&window, "SHL.SPC.240.204.DSK@action:*"),
            "action:restore|selected:Alpha,Bravo|done:"
        );
        click_label(&window, "SHL.SPC.240.204.DSK@action:*").await;
        assert_eq!(
            label_value(&window, "SHL.SPC.240.204.DSK@action:*"),
            "action:restore|selected:|done:Alpha,Bravo"
        );
        click_label(&window, "SHL.SPC.240.204.DSK@purge").await;
        click_value(&window, "SHL.SPC.240.204.DSK", "row:Charlie").await;
        click_value(&window, "SHL.SPC.240.204.DSK", "row:Delta").await;
        click_label(&window, "SHL.SPC.240.204.DSK@action:*").await;
        assert_eq!(
            label_value(&window, "SHL.SPC.240.204.DSK@action:*"),
            "action:purge|selected:|done:Charlie,Delta"
        );
        let vault = vault_ui.borrow();
        assert!(vault.get_object(&ids_ui[0]).expect("alpha").is_some());
        assert!(vault.get_object(&ids_ui[1]).expect("bravo").is_some());
        assert!(vault.get_object(&ids_ui[2]).expect("charlie").is_none());
        assert!(vault.get_object(&ids_ui[3]).expect("delta").is_none());
        assert!(vault.list_bin_items(SPACE).expect("bin").is_empty());
    });
}
