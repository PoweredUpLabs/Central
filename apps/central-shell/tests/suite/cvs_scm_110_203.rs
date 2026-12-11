//! Dewey: `CVS.SCM.110.203.DSK` — remove property from type keeps values.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{
    model::{property_name_of, type_panel_properties},
    ObjectType, PropertyFormat, PropertyValue, VaultManager,
};
use schema_ui::{click_label, drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle;

pub fn cvs_scm_110_203_remove_from_type_keeps_values() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault_mgr = VaultManager::init_or_load(dir.path()).expect("vault");
    let type_doc = vault_mgr
        .create_type_object(
            SPACE,
            "widget",
            "Widget",
            "Widgets",
            db_core::ObjectLayout::Basic,
        )
        .expect("type");
    let prop = vault_mgr
        .create_property_object(SPACE, "color_code", "Color code", PropertyFormat::Text)
        .expect("prop");
    vault_mgr
        .attach_property_to_type_section(
            &type_doc.id,
            &prop.id,
            db_core::PropertySection::Panel,
            None,
        )
        .expect("attach");
    let obj = vault_mgr
        .create_object(SPACE, ObjectType::Custom("widget".into()), "W1", None)
        .expect("obj");
    vault_mgr
        .set_property_value(
            &obj.id,
            "color_code",
            PropertyValue::Text("red".into()),
            true,
        )
        .expect("value");

    let vault = Arc::new(Mutex::new(vault_mgr));
    let vault_after = vault.clone();
    let type_id = type_doc.id.clone();
    let prop_id = prop.id.clone();
    // The Remove from type row carries the property id; Bin, Hidden and Cancel share the code.
    let remove_key = format!("CVS.SCM.110.203.DSK@{prop_id}");
    drive_schema_ui(vault, move |window| async move {
        let bridge = window.global::<central_shell::SchemaUiBridge>();
        bridge.set_selected_type_id(slint::SharedString::from(type_id));
        bridge.set_context_property_id(slint::SharedString::from(prop_id));
        bridge.set_property_context_open(true);
        wait_ms(Duration::from_millis(30)).await;
        click_label(&window, &remove_key).await?;
        wait_ms(Duration::from_millis(40)).await;
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let type_doc = vault.get_object(&type_doc.id).expect("load").expect("type");
    assert!(
        !type_panel_properties(&type_doc)
            .iter()
            .any(|id| id == &prop.id),
        "property should be removed from type"
    );
    let props = vault.property_objects(SPACE).expect("props");
    assert!(
        props
            .iter()
            .any(|doc| property_name_of(doc) == "Color code"),
        "property object must remain"
    );
    let obj = vault.get_object(&obj.id).expect("load").expect("obj");
    assert_eq!(
        obj.public_properties.get("color_code"),
        Some(&PropertyValue::Text("red".into()))
    );
}
