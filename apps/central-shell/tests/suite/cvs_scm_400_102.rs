//! Dewey: `CVS.SCM.400.102.DSK` — blank start in the template picker.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{VaultManager, BLANK_TEMPLATE_START};
use schema_ui::{accessible_value, drive_schema_ui, wait_ms};
use slint::ComponentHandle;

pub fn cvs_scm_400_102_blank_start_in_template_picker() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = Arc::new(Mutex::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    drive_schema_ui(vault, |window| async move {
        window
            .global::<central_shell::SchemaUiBridge>()
            .invoke_apply_blank_start();
        wait_ms(Duration::from_millis(20)).await;
        let value = accessible_value(&window, "CVS.SCM.400.102.DSK")?;
        let expected = format!("blank:{BLANK_TEMPLATE_START}");
        if value != expected {
            return Err(format!("blank start probe was {value}"));
        }
        Ok(())
    });
}
