//! Dewey: `CVS.SCM.230.203.DSK` — open a select option as an object.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{PropertyFormat, VaultManager};
use schema_ui::{accessible_value, click_label, drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle;

pub fn cvs_scm_230_203_select_option_as_object() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault_mgr = VaultManager::init_or_load(dir.path()).expect("vault");
    let prop = vault_mgr
        .create_property_object(SPACE, "mood", "Mood", PropertyFormat::Select)
        .expect("prop");
    let option = vault_mgr
        .create_option_object(&prop.id, "Errand", "green")
        .expect("option");

    let vault = Arc::new(Mutex::new(vault_mgr));
    let option_id = option.id.clone();
    drive_schema_ui(vault, move |window| async move {
        let bridge = window.global::<central_shell::SchemaUiBridge>();
        // Seed the control with the option id; click opens it as an object.
        bridge.set_opened_option_id(slint::SharedString::from(option_id.as_str()));
        wait_ms(Duration::from_millis(10)).await;
        click_label(&window, "CVS.SCM.230.203.DSK").await?;
        wait_ms(Duration::from_millis(20)).await;
        let opened = accessible_value(&window, "CVS.SCM.230.203.DSK")?;
        if opened != option_id {
            return Err(format!("opened option was {opened}"));
        }
        Ok(())
    });

    assert_eq!(option.title(), "Errand");
}
