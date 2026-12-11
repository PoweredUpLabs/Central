//! Dewey: `CVS.SCM.240.101.DSK` — content model usage counts.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{ObjectType, PropertyFormat, PropertyValue, VaultManager};
use schema_ui::{accessible_value, click_label, drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle; // SchemaUiBridge global

pub fn cvs_scm_240_101_usage_counts() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault_mgr = VaultManager::init_or_load(dir.path()).expect("vault");
    let prop = vault_mgr
        .create_property_object(SPACE, "stage_tag", "Stage tag", PropertyFormat::Text)
        .expect("prop");
    let type_doc = vault_mgr
        .create_type_object(SPACE, "deal", "Deal", "Deals", db_core::ObjectLayout::Basic)
        .expect("type");
    vault_mgr
        .attach_property_to_type_section(&type_doc.id, &prop.id, db_core::PropertySection::Panel)
        .expect("attach");
    let a = vault_mgr
        .create_object(SPACE, ObjectType::Custom("deal".into()), "A", None)
        .expect("a");
    let b = vault_mgr
        .create_object(SPACE, ObjectType::Custom("deal".into()), "B", None)
        .expect("b");
    vault_mgr
        .set_property_value(&a.id, "stage_tag", PropertyValue::Text("x".into()), true)
        .expect("a");
    vault_mgr
        .set_property_value(&b.id, "stage_tag", PropertyValue::Text("y".into()), true)
        .expect("b");
    let usage = vault_mgr.property_usage(&prop.id).expect("usage");

    let vault = Arc::new(Mutex::new(vault_mgr));
    drive_schema_ui(vault, move |window| async move {
        window
            .global::<central_shell::SchemaUiBridge>()
            .set_content_model_open(true);
        wait_ms(Duration::from_millis(60)).await;
        let _ = click_label(&window, "CVS.SCM.240.101.DSK").await;
        let value = accessible_value(&window, "CVS.SCM.240.101.DSK")?;
        let expected = format!("stage_tag:{}", usage.object_count);
        if !value.contains(&expected) {
            return Err(format!("usage summary {value} missing {expected}"));
        }
        Ok(())
    });
}
