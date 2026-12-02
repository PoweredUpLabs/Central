//! Dewey: `CVS.SCM.210.203.DSK` — type library lists installed types in the Space,
//! with hidden types available to restore.

#[path = "support/sprint16.rs"]
mod sprint16;

use std::sync::{Arc, Mutex};

use db_core::VaultManager;
use sprint16::{accessible_value, click_label, drive_sprint16, field};

pub fn cvs_scm_210_203_type_library_restore_hidden() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    vault
        .create_custom_type("space-personal-vault", "Vendor", Vec::new())
        .expect("vendor");
    vault
        .uninstall_type("space-personal-vault", "vendor")
        .expect("hide vendor");

    let vault = Arc::new(Mutex::new(vault));
    let vault_after = vault.clone();
    drive_sprint16(vault, |window| async move {
        let before = accessible_value(&window, "CVS.SCM.210.203.DSK")?;
        if field(&before, "hidden:") != "hidden:[Vendor]" {
            return Err(format!("hidden types were {before}"));
        }
        if field(&before, "installed:").contains("Vendor") {
            return Err(format!("vendor was still installed: {before}"));
        }
        click_label(&window, "CVS.SCM.210.203.DSK").await?;
        let after = accessible_value(&window, "CVS.SCM.210.203.DSK")?;
        if !field(&after, "installed:").contains("Vendor") {
            return Err(format!("vendor was not restored: {after}"));
        }
        if field(&after, "hidden:") != "hidden:[]" {
            return Err(format!("hidden types remained: {after}"));
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let installed = vault
        .list_type_library("space-personal-vault", false)
        .expect("installed");
    assert!(installed
        .iter()
        .any(|row| row.type_key == "vendor" && !row.hidden));
}
