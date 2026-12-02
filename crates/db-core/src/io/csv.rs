//! CSV import — objects of a chosen type with property columns matched by name.

use crate::io::markdown::{create_note, create_typed_object};
use crate::io::{resolve_conflict_title, ConflictResolution, ImportOpts};
use crate::sprint24::ImportFailure;
use crate::types::{ObjectType, PropertyValue};
use crate::vault::{slug_property_key, VaultError, VaultManager};

/// Import CSV rows. Header columns named `title`/`name` and optional `body`;
/// other columns become properties matched by slug name.
#[allow(clippy::too_many_arguments)]
pub fn import_csv_text(
    vault: &VaultManager,
    space_id: &str,
    filename: &str,
    text: &str,
    opts: &ImportOpts,
    created_ids: &mut Vec<String>,
    skipped: &mut Vec<String>,
    failures: &mut Vec<ImportFailure>,
) -> Result<(), VaultError> {
    let mut lines = text.lines().enumerate();
    let Some((header_index, header_line)) = lines.next() else {
        failures.push(ImportFailure {
            source: filename.to_string(),
            row: None,
            reason: "missing header".to_string(),
        });
        return Ok(());
    };
    let header = match parse_csv_line(header_line) {
        Ok(columns) => columns,
        Err(()) => {
            failures.push(ImportFailure {
                source: filename.to_string(),
                row: Some(header_index as u32 + 1),
                reason: "broken header".to_string(),
            });
            return Ok(());
        }
    };
    let title_at = header.iter().position(|column| {
        let name = column.trim().to_ascii_lowercase();
        name == "title" || name == "name"
    });
    let Some(title_at) = title_at else {
        failures.push(ImportFailure {
            source: filename.to_string(),
            row: Some(1),
            reason: "missing title column".to_string(),
        });
        return Ok(());
    };
    let body_at = header
        .iter()
        .position(|column| column.trim().eq_ignore_ascii_case("body"));
    let object_type = opts.object_type.clone().unwrap_or(ObjectType::Note);

    for (index, line) in lines {
        let row_number = index as u32 + 1;
        if line.trim().is_empty() {
            failures.push(ImportFailure {
                source: filename.to_string(),
                row: Some(row_number),
                reason: "empty row".to_string(),
            });
            continue;
        }
        let columns = match parse_csv_line(line) {
            Ok(columns) => columns,
            Err(()) => {
                failures.push(ImportFailure {
                    source: filename.to_string(),
                    row: Some(row_number),
                    reason: "broken row".to_string(),
                });
                continue;
            }
        };
        if columns.len() != header.len() {
            failures.push(ImportFailure {
                source: filename.to_string(),
                row: Some(row_number),
                reason: "wrong column count".to_string(),
            });
            continue;
        }
        let title = columns[title_at].trim();
        if title.is_empty() {
            failures.push(ImportFailure {
                source: filename.to_string(),
                row: Some(row_number),
                reason: "missing title".to_string(),
            });
            continue;
        }
        let body = body_at
            .and_then(|slot| columns.get(slot))
            .map(|value| value.trim())
            .unwrap_or("");
        let mut extras = Vec::new();
        for (slot, column) in header.iter().enumerate() {
            if slot == title_at || Some(slot) == body_at {
                continue;
            }
            let key = slug_property_key(column);
            if key.is_empty() {
                continue;
            }
            // Prefer matching an existing property object by name/key.
            let key = match_property_key(vault, space_id, column, &key)?;
            extras.push((key, columns[slot].trim().to_string()));
        }
        let source_row = format!("{filename}:{row_number}");
        match resolve_conflict_title(vault, space_id, title, opts, &source_row, skipped)? {
            None => {}
            Some(ConflictResolution::Create(title)) => {
                if object_type == ObjectType::Note {
                    create_note(vault, space_id, &title, body, &extras, created_ids)?;
                } else {
                    create_typed_object(
                        vault,
                        space_id,
                        object_type.clone(),
                        &title,
                        body,
                        &extras,
                        created_ids,
                    )?;
                }
            }
            Some(ConflictResolution::Replace(id)) => {
                vault.set_property_value(
                    &id,
                    "title",
                    PropertyValue::Text(title.to_string()),
                    true,
                )?;
                if !body.is_empty() {
                    vault.set_property_value(
                        &id,
                        "body",
                        PropertyValue::Text(body.to_string()),
                        true,
                    )?;
                }
                for (key, value) in &extras {
                    vault.set_property_value(&id, key, PropertyValue::Text(value.clone()), true)?;
                }
                created_ids.push(id);
            }
        }
    }
    Ok(())
}

fn match_property_key(
    vault: &VaultManager,
    space_id: &str,
    column: &str,
    slug: &str,
) -> Result<String, VaultError> {
    let column_l = column.trim().to_ascii_lowercase();
    if let Ok(props) = vault.list_registered_properties(space_id) {
        if let Some(found) = props.iter().find(|p| {
            p.key.eq_ignore_ascii_case(slug)
                || p.name.trim().eq_ignore_ascii_case(column.trim())
                || p.name.trim().to_ascii_lowercase() == column_l
        }) {
            return Ok(found.key.clone());
        }
    }
    if let Ok(Some(doc)) = vault.property_object_by_key(space_id, slug) {
        if let Some(key) = doc
            .public_properties
            .get("key")
            .and_then(PropertyValue::as_text)
        {
            return Ok(key.to_string());
        }
    }
    Ok(slug.to_string())
}

fn parse_csv_line(line: &str) -> Result<Vec<String>, ()> {
    let mut columns = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars().peekable();
    let mut quoted = false;
    while let Some(ch) = chars.next() {
        if quoted {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    current.push('"');
                } else {
                    quoted = false;
                }
            } else {
                current.push(ch);
            }
        } else if ch == '"' {
            quoted = true;
        } else if ch == ',' {
            columns.push(current.clone());
            current.clear();
        } else {
            current.push(ch);
        }
    }
    if quoted {
        return Err(());
    }
    columns.push(current);
    Ok(columns)
}
