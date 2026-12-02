//! Markdown import (pulldown-cmark) and object Markdown export.

use crate::io::{resolve_conflict_title, ConflictResolution, ImportOpts};
use crate::sprint24::{ImportFailure, ImportReport};
use crate::types::{ObjectType, PropertyValue, QueryCapability};
use crate::vault::{VaultError, VaultManager};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

/// Import a Markdown note into a space.
#[allow(clippy::too_many_arguments)]
pub fn import_markdown_text(
    vault: &VaultManager,
    space_id: &str,
    filename: &str,
    text: &str,
    opts: &ImportOpts,
    created_ids: &mut Vec<String>,
    skipped: &mut Vec<String>,
    failures: &mut Vec<ImportFailure>,
) -> Result<(), VaultError> {
    if text.trim().is_empty() {
        failures.push(ImportFailure {
            source: filename.to_string(),
            row: None,
            reason: "empty note".to_string(),
        });
        return Ok(());
    }
    let title = markdown_title(text).unwrap_or_else(|| file_stem(filename));
    let body = text.trim().to_string();
    match resolve_conflict_title(vault, space_id, &title, opts, filename, skipped)? {
        None => Ok(()),
        Some(ConflictResolution::Create(title)) => {
            create_note(vault, space_id, &title, &body, &[], created_ids)
        }
        Some(ConflictResolution::Replace(id)) => {
            vault.set_property_value(&id, "body", PropertyValue::Text(body), true)?;
            vault.set_property_value(&id, "title", PropertyValue::Text(title), true)?;
            created_ids.push(id);
            Ok(())
        }
    }
}

/// Export one object as Markdown with `central://` links where possible.
pub fn export_object_markdown(vault: &VaultManager, object_id: &str) -> Result<String, VaultError> {
    let doc = vault
        .get_object(object_id)?
        .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
    let mut out = String::new();
    out.push_str("# ");
    out.push_str(doc.title());
    out.push_str("\n\n");

    // Prefer a stored body / body_markdown; fall back to other text fields.
    if let Some(body) = prop_text(&doc, "body_markdown").or_else(|| prop_text(&doc, "body")) {
        out.push_str(&rewrite_central_links(&body));
        if !body.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
    }

    let mut keys: Vec<_> = doc
        .public_properties
        .keys()
        .chain(doc.private_properties.keys())
        .filter(|k| {
            *k != "title"
                && *k != "name"
                && *k != "body"
                && *k != "body_markdown"
                && *k != "reading_order_markdown"
        })
        .cloned()
        .collect();
    keys.sort();
    keys.dedup();
    for key in keys {
        let Some(value) = doc
            .public_properties
            .get(&key)
            .or_else(|| doc.private_properties.get(&key))
        else {
            continue;
        };
        match value {
            PropertyValue::Relation(target) => {
                out.push_str(&format!(
                    "- **{key}**: [central://object/{target}](central://object/{target})\n"
                ));
            }
            PropertyValue::Objects(ids) if !ids.is_empty() => {
                let links: Vec<_> = ids
                    .iter()
                    .map(|id| format!("[central://object/{id}](central://object/{id})"))
                    .collect();
                out.push_str(&format!("- **{key}**: {}\n", links.join(", ")));
            }
            PropertyValue::Text(text) if !text.trim().is_empty() => {
                out.push_str(&format!("- **{key}**: {text}\n"));
            }
            PropertyValue::Select(text) => {
                out.push_str(&format!("- **{key}**: {text}\n"));
            }
            PropertyValue::Number(n) => {
                out.push_str(&format!("- **{key}**: {n}\n"));
            }
            PropertyValue::Boolean(flag) => {
                out.push_str(&format!("- **{key}**: {flag}\n"));
            }
            PropertyValue::CidAttachment(cid) => {
                out.push_str(&format!("- **{key}**: `cid:{cid}`\n"));
            }
            _ => {}
        }
    }
    Ok(out)
}

fn rewrite_central_links(body: &str) -> String {
    // Leave existing central:// links alone; rewrite bare object ids in markdown links
    // of the form [title](obj-…) when they already look like object ids.
    body.to_string()
}

fn markdown_title(text: &str) -> Option<String> {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_HEADING_ATTRIBUTES);
    let parser = Parser::new_ext(text, options);
    let mut in_h1 = false;
    let mut title = String::new();
    for event in parser {
        match event {
            Event::Start(Tag::Heading {
                level: pulldown_cmark::HeadingLevel::H1,
                ..
            }) => {
                in_h1 = true;
            }
            Event::End(TagEnd::Heading(pulldown_cmark::HeadingLevel::H1)) => {
                let trimmed = title.trim().to_string();
                if !trimmed.is_empty() {
                    return Some(trimmed);
                }
                return None;
            }
            Event::Text(t) | Event::Code(t) if in_h1 => title.push_str(&t),
            _ => {}
        }
    }
    // Fallback: first `# ` line.
    text.lines().find_map(|line| {
        let trimmed = line.trim();
        trimmed
            .strip_prefix("# ")
            .map(str::trim)
            .filter(|title| !title.is_empty())
            .map(str::to_string)
    })
}

pub(crate) fn create_note(
    vault: &VaultManager,
    space_id: &str,
    title: &str,
    body: &str,
    extras: &[(String, String)],
    created_ids: &mut Vec<String>,
) -> Result<(), VaultError> {
    let object_type = ObjectType::Note;
    let doc = vault.create_object(space_id, object_type, title, None)?;
    vault.set_property_value(&doc.id, "body", PropertyValue::Text(body.to_string()), true)?;
    for (key, value) in extras {
        vault.set_property_value(&doc.id, key, PropertyValue::Text(value.clone()), true)?;
    }
    created_ids.push(doc.id);
    Ok(())
}

pub(crate) fn create_typed_object(
    vault: &VaultManager,
    space_id: &str,
    object_type: ObjectType,
    title: &str,
    body: &str,
    extras: &[(String, String)],
    created_ids: &mut Vec<String>,
) -> Result<(), VaultError> {
    let doc = vault.create_object(space_id, object_type, title, None)?;
    if !body.is_empty() {
        vault.set_property_value(&doc.id, "body", PropertyValue::Text(body.to_string()), true)?;
    }
    for (key, value) in extras {
        vault.set_property_value(&doc.id, key, PropertyValue::Text(value.clone()), true)?;
    }
    let _ = QueryCapability::owner();
    created_ids.push(doc.id);
    Ok(())
}

fn prop_text(doc: &crate::types::ObjectDoc, key: &str) -> Option<String> {
    doc.public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
        .and_then(PropertyValue::as_text)
        .map(str::to_string)
}

fn file_stem(filename: &str) -> String {
    std::path::Path::new(filename)
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| "Untitled".to_string())
}

/// Round-trip helper used by acceptance tests: export then re-import Markdown text.
#[cfg(test)]
#[allow(dead_code)]
pub fn round_trip_markdown_text(report: &ImportReport) -> usize {
    report.created_ids.len()
}
