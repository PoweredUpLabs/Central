//! Dewey: `CVS.SCM.230.101.DSK` — property library screen via content model.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{LibraryPropertyDraft, ObjectType, PropertyFormat, SelectOptionPill, VaultManager};
use schema_ui::{accessible_value, click_label, drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle;

pub fn cvs_scm_230_101_property_library_screen() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    vault
        .define_library_property(
            SPACE,
            LibraryPropertyDraft {
                name: "Stage".to_string(),
                format: PropertyFormat::Select,
                options: vec![
                    SelectOptionPill {
                        option_id: "opt-open".to_string(),
                        name: "Open".to_string(),
                        color_token: "green".to_string(),
                    },
                    SelectOptionPill {
                        option_id: "opt-done".to_string(),
                        name: "Done".to_string(),
                        color_token: "blue".to_string(),
                    },
                ],
                date_includes_time: false,
                allowed_type_keys: Vec::new(),
                display_format: None,
                type_keys: vec!["task".to_string(), "note".to_string()],
            },
        )
        .expect("stage");
    let alpha = vault
        .create_object(SPACE, ObjectType::Task, "Alpha", None)
        .expect("alpha");
    let beta = vault
        .create_object(SPACE, ObjectType::Task, "Beta", None)
        .expect("beta");
    vault
        .create_object(SPACE, ObjectType::Task, "Gamma", None)
        .expect("gamma");
    vault
        .set_object_property(&alpha.id, "stage", "select", "Open", true)
        .expect("alpha stage");
    vault
        .set_object_property(&beta.id, "stage", "select", "Done", true)
        .expect("beta stage");
    vault
        .define_library_property(
            SPACE,
            LibraryPropertyDraft {
                name: "Across".to_string(),
                format: PropertyFormat::Objects,
                options: Vec::new(),
                date_includes_time: false,
                allowed_type_keys: Vec::new(),
                display_format: None,
                type_keys: vec!["note".to_string()],
            },
        )
        .expect("across");
    let across = vault
        .library_property(SPACE, "across")
        .expect("read across")
        .expect("across");
    assert_eq!(across.format, PropertyFormat::Objects);
    assert!(across.allowed_type_keys.is_empty());

    let vault = Arc::new(Mutex::new(vault));
    drive_schema_ui(vault, |window| async move {
        let bridge = window.global::<central_shell::SchemaUiBridge>();
        bridge.set_space_settings_open(true);
        bridge.set_space_settings_page("properties".into());
        bridge.invoke_refresh_content_model();
        wait_ms(Duration::from_millis(60)).await;
        let _ = click_label(&window, "CVS.SCM.230.101.DSK@format:*").await;
        let value = accessible_value(&window, "CVS.SCM.230.101.DSK@format:*")?;
        let expected_prefix = "format:select|options:Done#blue,Open#green|types:note,task|objects:Alpha,Beta|refreshed:true";
        if !value.starts_with(expected_prefix) {
            return Err(format!("library value was {value}"));
        }
        if !value.contains("object-props:") || !value.contains("Across#any") {
            return Err(format!("library missing Across object property: {value}"));
        }
        Ok(())
    });
}
