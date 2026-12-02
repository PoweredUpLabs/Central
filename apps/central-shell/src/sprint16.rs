//! Sprint 16 shell projection. Object lists go through `VaultManager::query_objects`.
//! Template rows use `list_type_templates` because ordinary queries leave them out.

use std::sync::{Arc, Mutex};

use db_core::{
    library::render_display_value, DisplayFormat, LibraryPropertyDraft, ObjectDoc, ObjectType,
    PropertyFormat, PropertyLibraryRecord, PropertyValue, QueryCapability, VaultError,
    VaultManager,
};
use slint::{ComponentHandle, SharedString};

use crate::CentralWin11Shell;

const SPACE: &str = "space-personal-vault";

pub fn wire_sprint16(window: &CentralWin11Shell, vault: Arc<Mutex<VaultManager>>) {
    if let Err(err) = project(window, &vault.lock().expect("sprint 16 vault")) {
        set_failure(window, &err);
    }

    bind_callback(
        window,
        &vault,
        |window, vault| {
            let owner = QueryCapability::owner();
            let templates = vault.list_type_templates(SPACE, "task", &owner)?;
            let default_id = vault.default_template_id(SPACE, "task")?;
            let offered = templates
                .iter()
                .find(|doc| Some(doc.id.as_str()) == default_id.as_deref())
                .map(|doc| doc.title().to_string())
                .unwrap_or_default();
            window
                .global::<crate::Sprint16Bridge>()
                .set_offered_title(SharedString::from(offered));
            project(window, vault)
        },
        CallbackKind::Picker,
    );

    bind_callback(
        window,
        &vault,
        |window, vault| {
            if let Some(doc) = stamped_doc(vault)? {
                vault.copy_template_values_forward(&doc.id)?;
            }
            project(window, vault)
        },
        CallbackKind::Stamp,
    );

    bind_callback(
        window,
        &vault,
        |window, vault| {
            window
                .global::<crate::Sprint16Bridge>()
                .set_library_refreshed(true);
            project(window, vault)
        },
        CallbackKind::Library,
    );

    bind_callback(
        window,
        &vault,
        |window, vault| {
            let rejected = apply_property_formats(vault)?;
            window
                .global::<crate::Sprint16Bridge>()
                .set_link_rejection(SharedString::from(rejected));
            project(window, vault)
        },
        CallbackKind::Formats,
    );

    bind_callback(
        window,
        &vault,
        |window, vault| {
            apply_display_formats(vault)?;
            project(window, vault)
        },
        CallbackKind::Display,
    );

    bind_callback(
        window,
        &vault,
        |window, vault| {
            let hidden = vault.list_type_library(SPACE, true)?;
            for record in hidden.into_iter().filter(|record| record.hidden) {
                vault.restore_type(SPACE, &record.type_key)?;
            }
            project(window, vault)
        },
        CallbackKind::Types,
    );
}

#[derive(Clone, Copy)]
enum CallbackKind {
    Picker,
    Stamp,
    Library,
    Formats,
    Display,
    Types,
}

fn bind_callback<F>(
    window: &CentralWin11Shell,
    vault: &Arc<Mutex<VaultManager>>,
    action: F,
    kind: CallbackKind,
) where
    F: Fn(&CentralWin11Shell, &VaultManager) -> Result<(), VaultError> + Send + 'static,
{
    let vault = vault.clone();
    let weak = window.as_weak();
    let invoke = move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let vault = vault.lock().expect("sprint 16 vault");
        if let Err(err) = action(&window, &vault) {
            let bridge = window.global::<crate::Sprint16Bridge>();
            let message = SharedString::from(format!("error:{err}"));
            match kind {
                CallbackKind::Picker => bridge.set_picker_summary(message),
                CallbackKind::Stamp => bridge.set_stamp_summary(message),
                CallbackKind::Library => bridge.set_library_summary(message),
                CallbackKind::Formats => bridge.set_formats_summary(message),
                CallbackKind::Display => bridge.set_display_summary(message),
                CallbackKind::Types => bridge.set_types_summary(message),
            }
        }
    };

    let bridge = window.global::<crate::Sprint16Bridge>();
    match kind {
        CallbackKind::Picker => bridge.on_offer_default_template(invoke),
        CallbackKind::Stamp => bridge.on_copy_template_forward(invoke),
        CallbackKind::Library => bridge.on_refresh_property_library(invoke),
        CallbackKind::Formats => bridge.on_apply_property_formats(invoke),
        CallbackKind::Display => bridge.on_apply_display_formats(invoke),
        CallbackKind::Types => bridge.on_restore_hidden_type(invoke),
    }
}

