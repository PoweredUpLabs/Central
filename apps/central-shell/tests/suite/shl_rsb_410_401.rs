//! Dewey: `SHL.RSB.410.401.DSK` — "Who can see this" popover.

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

use std::sync::Arc;

use central_shell::{bind_snapshot_to_slint, CentralShell};
use db_core::{LocalApiKeyAccess, ObjectType, VaultManager};
use ui_bridge::{UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

fn seed(vault: &VaultManager) -> String {
    let note = vault
        .create_object(SPACE, ObjectType::Note, "Trip plans", None)
        .expect("note");
    vault
        .create_local_api_key_with_grant(
            &[SPACE.to_string()],
            LocalApiKeyAccess::ReadWrite,
            &db_core::LocalApiKeyGrant {
                label: Some("Claude".into()),
                ..db_core::LocalApiKeyGrant::default()
            },
        )
        .expect("key");
    note.id
}

/// Clicking Shared with opens a popover listing grantees with switches.
pub fn shl_rsb_410_401_shared_with_popover() {
    let _guard = lock_slint();
    let dir = tempfile::tempdir().expect("tmpdir");
    let vault = Arc::new(std::sync::Mutex::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    let object_id = seed(&vault.lock().expect("vault"));

    slint::spawn_local(async move {
        let window = CentralShell::new().expect("shell");
        window.show().unwrap();
        let mut snapshot = UiViewportSnapshot::from_vault(&vault.lock().expect("vault"), SPACE);
        snapshot.apply_intent_with_vault(
            &mut vault.lock().expect("vault"),
            &UiIntent::OpenObject {
                object_id: object_id.clone(),
            },
        );
        bind_snapshot_to_slint(&window, &snapshot);
        window
            .global::<central_shell::CentralUiBridge>()
            .set_object_properties_open(true);

        let row = ElementHandle::find_by_accessible_label(&window, "SHL.RSB.210.401.DSK")
            .next()
            .expect("shared with row");
        row.single_click(PointerEventButton::Left).await;

        let popover_rows: Vec<String> =
            ElementHandle::find_by_accessible_label(&window, "SHL.RSB.410.401.DSK")
                .filter_map(|el| el.accessible_value().map(|v| v.to_string()))
                .filter(|v| v.starts_with("row:"))
                .collect();
        assert!(
            popover_rows.iter().any(|v| v.contains("Claude")),
            "popover lists Claude: {popover_rows:?}"
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
