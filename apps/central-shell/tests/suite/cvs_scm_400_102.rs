//! Dewey: `CVS.SCM.400.102.DSK` — blank start in the template picker.

#[path = "support/templates57.rs"]
mod templates57;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{VaultManager, BLANK_TEMPLATE_START};
use slint::ComponentHandle;
use templates57::{accessible_value, click_label, drive_templates_ui, set_shared, wait_ms};

pub fn cvs_scm_400_102_blank_start_in_template_picker() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = Arc::new(Mutex::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    drive_templates_ui(vault, |window| async move {
        set_shared(&window, "task");
        window
            .global::<central_shell::TemplatesUiBridge>()
            .invoke_refresh_picker();
        wait_ms(Duration::from_millis(40)).await;
        click_label(&window, "CVS.SCM.400.102.DSK").await?;
        let value = accessible_value(&window, "CVS.SCM.400.102.DSK")?;
        let expected = format!("blank:{BLANK_TEMPLATE_START}");
        if value != expected {
            return Err(format!("blank start probe was {value}"));
        }
        Ok(())
    });
}
