//! Dewey: `CVS.SCM.220.301.DSK` — view default template and name pre-fill.

#[path = "support/templates57.rs"]
mod templates57;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{ObjectType, Prefill, VaultManager};
use slint::{ComponentHandle, SharedString};
use templates57::{
    accessible_value, click_label, drive_templates_ui, set_shared, templates, wait_ms, SPACE,
};

pub fn cvs_scm_220_301_view_default_template_and_prefill() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault_mgr = VaultManager::init_or_load(dir.path()).expect("vault");
    let template = vault_mgr
        .create_type_template(SPACE, "page", "Brief", BTreeMap::new(), false)
        .expect("template");
    let view = vault_mgr
        .create_object(SPACE, ObjectType::View, "Board", None)
        .expect("view");

    let vault = Arc::new(Mutex::new(vault_mgr));
    let vault_after = vault.clone();
    let template_id = template.id.clone();
    let view_id = view.id.clone();
    drive_templates_ui(vault, move |window| async move {
        set_shared(&window, "page");
        window
            .global::<central_shell::Sprint15Chrome>()
            .set_open(false);
        window.global::<central_shell::ShlBnt>().set_open(false);
        window
            .global::<central_shell::CentralUiBridge>()
            .set_active_view_mode(SharedString::from("query_view"));
        let views = window.global::<central_shell::ViewsUiBridge>();
        views.set_owner_id(SharedString::from(SPACE));
        views.set_open_menu(SharedString::from("view_settings"));
        wait_ms(Duration::from_millis(40)).await;
        let bridge = templates(&window);
        bridge.set_view_id(SharedString::from(view_id.as_str()));
        bridge.set_view_owner_id(SharedString::from(SPACE));
        bridge.set_view_template_id(SharedString::from(template_id.as_str()));
        bridge.set_view_prefill(SharedString::from("empty"));
        click_label(&window, "CVS.SCM.220.301.DSK#button").await?;
        wait_ms(Duration::from_millis(40)).await;
        let value = accessible_value(&window, "CVS.SCM.220.301.DSK#button")?;
        if !value.contains(&template_id) || !value.contains("prefill:empty") {
            return Err(format!("view template digest was {value}"));
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let defaults = vault.view_defaults(&view.id).expect("defaults");
    assert_eq!(defaults.template_id, template.id);
    assert_eq!(defaults.prefill_name, Prefill::Empty);
}
