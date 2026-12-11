//! Task Done / Status / due date helpers (`ENG.VLT.310.234`, `ENG.VLT.320.221`,
//! `ENG.VLT.320.222`, `ENG.VLT.320.270`).

use crate::types::{ObjectDoc, PropertyValue};

/// Canonical due-date property key. Older vaults stored the same date as `due`.
pub const DUE_DATE_KEY: &str = "due_date";
/// Pre-rename key; still read when `due_date` is missing.
pub const DUE_DATE_LEGACY_KEY: &str = "due";
/// Private previous Status, used to restore when Done is unticked.
pub const STATUS_BEFORE_DONE_KEY: &str = "status_before_done";

pub const TASK_STATUS_BACKLOG: &str = "Backlog";
pub const TASK_STATUS_DESIGN: &str = "Design";
pub const TASK_STATUS_TODO: &str = "To do";
pub const TASK_STATUS_IN_PROGRESS: &str = "In progress";
pub const TASK_STATUS_DONE: &str = "Done";

/// Seeded Status options, in board-column order.
pub const TASK_STATUS_OPTIONS: &[(&str, &str, &str)] = &[
    ("opt-backlog", TASK_STATUS_BACKLOG, "blue"),
    ("opt-design", TASK_STATUS_DESIGN, "violet"),
    ("opt-todo", TASK_STATUS_TODO, "purple"),
    ("opt-in-progress", TASK_STATUS_IN_PROGRESS, "red"),
    ("opt-done", TASK_STATUS_DONE, "green"),
];

/// Maps stored Status labels onto the current names so old `Todo` / `In Progress`
/// values show as `To do` / `In progress`.
pub fn canonical_task_status(raw: &str) -> &str {
    match raw.trim() {
        "Todo" => TASK_STATUS_TODO,
        "In Progress" => TASK_STATUS_IN_PROGRESS,
        other => other,
    }
}

pub fn canonical_task_status_owned(raw: &str) -> String {
    canonical_task_status(raw).to_string()
}

/// True when two Status values name the same stage, including old spellings.
pub fn status_values_eq(left: &str, right: &str) -> bool {
    canonical_task_status(left) == canonical_task_status(right)
}

/// Stored spellings that count as the same Status stage for queries.
pub fn status_storage_aliases(raw: &str) -> &'static [&'static str] {
    match canonical_task_status(raw) {
        TASK_STATUS_TODO => &[TASK_STATUS_TODO, "Todo"],
        TASK_STATUS_IN_PROGRESS => &[TASK_STATUS_IN_PROGRESS, "In Progress"],
        TASK_STATUS_DONE => &[TASK_STATUS_DONE],
        TASK_STATUS_BACKLOG => &[TASK_STATUS_BACKLOG],
        TASK_STATUS_DESIGN => &[TASK_STATUS_DESIGN],
        _ => {
            const NONE: &[&str] = &[];
            NONE
        }
    }
}

/// Public then private property, with `due_date` falling back to legacy `due`.
pub fn doc_property<'a>(doc: &'a ObjectDoc, key: &str) -> Option<&'a PropertyValue> {
    if let Some(value) = doc
        .public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
    {
        return Some(value);
    }
    if key == DUE_DATE_KEY {
        return doc
            .public_properties
            .get(DUE_DATE_LEGACY_KEY)
            .or_else(|| doc.private_properties.get(DUE_DATE_LEGACY_KEY));
    }
    None
}

pub fn doc_status(doc: &ObjectDoc) -> String {
    match doc_property(doc, "status") {
        Some(PropertyValue::Select(s) | PropertyValue::Text(s)) => canonical_task_status_owned(s),
        _ => TASK_STATUS_BACKLOG.to_string(),
    }
}

pub fn object_is_done(doc: &ObjectDoc) -> bool {
    matches!(
        doc_property(doc, "done"),
        Some(PropertyValue::Boolean(true))
    )
}

/// True when this UI/schema key should not be shown as an editable property row.
pub fn is_hidden_task_property(key: &str) -> bool {
    key == STATUS_BEFORE_DONE_KEY
}

/// Display key for a stored property: legacy `due` is shown as `due_date`
/// unless the object already has `due_date`.
pub fn display_property_key<'a>(doc: &ObjectDoc, stored_key: &'a str) -> Option<&'a str> {
    if stored_key == "title" || is_hidden_task_property(stored_key) {
        return None;
    }
    if stored_key == DUE_DATE_LEGACY_KEY
        && (doc.public_properties.contains_key(DUE_DATE_KEY)
            || doc.private_properties.contains_key(DUE_DATE_KEY))
    {
        return None;
    }
    if stored_key == DUE_DATE_LEGACY_KEY {
        return Some(DUE_DATE_KEY);
    }
    Some(stored_key)
}
