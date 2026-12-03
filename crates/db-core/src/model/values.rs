//! Shared property-value helpers and system property seed specs.

use crate::types::{LayoutType, ObjectDoc, ObjectId, PropertyFormat, PropertyValue};

/// Stable keys for system properties every object answers (`ENG.VLT.330.101.COR`).
pub const SYSTEM_PROPERTY_KEYS: &[&str] = &[
    "name",
    "description",
    "type",
    "created_date",
    "created_by",
    "last_modified_date",
    "last_modified_by",
    "last_opened_date",
    "links",
    "backlinks",
    "tag",
];

/// `(key, display name, format)` for seeding system property objects.
pub const SYSTEM_PROPERTY_SPECS: &[(&str, &str, PropertyFormat)] = &[
    ("name", "Name", PropertyFormat::Text),
    ("description", "Description", PropertyFormat::Text),
    ("type", "Type", PropertyFormat::Objects),
    ("created_date", "Created date", PropertyFormat::Date),
    ("created_by", "Created by", PropertyFormat::Objects),
    (
        "last_modified_date",
        "Last modified date",
        PropertyFormat::Date,
    ),
    (
        "last_modified_by",
        "Last modified by",
        PropertyFormat::Objects,
    ),
    ("last_opened_date", "Last opened date", PropertyFormat::Date),
    ("links", "Links", PropertyFormat::Objects),
    ("backlinks", "Backlinks", PropertyFormat::Objects),
    ("tag", "Tag", PropertyFormat::MultiSelect),
];

pub fn read_string_prop(doc: &ObjectDoc, key: &str) -> Option<String> {
    doc.public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
        .and_then(|value| match value {
            PropertyValue::Text(s)
            | PropertyValue::Select(s)
            | PropertyValue::Url(s)
            | PropertyValue::Email(s)
            | PropertyValue::Phone(s) => Some(s.clone()),
            PropertyValue::Object(id) => Some(id.clone()),
            _ => PropertyValue::as_text(value).map(str::to_string),
        })
}

pub fn read_bool_prop(doc: &ObjectDoc, key: &str) -> bool {
    doc.public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
        .and_then(PropertyValue::as_bool)
        .unwrap_or(false)
}

pub fn read_id_list_prop(doc: &ObjectDoc, key: &str) -> Vec<ObjectId> {
    match doc
        .public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
    {
        Some(PropertyValue::Objects(ids)) | Some(PropertyValue::Files(ids)) => ids.clone(),
        Some(PropertyValue::MultiSelect(ids)) => ids.clone(),
        Some(PropertyValue::Object(id)) => vec![id.clone()],
        Some(PropertyValue::Text(text)) if !text.is_empty() => vec![text.clone()],
        _ => Vec::new(),
    }
}

pub fn write_id_list_prop(ids: &[ObjectId]) -> PropertyValue {
    PropertyValue::Objects(ids.to_vec())
}

pub fn property_format_slug(format: &PropertyFormat) -> &'static str {
    match format {
        PropertyFormat::Text => "text",
        PropertyFormat::Number => "number",
        PropertyFormat::Select => "select",
        PropertyFormat::MultiSelect => "multi_select",
        PropertyFormat::Date => "date",
        PropertyFormat::FilesMedia => "files_media",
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

pub fn property_format_token(token: &str) -> PropertyFormat {
    match token {
        "number" => PropertyFormat::Number,
        "select" => PropertyFormat::Select,
        "multi_select" | "multiselect" => PropertyFormat::MultiSelect,
        "date" | "datetime" => PropertyFormat::Date,
        "files_media" | "files" | "file" => PropertyFormat::FilesMedia,
        "checkbox" | "boolean" => PropertyFormat::Checkbox,
        "url" => PropertyFormat::Url,
        "email" => PropertyFormat::Email,
        "phone" => PropertyFormat::Phone,
        // "relation" is the pre-rename token, still read from older vaults.
        "objects" | "object" | "relation" => PropertyFormat::Objects,
        "short_text" | "short" => PropertyFormat::ShortText,
        "long_text" | "long" => PropertyFormat::LongText,
        "markdown" | "md" => PropertyFormat::Markdown,
        _ => PropertyFormat::Text,
    }
}

pub fn layout_type_slug(layout: &LayoutType) -> &'static str {
    match layout {
        LayoutType::Basic => "basic",
        LayoutType::Profile => "profile",
        LayoutType::Action => "action",
        LayoutType::Note => "note",
        LayoutType::Bookmark => "bookmark",
        LayoutType::Set => "set",
        LayoutType::Collection => "collection",
    }
}

pub fn layout_type_from_slug(slug: &str) -> LayoutType {
    match slug {
        "profile" => LayoutType::Profile,
        "action" => LayoutType::Action,
        "note" => LayoutType::Note,
        "bookmark" => LayoutType::Bookmark,
        "set" => LayoutType::Set,
        "collection" => LayoutType::Collection,
        _ => LayoutType::Basic,
    }
}

/// Read compatibility: a single `Object(id)` → `Objects([id])`; option name → option id when resolved.
pub fn coerce_legacy_property_value(
    value: &PropertyValue,
    resolve_option_name: &dyn Fn(&str) -> Option<String>,
) -> PropertyValue {
    match value {
        PropertyValue::Object(id) => PropertyValue::Objects(vec![id.clone()]),
        PropertyValue::Select(name) => {
            if let Some(id) = resolve_option_name(name) {
                PropertyValue::Select(id)
            } else {
                value.clone()
            }
        }
        PropertyValue::MultiSelect(names) => {
            let resolved: Vec<String> = names
                .iter()
                .map(|name| resolve_option_name(name).unwrap_or_else(|| name.clone()))
                .collect();
            PropertyValue::MultiSelect(resolved)
        }
        other => other.clone(),
    }
}
