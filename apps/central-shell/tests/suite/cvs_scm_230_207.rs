//! Dewey: `CVS.SCM.230.207.DSK` — object picker limited to types.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::VaultManager;
use schema_ui::{accessible_value, drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle;

pub fn cvs_scm_230_207_link_picker_types_and_condition() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = Arc::new(Mutex::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    let vault_after = vault.clone();
    drive_schema_ui(vault, |window| async move {
        window
            .global::<central_shell::SchemaUiBridge>()
            .invoke_apply_link_picker();
        wait_ms(Duration::from_millis(40)).await;
        let value = accessible_value(&window, "CVS.SCM.230.207.DSK")?;
        if !value.contains("format:objects") || !value.contains("task") {
            return Err(format!("link picker probe was {value}"));
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let prop = vault
        .property_objects(SPACE)
        .expect("props")
        .into_iter()
        .find(|doc| {
            doc.public_properties
                .get("name")
                .and_then(db_core::PropertyValue::as_text)
                == Some("Linked task")
        })
        .expect("linked task property");
    let record = vault
        .library_record_from_property_object(&prop)
        .expect("record");
    assert_eq!(record.relation_type_keys, vec!["task".to_string()]);
}
