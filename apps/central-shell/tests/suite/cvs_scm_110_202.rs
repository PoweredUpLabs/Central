//! Dewey: `CVS.SCM.110.202.DSK` — deleting a type asks keep vs bin objects.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{ObjectType, VaultManager};
use schema_ui::{click_label, drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle;

pub fn cvs_scm_110_202_type_delete_keep_or_bin() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault_mgr = VaultManager::init_or_load(dir.path()).expect("vault");
    let keep_type = vault_mgr
        .create_type_object(
            SPACE,
            "keep_type",
            "Keep Type",
            "Keep Types",
            db_core::ObjectLayout::Basic,
        )
        .expect("type");
    let keep_obj = vault_mgr
        .create_object(
            SPACE,
            ObjectType::Custom("keep_type".into()),
            "Keep Me",
            None,
        )
        .expect("obj");
    let bin_type = vault_mgr
        .create_type_object(
            SPACE,
            "bin_type",
            "Bin Type",
            "Bin Types",
            db_core::ObjectLayout::Basic,
        )
        .expect("type");
    let bin_obj = vault_mgr
        .create_object(SPACE, ObjectType::Custom("bin_type".into()), "Bin Me", None)
        .expect("obj");

    let vault = Arc::new(Mutex::new(vault_mgr));
    let vault_after = vault.clone();
    let keep_type_id = keep_type.id.clone();
    let bin_type_id = bin_type.id.clone();
    drive_schema_ui(vault, move |window| async move {
        let bridge = window.global::<central_shell::SchemaUiBridge>();
        bridge.set_type_delete_id(slint::SharedString::from(keep_type_id));
        bridge.set_type_delete_name(slint::SharedString::from("Keep Type"));
        bridge.set_type_delete_open(true);
        wait_ms(Duration::from_millis(30)).await;
        click_label(&window, "CVS.SCM.110.202.DSK@keep").await?;
        wait_ms(Duration::from_millis(40)).await;

        bridge.set_type_delete_id(slint::SharedString::from(bin_type_id));
        bridge.set_type_delete_name(slint::SharedString::from("Bin Type"));
        bridge.set_type_delete_open(true);
        wait_ms(Duration::from_millis(30)).await;
        click_label(&window, "CVS.SCM.110.202.DSK@bin-objects").await?;
        wait_ms(Duration::from_millis(40)).await;
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    assert!(
        !vault.is_object_archived(&keep_obj.id).expect("arch"),
        "keep path must leave objects unarchived"
    );
    assert!(
        vault.is_object_archived(&bin_obj.id).expect("arch"),
        "bin path must archive objects"
    );
}