fn set_failure(window: &CentralWin11Shell, err: &VaultError) {
    let message = SharedString::from(format!("error:{err}"));
    let bridge = window.global::<crate::Sprint16Bridge>();
    bridge.set_picker_summary(message.clone());
    bridge.set_stamp_summary(message.clone());
    bridge.set_library_summary(message.clone());
    bridge.set_formats_summary(message.clone());
    bridge.set_display_summary(message.clone());
    bridge.set_types_summary(message);
}

fn project(window: &CentralWin11Shell, vault: &VaultManager) -> Result<(), VaultError> {
    let bridge = window.global::<crate::Sprint16Bridge>();
    let offered = bridge.get_offered_title().to_string();
    let refreshed = bridge.get_library_refreshed();
    let rejection = bridge.get_link_rejection().to_string();
    let picker = picker_summary(vault, &offered)?;
    let stamp = stamp_summary(vault)?;
    let (library, swatches) = library_summary(vault, refreshed)?;
    let formats = formats_summary(vault, &rejection)?;
    let display = display_summary(vault)?;
    let types = types_summary(vault)?;

    bridge.set_picker_summary(SharedString::from(picker));
    bridge.set_stamp_summary(SharedString::from(stamp));
    bridge.set_library_summary(SharedString::from(library));
    bridge.set_formats_summary(SharedString::from(formats));
    bridge.set_display_summary(SharedString::from(display));
    bridge.set_types_summary(SharedString::from(types));
    bridge.set_option_0_name(SharedString::from(swatches[0].0.clone()));
    bridge.set_option_0_token(SharedString::from(swatches[0].1.clone()));
    bridge.set_option_1_name(SharedString::from(swatches[1].0.clone()));
    bridge.set_option_1_token(SharedString::from(swatches[1].1.clone()));
    Ok(())
}

fn owner() -> QueryCapability {
    QueryCapability::owner()
}

fn picker_summary(vault: &VaultManager, offered: &str) -> Result<String, VaultError> {
    let templates = vault.list_type_templates(SPACE, "task", &owner())?;
    let default_id = vault.default_template_id(SPACE, "task")?;
    let titles = templates
        .iter()
        .map(|doc| doc.title())
        .collect::<Vec<_>>()
        .join("|");
    let default_title = templates
        .iter()
        .find(|doc| Some(doc.id.as_str()) == default_id.as_deref())
        .map(|doc| doc.title())
        .unwrap_or("");
    Ok(format!(
        "titles:{titles}|default:{default_title}|offered:{offered}"
    ))
}

fn stamped_doc(vault: &VaultManager) -> Result<Option<ObjectDoc>, VaultError> {
    let docs = vault.query_objects(SPACE, None, &[], Some(&owner()))?;
    Ok(docs.into_iter().find(|doc| {
        doc.public_properties
            .contains_key(db_core::SOURCE_TEMPLATE_ID_KEY)
    }))
}

fn stamp_summary(vault: &VaultManager) -> Result<String, VaultError> {
    let Some(doc) = stamped_doc(vault)? else {
        return Ok("empty".to_string());
    };
    let stamp = vault.template_stamp(&doc.id)?;
    let notes = doc
        .public_properties
        .get("notes")
        .and_then(PropertyValue::as_text)
        .unwrap_or("");
    let newer = if stamp.version_is_newer() {
        "true"
    } else {
        "false"
    };
    Ok(format!(
        "readonly:true|template:{}|stamped:{}|current:{}|newer:{newer}|notes:{notes}",
        stamp.template_title, stamp.stamped_version, stamp.current_version
    ))
}

