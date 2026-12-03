//! Dewey: `CVS.SCM.230.209.DSK` — reorder, rename, delete select options.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{model::option_name, PropertyFormat, VaultManager};
use schema_ui::{click_label, drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle;
use ui_bridge::{apply_schema_intent, SchemaIntent};

pub fn cvs_scm_230_209_select_options_reorder_rename_and_delete() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault_mgr = VaultManager::init_or_load(dir.path()).expect("vault");
    let prop = vault_mgr
        .create_property_object(SPACE, "label", "Label", PropertyFormat::Select)
        .expect("prop");
    let red = vault_mgr
        .create_option_object(&prop.id, "Red", "red")
        .expect("red");
    let green = vault_mgr
        .create_option_object(&prop.id, "Green", "green")
        .expect("green");
    let blue = vault_mgr
        .create_option_object(&prop.id, "Blue", "blue")
        .expect("blue");

    apply_schema_intent(
        &vault_mgr,
        &SchemaIntent::ReorderOptions {
            property_id: prop.id.clone(),
            ordered: vec![blue.id.clone(), red.id.clone(), green.id.clone()],
        },
    )
    .expect("reorder");
    apply_schema_intent(
        &vault_mgr,
        &SchemaIntent::RenameOption {
            option_id: red.id.clone(),
            name: "Crimson".into(),
        },
    )
    .expect("rename");
    apply_schema_intent(
        &vault_mgr,
        &SchemaIntent::DeleteOption {
            option_id: green.id.clone(),
        },
    )
    .expect("delete");

    let ordered = vault_mgr.option_objects(&prop.id).expect("opts");
    let names: Vec<_> = ordered.iter().map(option_name).collect();
    assert_eq!(names, vec!["Blue".to_string(), "Crimson".to_string()]);

    let vault = Arc::new(Mutex::new(vault_mgr));
    let prop_id = prop.id.clone();
    drive_schema_ui(vault, move |window| async move {
        let bridge = window.global::<central_shell::SchemaUiBridge>();
        bridge.set_option_property_id(slint::SharedString::from(prop_id));
        bridge.set_options_summary(slint::SharedString::from("Blue,Crimson"));
        bridge.set_option_editor_open(true);
        wait_ms(Duration::from_millis(30)).await;
        let _ = click_label(&window, "CVS.SCM.230.209.DSK").await;
        Ok(())
    });
}
