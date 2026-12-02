//! Dewey: `CVS.BLK.400.301.DSK` — a locked template cannot be edited until unlocked.

#[path = "support/templates57.rs"]
mod templates57;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::VaultManager;
use slint::{ComponentHandle, SharedString};
use templates57::{
    accessible_value, click_label, drive_templates_ui, set_shared, templates, wait_ms, SPACE,
};

pub fn cvs_blk_400_301_locked_template_refuses_edits() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault_mgr = VaultManager::init_or_load(dir.path()).expect("vault");
    let template = vault_mgr
        .create_type_template(SPACE, "task", "Standup", BTreeMap::new(), false)
        .expect("template");
    vault_mgr
        .set_typed_property(
            &template.id,
            "body",
            db_core::PropertyValue::Text("agenda".into()),
            true,
        )
        .expect("body");

    let vault = Arc::new(Mutex::new(vault_mgr));
    let vault_after = vault.clone();
    let template_id = template.id.clone();
    drive_templates_ui(vault, move |window| async move {
        set_shared(&window, "task");
        let bridge = templates(&window);
        bridge.set_selected_template_id(SharedString::from(template_id.as_str()));
        bridge.set_editor_body(SharedString::from("agenda"));
        bridge.set_editor_label(SharedString::from("Standup"));
        bridge.invoke_refresh_picker();
        wait_ms(Duration::from_millis(40)).await;

        click_label(&window, "CVS.BLK.400.301.DSK").await?;
        wait_ms(Duration::from_millis(40)).await;
        let locked = accessible_value(&window, "CVS.BLK.400.301.DSK")?;
        if locked != "locked:true" {
            return Err(format!("expected locked:true, got {locked}"));
        }

        bridge.set_editor_body(SharedString::from("changed"));
        bridge.invoke_save_editor_body();
        wait_ms(Duration::from_millis(40)).await;
        let err = bridge.get_last_error().to_string();
        if !err.contains("locked") {
            return Err(format!("expected locked error, got {err}"));
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let stored = vault
        .get_object(&template.id)
        .expect("read")
        .expect("template");
    assert_eq!(
        stored
            .public_properties
            .get("body")
            .and_then(db_core::PropertyValue::as_text),
        Some("agenda")
    );
    assert!(vault.template_is_locked(&template.id).expect("locked"));
}