fn library_summary(
    vault: &VaultManager,
    refreshed: bool,
) -> Result<(String, [(String, String); 2]), VaultError> {
    let mut rows = vault.list_library_properties(SPACE, false)?;
    rows.retain(|row| {
        if row.options.is_empty() {
            return false;
        }
        // Seeded status/priority stay in the registry; the library screen shows user props.
        vault
            .property_object_by_key(SPACE, &row.key)
            .ok()
            .flatten()
            .map(|doc| {
                !doc.public_properties
                    .get("is_system")
                    .and_then(db_core::PropertyValue::as_bool)
                    .unwrap_or(false)
            })
            .unwrap_or(true)
    });
    rows.sort_by(|left, right| left.key.cmp(&right.key));
    let Some(record) = rows.first() else {
        return Ok(("empty".to_string(), blank_swatches()));
    };
    let mut options = record.options.clone();
    options.sort_by(|left, right| left.name.cmp(&right.name));
    let option_text = options
        .iter()
        .map(|option| format!("{}#{}", option.name, option.color_token))
        .collect::<Vec<_>>()
        .join(",");
    let types = record.used_by_types.join(",");
    let users = vault.objects_using_property(SPACE, &record.key, &owner())?;
    let objects = users
        .iter()
        .map(|doc| doc.title())
        .collect::<Vec<_>>()
        .join(",");
    let refreshed = if refreshed { "true" } else { "false" };
    let summary = format!(
        "format:{}|options:{option_text}|types:{types}|objects:{objects}|refreshed:{refreshed}",
        format_token(&record.format)
    );
    let mut swatches = blank_swatches();
    for (index, option) in options.iter().take(2).enumerate() {
        swatches[index] = (option.name.clone(), option.color_token.clone());
    }
    Ok((summary, swatches))
}

fn blank_swatches() -> [(String, String); 2] {
    [
        (String::new(), String::new()),
        (String::new(), String::new()),
    ]
}

fn formats_summary(vault: &VaultManager, rejection: &str) -> Result<String, VaultError> {
    if vault.library_property(SPACE, "website")?.is_none() {
        return Ok("pending".to_string());
    }
    let Some(sample) = find_titled(vault, Some(&ObjectType::Task), "Format sample")? else {
        return Ok("error:missing format sample".to_string());
    };
    let due = vault
        .library_property(SPACE, "due_on")?
        .ok_or_else(|| VaultError::ObjectNotFound("due_on".into()))?;
    let starts = vault
        .library_property(SPACE, "starts_at")?
        .ok_or_else(|| VaultError::ObjectNotFound("starts_at".into()))?;
    let related = vault
        .library_property(SPACE, "related_task")?
        .ok_or_else(|| VaultError::ObjectNotFound("related_task".into()))?;
    let linked = linked_type(vault, &sample)?;
    Ok(format!(
        "url:{}|email:{}|phone:{}|checkbox:{}|files:{}|date:{}:{}|datetime:{}:{}|objects:{}|linked:{linked}|rejected:{rejection}",
        text_of(&sample, "website"),
        text_of(&sample, "contact_email"),
        text_of(&sample, "contact_phone"),
        bool_of(&sample, "confirmed"),
        text_of(&sample, "attachments"),
        datetime_of(&sample, "due_on"),
        time_flag(due.date_includes_time),
        datetime_of(&sample, "starts_at"),
        time_flag(starts.date_includes_time),
        related.relation_type_keys.join(",")
    ))
}

