//! Dewey: `SHL.TOP.140.202.DSK` — sync the open Space now.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::prepare;
use common::{click_label, label_value, SPACE};
use db_core::{SpaceSyncDetail, SyncPhase, VaultManager};

#[test]
fn shl_top_140_202_sync_the_open_space_now() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    vault
        .set_space_sync(
            SPACE,
            &SpaceSyncDetail {
                phase: SyncPhase::Offline,
                relay: 4,
                lan: 5,
                direct: 6,
            },
        )
        .expect("sync");
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "SHL.TOP.140.202.DSK");
        assert_eq!(
            label_value(&window, "SHL.TOP.140.202.DSK"),
            "space:Personal Vault|phase:offline|relay:4|lan:5|direct:6|synced:never"
        );
        click_label(&window, "SHL.TOP.140.202.DSK").await;
        let value = label_value(&window, "SHL.TOP.140.202.DSK");
        let synced = value
            .strip_prefix("space:Personal Vault|phase:synced|relay:4|lan:5|direct:6|synced:")
            .expect(&value);
        let millis: i64 = synced.parse().expect(synced);
        assert!(millis > 1_700_000_000_000, "{value}");
    });
}
