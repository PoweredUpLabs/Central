//! Dewey: `CVS.SCM.220.204.DSK` — default template for a type / collection create path.

#[path = "support/templates57.rs"]
mod templates57;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{PropertyValue, VaultManager};
use slint::{ComponentHandle, SharedString};
use templates57::{drive_templates_ui, set_shared, templates, wait_ms, SPACE};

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
    drive_templates_ui(vault, move |window| async move {
        set_shared(&window, "task");
        let bridge = templates(&window);
        bridge.set_type_id(SharedString::from(type_id.as_str()));
        bridge.invoke_set_default(SharedString::from(template_id.as_str()));
        wait_ms(Duration::from_millis(40)).await;
        let result = bridge.get_last_result().to_string();
        if !result.contains(&template_id) {
            return Err(format!("default template result was {result}"));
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
