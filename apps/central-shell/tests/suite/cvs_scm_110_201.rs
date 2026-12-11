//! Dewey: `CVS.SCM.110.201.DSK` — create a property in each of the eleven formats.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{model::property_format_of, PropertyFormat, VaultManager};
use schema_ui::{accessible_value, click_label, drive_schema_ui, wait_ms, SPACE};
use slint::ComponentHandle;
use ui_bridge::format_token;

pub fn cvs_scm_110_201_create_each_format() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = Arc::new(Mutex::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    let vault_after = vault.clone();
    drive_schema_ui(vault, |window| async move {
        let formats = [
            "text",
            "number",
            "select",
            "multi_select",
            "date",
            "files_media",
            "checkbox",
            "url",
            "email",
            "phone",
            "objects",
        ];
        for (index, format) in formats.iter().enumerate() {
            let bridge = window.global::<central_shell::SchemaUiBridge>();
            bridge.set_editing_property(false);
            bridge.set_property_dialog_name(slint::SharedString::from(format!("Fmt {index}")));
            bridge.set_property_dialog_format(slint::SharedString::from(*format));
            bridge.set_property_dialog_open(true);
            wait_ms(Duration::from_millis(30)).await;
            click_label(&window, "CVS.SCM.110.201.DSK@save").await?;
            wait_ms(Duration::from_millis(40)).await;
        }

        let bridge = window.global::<central_shell::SchemaUiBridge>();
        bridge.set_editing_property(true);
        bridge.set_property_dialog_format(slint::SharedString::from("objects"));
        bridge.set_property_dialog_open(true);
        wait_ms(Duration::from_millis(30)).await;
        let value = accessible_value(&window, "CVS.SCM.110.201.DSK@disabled:*")?;
        if !value.starts_with("disabled:") {
            return Err(format!("expected disabled format control, got {value}"));
        }
        Ok(())
    });

    let vault = vault_after.lock().expect("vault");
    let props = vault.property_objects(SPACE).expect("props");
    for format in [
        PropertyFormat::Text,
        PropertyFormat::Number,
        PropertyFormat::Select,
        PropertyFormat::MultiSelect,
        PropertyFormat::Date,
        PropertyFormat::FilesMedia,
        PropertyFormat::Checkbox,
        PropertyFormat::Url,
        PropertyFormat::Email,
        PropertyFormat::Phone,
        PropertyFormat::Objects,
    ] {
        assert!(
            props.iter().any(|doc| property_format_of(doc) == format),
            "missing format {} among {:?}",
            format_token(&format),
            props
                .iter()
                .map(|doc| format_token(&property_format_of(doc)))
                .collect::<Vec<_>>()
        );
    }
}
