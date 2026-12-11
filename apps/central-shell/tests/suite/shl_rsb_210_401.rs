//! Dewey: `SHL.RSB.210.401.DSK` — Shared with row in the properties sidebar.

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

use std::sync::Arc;

use central_shell::{bind_snapshot_to_slint, CentralShell};
use db_core::{LocalApiKeyAccess, ObjectType, VaultManager};
use ui_bridge::{UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

fn open_note(vault: &VaultManager) -> String {
    let note = vault
        .create_object(SPACE, ObjectType::Note, "Trip plans", None)
        .expect("note");
    vault
        .create_local_api_key_with_grant(
            &[SPACE.to_string()],
            LocalApiKeyAccess::Read,
            &db_core::LocalApiKeyGrant {
                label: Some("Claude".into()),
                ..db_core::LocalApiKeyGrant::default()
            },
        )
        .expect("key");
    note.id
}

fn open(window: &CentralShell, vault: &Arc<std::sync::Mutex<VaultManager>>, object_id: &str) {
    let mut snapshot = UiViewportSnapshot::from_vault(&vault.lock().expect("vault"), SPACE);
    snapshot.apply_intent_with_vault(
        &mut vault.lock().expect("vault"),
        &UiIntent::OpenObject {
            object_id: object_id.to_string(),
        },
    );
    bind_snapshot_to_slint(window, &snapshot);
    window
        .global::<central_shell::CentralUiBridge>()
        .set_object_properties_open(true);
}

/// The Shared with row shows a summary from the access ledger.
pub fn shl_rsb_210_401_shared_with_row() {
    let _guard = lock_slint();
    let dir = tempfile::tempdir().expect("tmpdir");
    let vault = Arc::new(std::sync::Mutex::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    let object_id = open_note(&vault.lock().expect("vault"));

    slint::spawn_local(async move {
        let window = CentralShell::new().expect("shell");
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1500.0, 900.0));
        open(&window, &vault, &object_id);
        let rows: Vec<String> = i_slint_backend_testing::ElementHandle::find_by_accessible_label(
            &window,
            "SHL.RSB.210.401.DSK",
        )
        .filter_map(|el| el.accessible_value().map(|v| v.to_string()))
        .collect();
        assert_eq!(rows.len(), 1, "one Shared with row");
        assert!(
            rows[0].contains("AI") || rows[0].contains("Claude"),
            "summary mentions the API key grantee: {}",
            rows[0]
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