fn display_summary(vault: &VaultManager) -> Result<String, VaultError> {
    if vault.library_property(SPACE, "currency")?.is_none() {
        return Ok("pending".to_string());
    }
    let Some(sample) = find_titled(vault, Some(&ObjectType::Note), "Display sample")? else {
        return Ok("error:missing display sample".to_string());
    };
    let mut parts = Vec::new();
    for key in [
        "currency",
        "percent",
        "rating",
        "duration",
        "date_range",
        "map_point",
    ] {
        let record = vault
            .library_property(SPACE, key)?
            .ok_or_else(|| VaultError::ObjectNotFound(key.into()))?;
        let format = record
            .display_format
            .ok_or_else(|| VaultError::ObjectNotFound(key.into()))?;
        let value = sample
            .public_properties
            .get(key)
            .ok_or_else(|| VaultError::ObjectNotFound(key.into()))?;
        parts.push(format!("{key}:{}", render_display_value(format, value)));
    }
    Ok(parts.join("|"))
}

fn types_summary(vault: &VaultManager) -> Result<String, VaultError> {
    let rows = vault.list_type_library(SPACE, true)?;
    let installed = rows
        .iter()
        .filter(|row| !row.hidden)
        .map(|row| row.singular_name.as_str())
        .collect::<Vec<_>>()
        .join(",");
    let hidden = rows
        .iter()
        .filter(|row| row.hidden)
        .map(|row| row.singular_name.as_str())
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!("installed:[{installed}]|hidden:[{hidden}]"))
}

fn apply_property_formats(vault: &VaultManager) -> Result<String, VaultError> {
    let sample = vault.create_object(SPACE, ObjectType::Task, "Format sample", None)?;
    let allowed = vault.create_object(SPACE, ObjectType::Task, "Allowed target", None)?;
    let blocked = vault.create_object(SPACE, ObjectType::Note, "Blocked target", None)?;

    define_format(vault, "Website", PropertyFormat::Url, false, &[])?;
    define_format(vault, "Contact email", PropertyFormat::Email, false, &[])?;
    define_format(vault, "Contact phone", PropertyFormat::Phone, false, &[])?;
    define_format(vault, "Confirmed", PropertyFormat::Checkbox, false, &[])?;
    define_format(vault, "Attachments", PropertyFormat::FilesMedia, false, &[])?;
    define_format(vault, "Due on", PropertyFormat::Date, false, &[])?;
    define_format(vault, "Starts at", PropertyFormat::Date, true, &[])?;
    define_format(
        vault,
        "Related task",
        PropertyFormat::Objects,
        false,
        &["task"],
    )?;

    vault.assign_library_value(&sample.id, "website", "https://central.local")?;
    vault.assign_library_value(&sample.id, "contact_email", "ada@central.local")?;
    vault.assign_library_value(&sample.id, "contact_phone", "+13125550100")?;
    vault.assign_library_value(&sample.id, "confirmed", "true")?;
    vault.assign_library_value(&sample.id, "attachments", "brief.pdf")?;
    vault.assign_library_value(&sample.id, "due_on", "1767225600123")?;
    vault.assign_library_value(&sample.id, "starts_at", "1767229200000")?;
    vault.assign_library_value(&sample.id, "related_task", &allowed.id)?;

    match vault.assign_library_value(&sample.id, "related_task", &blocked.id) {
        Err(VaultError::ObjectLinkTypeRejected { .. }) => Ok("note".to_string()),
        Ok(_) => Err(VaultError::ObjectLinkTypeRejected {
            target_id: blocked.id,
        }),
        Err(err) => Err(err),
    }
}

fn apply_display_formats(vault: &VaultManager) -> Result<(), VaultError> {
    let sample = vault.create_object(SPACE, ObjectType::Note, "Display sample", None)?;
    let specs = [
        (
            "Currency",
            PropertyFormat::Number,
            DisplayFormat::Currency,
            "12.5",
        ),
        (
            "Percent",
            PropertyFormat::Number,
            DisplayFormat::Percent,
            "0.25",
        ),
        ("Rating", PropertyFormat::Number, DisplayFormat::Rating, "4"),
        (
            "Duration",
            PropertyFormat::Number,
            DisplayFormat::Duration,
            "90",
        ),
        (
            "Date range",
            PropertyFormat::Text,
            DisplayFormat::DateRange,
            "2026-01-01/2026-01-05",
        ),
        (
            "Map point",
            PropertyFormat::Text,
            DisplayFormat::MapPoint,
            "41.88, -87.63",
        ),
    ];
    for (name, format, display, raw) in specs {
        let record = vault.define_library_property(
            SPACE,
            LibraryPropertyDraft {
                name: name.to_string(),
                format,
                options: Vec::new(),
                date_includes_time: false,
                relation_type_keys: Vec::new(),
                display_format: Some(display),
                type_keys: vec!["note".to_string()],
            },
        )?;
        vault.assign_library_value(&sample.id, &record.key, raw)?;
    }
    Ok(())
}

