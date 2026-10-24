//! Dewey: `CVS.BLK.140.101.DSK` — the open object shows its sync state and last sync time.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::prepare;
use common::{click_label, label_value, SPACE};
use db_core::{ObjectType, SyncPhase, VaultManager};

#[test]
fn cvs_blk_140_101_open_object_shows_sync_state_and_time() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let doc = vault
        .create_object(SPACE, ObjectType::Note, "Status", None)
        .expect("note");
    vault.focus_object(SPACE, &doc.id).expect("focus");
    vault
        .set_object_sync(&doc.id, SyncPhase::Synced, Some(1_700_000_000_000))
        .expect("synced");
    let id = doc.id.clone();
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "CVS.BLK.140.101.DSK");
        assert_eq!(
            label_value(&window, "CVS.BLK.140.101.DSK"),
            "object:Status|phase:synced|synced:1700000000000"
        );
        vault_ui
            .borrow()
            .set_object_sync(&id, SyncPhase::Error, None)
            .expect("error");
        click_label(&window, "CVS.BLK.140.101.DSK").await;
        assert_eq!(
            label_value(&window, "CVS.BLK.140.101.DSK"),
            "object:Status|phase:error|synced:never"
        );
    });
}
