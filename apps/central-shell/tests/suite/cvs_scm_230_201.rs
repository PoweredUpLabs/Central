//! Dewey: `CVS.SCM.230.201.DSK` — URL/email/phone/checkbox/files/date/object formats.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{model::property_format_of, PropertyFormat, VaultManager};
use schema_ui::{accessible_value, drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle;

pub fn cvs_scm_230_201_property_formats() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = Arc::new(Mutex::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    let vault_after = vault.clone();
    drive_schema_ui(vault, |window| async move {
        window
            .global::<central_shell::SchemaUiBridge>()
            .invoke_apply_eleven_formats();
        wait_ms(Duration::from_millis(60)).await;
        let value = accessible_value(&window, "CVS.SCM.230.201.DSK")?;
        for token in [
            "url",
            "email",
            "phone",
            "checkbox",
            "files_media",
            "date",
            "objects",
        ] {
            if !value.contains(token) {
                return Err(format!("formats probe missing {token}: {value}"));
            }
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let props = vault.property_objects(SPACE).expect("props");
    assert!(props
        .iter()
        .any(|doc| property_format_of(doc) == PropertyFormat::Url));
    assert!(props
        .iter()
        .any(|doc| property_format_of(doc) == PropertyFormat::Email));
    assert!(props
        .iter()
        .any(|doc| property_format_of(doc) == PropertyFormat::Objects));
}
