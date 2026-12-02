//! Dewey: `CVS.SCM.230.206.DSK` — short text, long text, markdown.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{model::property_format_of, PropertyFormat, VaultManager};
use schema_ui::{accessible_value, drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle;

pub fn cvs_scm_230_206_short_long_markdown() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = Arc::new(Mutex::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    let vault_after = vault.clone();
    drive_schema_ui(vault, |window| async move {
        window
            .global::<central_shell::SchemaUiBridge>()
            .invoke_apply_short_long_md();
        wait_ms(Duration::from_millis(40)).await;
        let value = accessible_value(&window, "CVS.SCM.230.206.DSK")?;
        for token in ["short_text", "long_text", "markdown"] {
            if !value.contains(token) {
                return Err(format!("missing {token} in {value}"));
            }
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let props = vault.property_objects(SPACE).expect("props");
    assert!(props
        .iter()
        .any(|doc| property_format_of(doc) == PropertyFormat::ShortText));
    assert!(props
        .iter()
        .any(|doc| property_format_of(doc) == PropertyFormat::LongText));
    assert!(props
        .iter()
        .any(|doc| property_format_of(doc) == PropertyFormat::Markdown));
}
