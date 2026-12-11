//! Dewey: `CVS.SCM.230.110.DSK` — Properties page in space settings.
//! User properties list first, System properties after them; a System
//! property opens locked and keeps its format.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{PropertyFormat, VaultManager};
use schema_ui::{drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle; // SchemaUiBridge global

pub fn cvs_scm_230_110_properties_user_first_system_locked() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault_mgr = VaultManager::init_or_load(dir.path()).expect("vault");
    vault_mgr.install_central_seed_library(SPACE).expect("seed");
    let stage = vault_mgr
        .create_property_object(SPACE, "stage", "Stage", PropertyFormat::Text)
        .expect("prop");
    let task = vault_mgr
        .create_object(SPACE, db_core::ObjectType::Task, "Launch", None)
        .expect("task");
    vault_mgr
        .set_object_property(&task.id, "stage", "text", "Alpha", true)
        .expect("set stage");
    let vault = Arc::new(Mutex::new(vault_mgr));
    let check = vault.clone();
    drive_schema_ui(vault, move |window| async move {
        let bridge = window.global::<central_shell::SchemaUiBridge>();
        bridge.set_space_settings_open(true);
        bridge.set_space_settings_page("properties".into());
        bridge.invoke_refresh_content_model();
        wait_ms(Duration::from_millis(120)).await;

        let values = crate::cvs_scm_210_110::model_values(&bridge.get_content_properties());
        crate::cvs_scm_210_110::check_user_first(&values)?;
        crate::cvs_scm_210_110::first_visible_is_user(&window, "CVS.SCM.230.110.DSK")?;

        bridge.invoke_edit_property(stage.id.clone().into());
        wait_ms(Duration::from_millis(80)).await;
        if !bridge.get_property_editor_open() || bridge.get_property_edit_locked() {
            return Err("Stage should open an editable property sidebar".into());
        }

        // Format is fixed even for User properties: attempting to cycle keeps it unchanged and surfaces an error.
        let user_fmt = bridge.get_property_edit_format().to_string();
        bridge.invoke_property_edit_cycle_format();
        wait_ms(Duration::from_millis(40)).await;
        if bridge.get_property_edit_format() != user_fmt.as_str() {
            return Err("User property format changed".into());
        }
        if bridge.get_property_edit_error().is_empty() {
            return Err("expected FormatFixed error message in property sidebar".into());
        }

        // User property shows Delete property (CVS.SCM.230.210.DSK) and asks before binning.
        if crate::cvs_scm_210_110::visible_rows(&window, "CVS.SCM.230.210.DSK").is_empty() {
            return Err("User property should show Delete property button".into());
        }
        bridge.invoke_property_edit_delete();
        wait_ms(Duration::from_millis(40)).await;
        if !bridge.get_property_delete_open() {
            return Err("Delete property should open confirm dialog".into());
        }
        bridge.invoke_property_delete_confirm();
        wait_ms(Duration::from_millis(60)).await;
        if bridge.get_property_delete_open() || bridge.get_property_editor_open() {
            return Err("confirming delete should close dialog and sidebar".into());
        }
        {
            let v = check.lock().unwrap();
            let rows =
                ui_bridge::content_model_property_rows(&v, SPACE).map_err(|e| e.to_string())?;
            if !rows.iter().any(|r| r.id == stage.id && r.binned) {
                return Err("Stage should be in the bin after confirm".into());
            }
            // Restoring from the bin brings the property back with stored values intact.
            ui_bridge::apply_schema_intent(
                &v,
                &ui_bridge::SchemaIntent::RestoreSchemaItem {
                    id: stage.id.clone(),
                },
            )
            .map_err(|e| e.to_string())?;
            let restored_task = v
                .get_object(&task.id)
                .map_err(|e| e.to_string())?
                .ok_or("task missing")?;
            if restored_task
                .public_properties
                .get("stage")
                .and_then(db_core::PropertyValue::as_text)
                != Some("Alpha")
            {
                return Err("stored value did not survive property bin and restore".into());
            }
        }

        bridge.set_property_editor_open(false);
        let system_id = values
            .iter()
            .find(|v| v.ends_with("|system"))
            .and_then(|v| v.split('|').next())
            .ok_or("no System row")?
            .to_string();
        bridge.invoke_edit_property(system_id.into());
        wait_ms(Duration::from_millis(80)).await;
        if !bridge.get_property_editor_open() || !bridge.get_property_edit_locked() {
            return Err("System property should open a locked sidebar".into());
        }
        if !crate::cvs_scm_210_110::visible_rows(&window, "CVS.SCM.230.210.DSK").is_empty() {
            return Err("System property must not show Delete property button".into());
        }
        let format = bridge.get_property_edit_format().to_string();
        bridge.invoke_property_edit_cycle_format();
        wait_ms(Duration::from_millis(40)).await;
        if bridge.get_property_edit_format() != format.as_str() {
            return Err("System property format changed".into());
        }
        Ok(())
    });
}
