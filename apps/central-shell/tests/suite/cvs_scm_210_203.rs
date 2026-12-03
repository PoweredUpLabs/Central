//! Dewey: `CVS.SCM.210.203.DSK` — type library lists installed types with restore.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::VaultManager;
use schema_ui::{accessible_value, drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle;

pub fn cvs_scm_210_203_type_library_restore_hidden() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    vault
        .create_custom_type(SPACE, "Vendor", Vec::new())
        .expect("vendor");
    vault.uninstall_type(SPACE, "vendor").expect("hide vendor");

    let vault = Arc::new(Mutex::new(vault));
    let vault_after = vault.clone();
    drive_schema_ui(vault, |window| async move {
        wait_ms(Duration::from_millis(40)).await;
        let before = accessible_value(&window, "CVS.SCM.210.203.DSK")?;
        if !before.contains("Vendor") {
            return Err(format!(
                "expected Vendor in summary before restore: {before}"
            ));
        }
        window
            .global::<central_shell::SchemaUiBridge>()
            .invoke_apply_restore_hidden_type();
        wait_ms(Duration::from_millis(40)).await;
        let after = accessible_value(&window, "CVS.SCM.210.203.DSK")?;
        if after.contains("hidden:[Vendor]") {
            return Err(format!("vendor still hidden: {after}"));
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let installed = vault.list_type_library(SPACE, false).expect("installed");
    assert!(installed
        .iter()
        .any(|row| row.type_key == "vendor" && !row.hidden));
}
