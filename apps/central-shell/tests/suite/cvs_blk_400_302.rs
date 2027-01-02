//! Dewey: `CVS.BLK.400.302.DSK` — switching template is refused after the first user edit.

#[path = "support/templates57.rs"]
mod templates57;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{PropertyValue, VaultManager};
use slint::{ComponentHandle, SharedString};
use templates57::{click_label, drive_templates_ui, set_shared, templates, wait_ms, SPACE};

pub fn cvs_blk_400_302_switch_refused_after_edit() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault_mgr = VaultManager::init_or_load(dir.path()).expect("vault");
    let first = vault_mgr
        .create_type_template(
            SPACE,
            "note",
            "Alpha",
            BTreeMap::from([("body".into(), PropertyValue::Text("a".into()))]),
            false,
        )
        .expect("alpha");
    let second = vault_mgr
        .create_type_template(
            SPACE,
            "note",
            "Beta",
            BTreeMap::from([("body".into(), PropertyValue::Text("b".into()))]),
            false,
        )
        .expect("beta");
    let object = vault_mgr
        .create_object_from_type_template(SPACE, &first.id, Some("From Alpha"))
        .expect("stamped");

    let vault = Arc::new(Mutex::new(vault_mgr));
    let vault_after = vault.clone();
    let object_id = object.id.clone();
    let second_id = second.id.clone();
    drive_templates_ui(vault, move |window| async move {
        set_shared(&window, "note");
        let bridge = templates(&window);
        bridge.set_chrome_object_id(SharedString::from(object_id.as_str()));
        bridge.set_selected_template_id(SharedString::from(second_id.as_str()));
        window
            .global::<central_shell::Sprint15Chrome>()
            .set_menu_open(true);
        wait_ms(Duration::from_millis(20)).await;

        // First switch while switch window is open should succeed.
        click_label(&window, "CVS.BLK.400.302.DSK@switch").await?;
        wait_ms(Duration::from_millis(40)).await;
        let ok = bridge.get_last_result().to_string();
        if !ok.starts_with("switched:") {
            return Err(format!("expected switch success, got {ok}"));
        }

        bridge.invoke_mark_user_edit();
        wait_ms(Duration::from_millis(20)).await;

        click_label(&window, "CVS.BLK.400.302.DSK@switch").await?;
        wait_ms(Duration::from_millis(40)).await;
        let refused = bridge.get_last_result().to_string();
        let err = bridge.get_last_error().to_string();
        if !refused.contains("refused") && !err.contains("refused") {
            return Err(format!(
                "expected refuse after edit, got result={refused} err={err}"
            ));
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    assert!(!vault
        .template_switch_is_open(&object.id)
        .expect("switch flag"));
}
