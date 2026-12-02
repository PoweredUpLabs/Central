//! Dewey: `CVS.SCM.220.204.DSK` — type default template via schema UI.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{PropertyValue, VaultManager};
use schema_ui::{accessible_value, drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle;

pub fn cvs_scm_220_204_collection_default_template() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault_mgr = VaultManager::init_or_load(dir.path()).expect("vault");
    let type_doc = vault_mgr
        .type_object_by_key(SPACE, "task")
        .expect("task")
        .expect("task type");
    let template = vault_mgr
        .create_type_template(SPACE, "task", "Standup", BTreeMap::new(), false)
        .expect("template");

    let vault = Arc::new(Mutex::new(vault_mgr));
    let vault_after = vault.clone();
    let type_id = type_doc.id.clone();
    let template_id = template.id.clone();
    drive_schema_ui(vault, move |window| async move {
        let bridge = window.global::<central_shell::SchemaUiBridge>();
        bridge.set_selected_type_id(slint::SharedString::from(type_id));
        bridge.set_selected_type_key(slint::SharedString::from("task"));
        bridge.invoke_apply_collection_default();
        wait_ms(Duration::from_millis(40)).await;
        let value = accessible_value(&window, "CVS.SCM.220.204.DSK")?;
        if !value.contains(&template_id) {
            return Err(format!("default template probe was {value}"));
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let type_doc = vault
        .type_object_by_key(SPACE, "task")
        .expect("task")
        .expect("task type");
    assert_eq!(
        type_doc
            .public_properties
            .get("default_template_id")
            .and_then(PropertyValue::as_text),
        Some(template.id.as_str())
    );
}
