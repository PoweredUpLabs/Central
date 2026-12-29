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

        // Objects property limited to two types ("Limited link" -> task, note).
        let bridge = window.global::<central_shell::SchemaUiBridge>();
        bridge.set_editing_property(false);
        bridge.set_property_dialog_name("Limited link".into());
        bridge.set_property_dialog_format("objects".into());
        bridge.set_property_allowed_types("task, note".into());
        bridge.set_property_dialog_open(true);
        wait_ms(Duration::from_millis(30)).await;
        click_label(&window, "CVS.SCM.110.201.DSK@save").await?;
        wait_ms(Duration::from_millis(40)).await;

        // A date property with a time: the switch is saved with it.
        bridge.set_editing_property(false);
        bridge.set_property_dialog_name("Starts".into());
        bridge.set_property_dialog_format("date".into());
        bridge.set_property_dialog_include_time(true);
        bridge.set_property_dialog_open(true);
        wait_ms(Duration::from_millis(30)).await;
        click_label(&window, "CVS.SCM.110.201.DSK@save").await?;
        wait_ms(Duration::from_millis(40)).await;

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

    let starts = props
        .iter()
        .find(|doc| db_core::model::property_name_of(doc) == "Starts")
        .expect("Starts property");
    let record = |doc| {
        vault
            .library_record_from_property_object(doc)
            .expect("record")
    };
    assert!(record(starts).date_includes_time);
    let off = vault
        .set_property_date_includes_time(&starts.id, false)
        .expect("switch off");
    assert!(!record(&off).date_includes_time);

    let across = props
        .iter()
        .find(|doc| db_core::model::property_name_of(doc) == "Limited link")
        .expect("Limited link property");
    let task_obj = vault
        .create_object(SPACE, db_core::ObjectType::Task, "T1", None)
        .expect("task");
    let note_obj = vault
        .create_object(SPACE, db_core::ObjectType::Note, "N1", None)
        .expect("note");
    let proj_obj = vault
        .create_object(SPACE, db_core::ObjectType::Project, "P1", None)
        .expect("project");
    vault
        .validate_value(
            &across.id,
            &db_core::PropertyValue::Objects(vec![task_obj.id, note_obj.id]),
        )
        .expect("task and note should be allowed");
    assert!(
        vault
            .validate_value(
                &across.id,
                &db_core::PropertyValue::Objects(vec![proj_obj.id])
            )
            .is_err(),
        "project should be rejected by the allowed types"
    );
}
