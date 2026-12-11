//! Dewey: `CVS.SCM.220.205.DSK` — template label separate from inherited name.

#[path = "support/templates57.rs"]
mod templates57;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{VaultManager, TEMPLATE_LABEL_KEY};
use slint::{ComponentHandle, SharedString};
use templates57::{accessible_value, drive_templates_ui, set_shared, templates, wait_ms, SPACE};

pub fn cvs_scm_220_205_template_label() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault_mgr = VaultManager::init_or_load(dir.path()).expect("vault");
    let template = vault_mgr
        .create_type_template(SPACE, "task", "Labeled", BTreeMap::new(), false)
        .expect("template");

    let vault = Arc::new(Mutex::new(vault_mgr));
    let vault_after = vault.clone();
    let template_id = template.id.clone();
    drive_templates_ui(vault, move |window| async move {
        set_shared(&window, "task");
        let bridge = templates(&window);
        bridge.set_selected_template_id(SharedString::from(template_id.as_str()));
        bridge.set_editor_label(SharedString::from("Kickoff"));
        bridge.set_inherited_name(SharedString::from("New task"));
        bridge.invoke_save_editor_label();
        wait_ms(Duration::from_millis(40)).await;
        let value = accessible_value(&window, "CVS.SCM.220.205.DSK@label:*")?;
        if value != "label:Kickoff" {
            return Err(format!("template label probe was {value}"));
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let labeled = vault
        .get_object(&template.id)
        .expect("read")
        .expect("template");
    assert_eq!(
        labeled
            .public_properties
            .get(TEMPLATE_LABEL_KEY)
            .and_then(db_core::PropertyValue::as_text),
        Some("Kickoff")
    );
}
