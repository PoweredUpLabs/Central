//! Dewey: `CVS.SCM.220.205.DSK` — template label.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{VaultManager, TEMPLATE_LABEL_KEY};
use schema_ui::{accessible_value, drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle;

pub fn cvs_scm_220_205_template_label() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = Arc::new(Mutex::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    let vault_after = vault.clone();
    drive_schema_ui(vault, |window| async move {
        window
            .global::<central_shell::SchemaUiBridge>()
            .invoke_apply_template_label();
        wait_ms(Duration::from_millis(40)).await;
        let value = accessible_value(&window, "CVS.SCM.220.205.DSK")?;
        if value != "label:Kickoff" {
            return Err(format!("template label probe was {value}"));
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let templates = vault
        .list_type_templates(SPACE, "task", &db_core::QueryCapability::owner())
        .expect("templates");
    let labeled = templates
        .iter()
        .find(|doc| doc.title() == "Labeled")
        .expect("labeled template");
    assert_eq!(
        labeled
            .public_properties
            .get(TEMPLATE_LABEL_KEY)
            .and_then(db_core::PropertyValue::as_text),
        Some("Kickoff")
    );
}
