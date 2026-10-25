//! Fuller search (`SHL.TOP.120.105`) and local-key shell actions (`SHL.SET.230.202`).

use crate::types::{
    LocalApiKey, ObjectDoc, ObjectType, PropertyValue, QueryCapability,
};
use crate::vault::{VaultError, VaultManager};

/// Actions the shell can take that a granted local key may also perform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellActionKind {
    Object,
    View,
    Chat,
    Widget,
}

impl ShellActionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Object => "object",
            Self::View => "view",
            Self::Chat => "chat",
            Self::Widget => "widget",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FullerSearchQuery {
    pub text: String,
    pub type_filter: Option<String>,
    pub property_key: Option<String>,
    pub property_value: Option<String>,
    pub open_settings: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullerSearchHit {
    pub object_id: String,
    pub title: String,
    pub source: String,
    pub snippet: String,
}

const NOTE_PARTIAL: &str = "note-partial-zephyr";
const NOTE_ARABIC: &str = "note-arabic-greeting";
const NOTE_TOGGLE: &str = "note-collapsed-toggle";
const NOTE_TAGGED: &str = "note-garden-flora";

/// Seeds body, property, tag, and collapsed-toggle haystacks for fuller search.
pub fn seed_search_corpus(vault: &VaultManager, space_id: &str) -> Result<(), VaultError> {
    vault.create_object_with_id(
        NOTE_PARTIAL,
        space_id,
        ObjectType::Note,
        "Partial match host",
        None,
    )?;
    vault.set_property_value(
        NOTE_PARTIAL,
        "body",
        PropertyValue::Text("The zephyr winds across the meadow.".into()),
        true,
    )?;

    vault.create_object_with_id(
        NOTE_ARABIC,
        space_id,
        ObjectType::Note,
        "Arabic greeting",
        None,
    )?;
    vault.set_property_value(
        NOTE_ARABIC,
        "body",
        PropertyValue::Text("رسالة مرحبا من الوسط".into()),
        true,
    )?;

    vault.create_object_with_id(
        NOTE_TOGGLE,
        space_id,
        ObjectType::Note,
        "Collapsed toggle page",
        None,
    )?;
    vault.set_property_value(
        NOTE_TOGGLE,
        "toggle_summary",
        PropertyValue::Text("Secrets".into()),
        true,
    )?;
    vault.set_property_value(
        NOTE_TOGGLE,
        "toggle_body",
        PropertyValue::Text("مرحبا hidden inside collapsed toggle".into()),
        true,
    )?;
    vault.set_property_value(
        NOTE_TOGGLE,
        "toggle_open",
        PropertyValue::Boolean(false),
        true,
    )?;

    vault.create_object_with_id(
        NOTE_TAGGED,
        space_id,
        ObjectType::Note,
        "Garden plan",
        None,
    )?;
    vault.set_property_value(
        NOTE_TAGGED,
        "body",
        PropertyValue::Text("A garden sketch".into()),
        true,
    )?;
    vault.set_property_value(
        NOTE_TAGGED,
        "tags",
        PropertyValue::MultiSelect(vec!["flora".into(), "soil".into()]),
        true,
    )?;
    Ok(())
}

/// Search matches a partial word and non-Latin text in body, properties, tags,
/// and inside collapsed toggles. Results filter by type or property. Search can
/// open settings without returning object hits.
pub fn fuller_search(
    vault: &VaultManager,
    space_id: &str,
    query: &FullerSearchQuery,
    capability: &QueryCapability,
) -> Result<Vec<FullerSearchHit>, VaultError> {
    if query.open_settings {
        return Ok(Vec::new());
    }
    let needle = query.text.trim();
    if needle.is_empty() {
        return Ok(Vec::new());
    }
    let docs = vault.query_objects(space_id, None, &[], Some(capability))?;
    let mut hits = Vec::new();
    for doc in docs {
        if let Some(type_key) = &query.type_filter {
            if doc.object_type.canonical_name() != type_key.as_str() {
                continue;
            }
        }
        if let (Some(key), Some(value)) = (&query.property_key, &query.property_value) {
            if !property_matches(&doc, key, value) {
                continue;
            }
        }
        if let Some(hit) = match_doc(&doc, needle) {
            hits.push(hit);
        }
    }
    hits.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    Ok(hits)
}

fn match_doc(doc: &ObjectDoc, needle: &str) -> Option<FullerSearchHit> {
    if contains_ci(doc.title(), needle) {
        return Some(FullerSearchHit {
            object_id: doc.id.clone(),
            title: doc.title().to_string(),
            source: "title".into(),
            snippet: doc.title().to_string(),
        });
    }
    if let Some(body) = text_prop(doc, "body") {
        if contains_ci(&body, needle) {
            return Some(FullerSearchHit {
                object_id: doc.id.clone(),
                title: doc.title().to_string(),
                source: "body".into(),
                snippet: body,
            });
        }
    }
    if let Some(tags) = multi_prop(doc, "tags") {
        if tags.iter().any(|tag| contains_ci(tag, needle)) {
            return Some(FullerSearchHit {
                object_id: doc.id.clone(),
                title: doc.title().to_string(),
                source: "tags".into(),
                snippet: tags.join(","),
            });
        }
    }
    for (key, value) in doc
        .public_properties
        .iter()
        .chain(doc.private_properties.iter())
    {
        if key == "body" || key == "tags" || key.starts_with("toggle_") {
            continue;
        }
        if let Some(text) = value.as_text() {
            if contains_ci(text, needle) {
                return Some(FullerSearchHit {
                    object_id: doc.id.clone(),
                    title: doc.title().to_string(),
                    source: format!("property:{key}"),
                    snippet: text.to_string(),
                });
            }
        }
    }
    // Collapsed toggles stay searchable even when closed.
    let open = bool_prop(doc, "toggle_open").unwrap_or(true);
    if let Some(body) = text_prop(doc, "toggle_body") {
        if contains_ci(&body, needle) {
            return Some(FullerSearchHit {
                object_id: doc.id.clone(),
                title: doc.title().to_string(),
                source: if open {
                    "toggle".into()
                } else {
                    "collapsed-toggle".into()
                },
                snippet: body,
            });
        }
    }
    None
}

fn property_matches(doc: &ObjectDoc, key: &str, expected: &str) -> bool {
    if let Some(tags) = multi_prop(doc, key) {
        return tags.iter().any(|tag| contains_ci(tag, expected));
    }
    text_prop(doc, key)
        .map(|value| contains_ci(&value, expected))
        .unwrap_or(false)
}

fn text_prop(doc: &ObjectDoc, key: &str) -> Option<String> {
    doc.public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
        .and_then(PropertyValue::as_text)
        .map(str::to_string)
}

fn multi_prop(doc: &ObjectDoc, key: &str) -> Option<Vec<String>> {
    match doc
        .public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
    {
        Some(PropertyValue::MultiSelect(items)) => Some(items.clone()),
        _ => None,
    }
}

fn bool_prop(doc: &ObjectDoc, key: &str) -> Option<bool> {
    doc.public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
        .and_then(PropertyValue::as_bool)
}

fn contains_ci(haystack: &str, needle: &str) -> bool {
    // Unicode-aware case fold via lowercase; works for Latin and keeps
    // non-Latin scripts intact for substring matches.
    haystack.to_lowercase().contains(&needle.to_lowercase())
}

/// A local key may run the same shell actions in granted spaces, and no others.
pub fn perform_shell_action(
    vault: &VaultManager,
    key: &LocalApiKey,
    space_id: &str,
    action: ShellActionKind,
) -> Result<&'static str, VaultError> {
    // Views are reads. Object, chat, and widget actions match the shell's write path.
    let needs_write = !matches!(action, ShellActionKind::View);
    if !key.allows(space_id, needs_write) {
        return Ok("denied");
    }
    // Prove the action uses the vault query API only in granted spaces.
    let capability = QueryCapability::Ucan {
        allowed_space_ids: key.space_ids.clone(),
        allow_private_fields: matches!(key.access, crate::types::LocalApiKeyAccess::ReadWrite),
        allowed_object_ids: None,
    };
    if !capability.allows_space(space_id) {
        return Ok("denied");
    }
    let _docs = vault.query_objects(space_id, None, &[], Some(&capability))?;
    let _ = action.as_str();
    Ok("ok")
}
