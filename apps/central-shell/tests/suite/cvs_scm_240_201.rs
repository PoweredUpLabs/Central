//! Dewey: `CVS.SCM.240.201.DSK` — default type used by create.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::VaultManager;
use schema_ui::{accessible_value, click_label, drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle;

pub fn cvs_scm_240_201_default_type_used_by_create() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault_mgr = VaultManager::init_or_load(dir.path()).expect("vault");
    let note_type = vault_mgr
        .type_object_by_key(SPACE, "note")
        .expect("note")
        .expect("note type");

    let vault = Arc::new(Mutex::new(vault_mgr));
    {
        let vault = vault.lock().expect("vault");
        ui_bridge::apply_schema_intent(
            &vault,
            &ui_bridge::SchemaIntent::SetDefaultType {
                space_id: SPACE.into(),
                type_id: note_type.id.clone(),
            },
        )
        .expect("set default");
    }
    let vault_after = vault.clone();
    let note_id = note_type.id.clone();
    drive_schema_ui(vault, move |window| async move {
        let bridge = window.global::<central_shell::SchemaUiBridge>();
        bridge.set_content_model_open(true);
        bridge.set_default_type_id(slint::SharedString::from(note_id.as_str()));
        wait_ms(Duration::from_millis(40)).await;
        let value = accessible_value(&window, "CVS.SCM.240.201.DSK")?;
        if value != note_id {
            for _ in 0..20 {
                click_label(&window, "CVS.SCM.240.201.DSK").await?;
                wait_ms(Duration::from_millis(20)).await;
                let value = accessible_value(&window, "CVS.SCM.240.201.DSK")?;
                if value == note_id {
                    break;
                }
            }
        }
        let value = accessible_value(&window, "CVS.SCM.240.201.DSK")?;
        if value != note_id {
            return Err(format!("default type id was {value}, expected {note_id}"));
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let created = vault
        .create_object_with_space_default(SPACE, "From default")
        .expect("create");
    assert_eq!(created.object_type.canonical_name(), "note");
}
