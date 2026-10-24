//! Dewey: `SHL.TOP.140.102.DSK` — Space sync detail and peer counts.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::prepare;
use common::{click_label, label_value, SPACE};
use db_core::{SpaceSyncDetail, SyncPhase, VaultManager};

#[test]
fn shl_top_140_102_sync_detail_shows_phase_and_peer_counts() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    vault
        .set_space_sync(
            SPACE,
            &SpaceSyncDetail {
                phase: SyncPhase::Unknown,
                relay: 1,
                lan: 2,
                direct: 3,
            },
        )
        .expect("sync");
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "SHL.TOP.140.102.DSK");
        let counts = "relay:1|lan:2|direct:3";
        assert_eq!(
            label_value(&window, "SHL.TOP.140.102.DSK"),
            format!("phase:unknown|{counts}")
        );
        for phase in ["offline", "syncing", "synced", "error"] {
            click_label(&window, "SHL.TOP.140.102.DSK").await;
            assert_eq!(
                label_value(&window, "SHL.TOP.140.102.DSK"),
                format!("phase:{phase}|{counts}")
            );
        }
    });
}
