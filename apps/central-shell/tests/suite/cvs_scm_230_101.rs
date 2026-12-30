//! Dewey: `CVS.SCM.230.101.DSK` — property library screen via content model.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{LibraryPropertyDraft, ObjectType, PropertyFormat, SelectOptionPill, VaultManager};
use schema_ui::{accessible_value, drive_schema_ui, wait_ms, SPACE};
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
        // The property library is the property catalog now (CVS.SCM.230.101.DSK): every
        // property of the space is a row, "name|format|added".
        let bridge = window.global::<central_shell::SchemaUiBridge>();
        bridge.set_harness_probes(false);
        bridge.invoke_open_content_model();
        wait_ms(Duration::from_millis(60)).await;
        bridge.invoke_open_property_catalog();
        wait_ms(Duration::from_millis(60)).await;
        let page = accessible_value(&window, "CVS.SCM.230.101.DSK")?;
        if !page.starts_with("properties|") {
            return Err(format!("page says {page:?}"));
        }
        let row = |value: &str| {
            schema_ui::dewey_select(&window, &format!("CVS.SCM.310.102.DSK@{value}"))
                .into_iter()
                .next()
                .ok_or_else(|| {
                    let shown: Vec<_> = schema_ui::dewey_select(&window, "CVS.SCM.310.102.DSK")
                        .iter()
                        .map(|row| row.accessible_value().unwrap_or_default().to_string())
                        .collect();
                    format!("no row {value:?} in {shown:?}")
                })
        };
        row("Across|Object|added")?;

        // A click on a row opens the property with its name.
        row("Across|Object|added")?
            .single_click(slint::platform::PointerEventButton::Left)
            .await;
        wait_ms(Duration::from_millis(60)).await;
        if !bridge.get_property_editor_open() || bridge.get_property_edit_name() != "Across" {
            return Err(format!(
                "editor shows {:?}",
                bridge.get_property_edit_name()
            ));
        }
        Ok(())
    });
}
