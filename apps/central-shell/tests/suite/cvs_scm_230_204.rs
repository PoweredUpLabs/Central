//! Dewey: `CVS.SCM.230.204.DSK` — default value and maximum count.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::VaultManager;
use schema_ui::{accessible_value, drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle;

pub fn cvs_scm_230_204_default_and_max_values() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = Arc::new(Mutex::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    let vault_after = vault.clone();
    drive_schema_ui(vault, |window| async move {
        window
            .global::<central_shell::SchemaUiBridge>()
            .invoke_apply_defaults_probe();
        wait_ms(Duration::from_millis(40)).await;
        let value = accessible_value(&window, "CVS.SCM.230.204.DSK")?;
        if value != "default:Todo|max:2" {
            return Err(format!("defaults probe was {value}"));
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let prop = vault
        .property_object_by_key(SPACE, "lane_default")
        .expect("lookup")
        .expect("prop");
    let constraint = vault
        .property_constraint(SPACE, "lane_default")
        .expect("constraint")
        .expect("set");
    assert_eq!(constraint.max_values, Some(2));
    assert!(prop.id.contains("lane_default"));
}