fn define_format(
    vault: &VaultManager,
    name: &str,
    format: PropertyFormat,
    date_includes_time: bool,
    relation_type_keys: &[&str],
) -> Result<PropertyLibraryRecord, VaultError> {
    vault.define_library_property(
        SPACE,
        LibraryPropertyDraft {
            name: name.to_string(),
            format,
            options: Vec::new(),
            date_includes_time,
            relation_type_keys: relation_type_keys
                .iter()
                .map(|key| (*key).to_string())
                .collect(),
            display_format: None,
            type_keys: vec!["task".to_string()],
        },
    )
}

fn find_titled(
    vault: &VaultManager,
    object_type: Option<&ObjectType>,
    title: &str,
) -> Result<Option<ObjectDoc>, VaultError> {
    let docs = vault.query_objects(SPACE, object_type, &[], Some(&owner()))?;
    Ok(docs.into_iter().find(|doc| doc.title() == title))
}

fn linked_type(vault: &VaultManager, sample: &ObjectDoc) -> Result<String, VaultError> {
    let Some(value) = sample.public_properties.get("related_task") else {
        return Ok("missing".to_string());
    };
    let target_id = match value {
        PropertyValue::Relation(id) => id.clone(),
        PropertyValue::Objects(ids) => ids.first().cloned().unwrap_or_default(),
        _ => return Ok("missing".to_string()),
    };
    if target_id.is_empty() {
        return Ok("missing".to_string());
    }
    let docs = vault.query_objects(SPACE, None, &[], Some(&owner()))?;
    Ok(docs
        .iter()
        .find(|doc| doc.id == target_id)
        .map(|doc| doc.object_type.canonical_name().to_string())
        .unwrap_or_else(|| "missing".to_string()))
}

fn text_of(doc: &ObjectDoc, key: &str) -> String {
    match doc.public_properties.get(key) {
        Some(PropertyValue::Files(ids) | PropertyValue::Objects(ids)) => {
            if ids.is_empty() {
                "missing".to_string()
            } else {
                ids.join(", ")
            }
        }
        Some(value) => value.as_text().unwrap_or("missing").to_string(),
        None => "missing".to_string(),
    }
}

fn bool_of(doc: &ObjectDoc, key: &str) -> &'static str {
    match doc
        .public_properties
        .get(key)
        .and_then(PropertyValue::as_bool)
    {
        Some(true) => "true",
        Some(false) => "false",
        None => "missing",
    }
}

fn datetime_of(doc: &ObjectDoc, key: &str) -> String {
    match doc.public_properties.get(key) {
        Some(PropertyValue::DateTime(millis)) => millis.to_string(),
        _ => "missing".to_string(),
    }
}

fn time_flag(includes_time: bool) -> &'static str {
    if includes_time {
        "time"
    } else {
        "notime"
    }
}

fn format_token(format: &PropertyFormat) -> &'static str {
    match format {
        PropertyFormat::Text => "text",
        PropertyFormat::Number => "number",
        PropertyFormat::Select => "select",
        PropertyFormat::MultiSelect => "multi_select",
        PropertyFormat::Date => "date",
        PropertyFormat::FilesMedia => "files",
        PropertyFormat::Checkbox => "checkbox",
        PropertyFormat::Url => "url",
        PropertyFormat::Email => "email",
        PropertyFormat::Phone => "phone",
        PropertyFormat::Objects => "objects",
        PropertyFormat::ShortText => "short_text",
        PropertyFormat::LongText => "long_text",
        PropertyFormat::Markdown => "markdown",
    }
}
