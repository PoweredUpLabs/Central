//! Dewey: `CVS.BLK.110.301.DSK` — description in the object header writes the vault property.

#[path = "support/templates57.rs"]
mod templates57;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{ObjectType, PropertyValue, VaultManager};
use slint::{ComponentHandle, SharedString};
use templates57::{accessible_value, drive_templates_ui, set_shared, templates, wait_ms, SPACE};

pub fn cvs_blk_110_301_description_on_user_vault() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault_mgr = VaultManager::init_or_load(dir.path()).expect("vault");
    let note = vault_mgr
        .create_object(SPACE, ObjectType::Note, "Covered", None)
        .expect("note");

    let vault = Arc::new(Mutex::new(vault_mgr));
    let vault_after = vault.clone();
    let note_id = note.id.clone();
    drive_templates_ui(vault, move |window| async move {
        set_shared(&window, "note");
        let bridge = templates(&window);
        bridge.set_chrome_object_id(SharedString::from(note_id.as_str()));
        window
            .global::<central_shell::Sprint15Chrome>()
            .set_description_draft(SharedString::from("Field notes from the vault"));
        window
            .global::<central_shell::Sprint15Chrome>()
            .invoke_apply_header_chrome();
        wait_ms(Duration::from_millis(40)).await;
        let value = accessible_value(&window, "CVS.BLK.110.301.DSK@!slot#text")?;
        if value != "Field notes from the vault" {
            return Err(format!("description probe was {value}"));
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let stored = vault.get_object(&note.id).expect("read").expect("note");
    assert_eq!(
        stored
            .public_properties
            .get("description")
            .and_then(PropertyValue::as_text),
        Some("Field notes from the vault")
    );
}
