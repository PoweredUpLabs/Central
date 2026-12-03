//! Derived object links projection (`ENG.VLT.340.102.COR`).

use automerge::ReadDoc;
use rusqlite::{params, Connection};
use serde_json::Value as JsonValue;

use crate::types::{ObjectDoc, PropertyValue};
use crate::vault::VaultError;

pub const OBJECT_LINKS_TABLE: &str = "object_links";

pub const LINK_KIND_BLOCK: &str = "block";
pub const LINK_KIND_PROPERTY: &str = "property";

/// Ensure the projection table exists (also created by migration 3901).
pub fn ensure_object_links_table(conn: &Connection) -> Result<(), VaultError> {
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS object_links (
            source_id TEXT NOT NULL,
            target_id TEXT NOT NULL,
            kind TEXT NOT NULL,
            PRIMARY KEY (source_id, target_id, kind)
        );
        CREATE INDEX IF NOT EXISTS idx_object_links_target
            ON object_links(target_id);
        "#,
    )
    .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    Ok(())
}

/// Replace derived links for one object from its blocks and Objects-format properties.
pub fn refill_links_for_object(conn: &Connection, doc: &ObjectDoc) -> Result<(), VaultError> {
    ensure_object_links_table(conn)?;
    conn.execute(
        "DELETE FROM object_links WHERE source_id = ?1",
        params![doc.id],
    )
    .map_err(|e| VaultError::InvalidInput(e.to_string()))?;

    let mut seen = std::collections::BTreeSet::new();
    for target in extract_block_link_targets(doc) {
        if target == doc.id || !seen.insert((target.clone(), LINK_KIND_BLOCK)) {
            continue;
        }
        insert_link(conn, &doc.id, &target, LINK_KIND_BLOCK)?;
    }
    for target in extract_property_link_targets(doc) {
        if target == doc.id || !seen.insert((target.clone(), LINK_KIND_PROPERTY)) {
            continue;
        }
        insert_link(conn, &doc.id, &target, LINK_KIND_PROPERTY)?;
    }
    Ok(())
}

fn insert_link(
    conn: &Connection,
    source: &str,
    target: &str,
    kind: &str,
) -> Result<(), VaultError> {
    conn.execute(
        "INSERT OR IGNORE INTO object_links (source_id, target_id, kind) VALUES (?1, ?2, ?3)",
        params![source, target, kind],
    )
    .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    Ok(())
}

pub fn links_of(conn: &Connection, object_id: &str) -> Result<Vec<String>, VaultError> {
    ensure_object_links_table(conn)?;
    let mut stmt = conn
        .prepare(
            "SELECT DISTINCT target_id FROM object_links
             WHERE source_id = ?1 ORDER BY target_id ASC",
        )
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let rows = stmt
        .query_map(params![object_id], |row| row.get(0))
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(|e| VaultError::InvalidInput(e.to_string()))?);
    }
    Ok(out)
}

pub fn backlinks_of(conn: &Connection, object_id: &str) -> Result<Vec<String>, VaultError> {
    ensure_object_links_table(conn)?;
    let mut stmt = conn
        .prepare(
            "SELECT DISTINCT source_id FROM object_links
             WHERE target_id = ?1 ORDER BY source_id ASC",
        )
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let rows = stmt
        .query_map(params![object_id], |row| row.get(0))
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(|e| VaultError::InvalidInput(e.to_string()))?);
    }
    Ok(out)
}

fn extract_property_link_targets(doc: &ObjectDoc) -> Vec<String> {
    let mut targets = Vec::new();
    for (key, value) in doc
        .public_properties
        .iter()
        .chain(doc.private_properties.iter())
    {
        let key_l = key.to_lowercase();
        let objects_prop = key_l == "links"
            || key_l == "objects"
            || key_l.ends_with("_objects")
            // Property keys in older or imported vaults may still be named
            // "relation…"; treat them as object properties.
            || key_l.contains("relation");
        match value {
            PropertyValue::Object(id) => {
                if !id.trim().is_empty() {
                    targets.push(id.clone());
                }
            }
            PropertyValue::Objects(ids) | PropertyValue::Files(ids) => {
                for id in ids {
                    if !id.trim().is_empty() {
                        targets.push(id.clone());
                    }
                }
            }
            PropertyValue::MultiSelect(ids) if objects_prop || key_l == "links" => {
                for id in ids {
                    if !id.trim().is_empty() {
                        targets.push(id.clone());
                    }
                }
            }
            PropertyValue::Text(text) if objects_prop && looks_like_object_id(text) => {
                targets.push(text.clone());
            }
            _ => {}
        }
    }
    targets
}

fn extract_block_link_targets(doc: &ObjectDoc) -> Vec<String> {
    let mut targets = Vec::new();
    if doc.automerge_bytes.is_empty() {
        // Fall back to a JSON `blocks` property if present.
        if let Some(PropertyValue::Text(raw)) = doc.public_properties.get("blocks") {
            collect_targets_from_block_json(raw, &mut targets);
        }
        return targets;
    }
    let Ok(am) = automerge::AutoCommit::load(&doc.automerge_bytes) else {
        return targets;
    };
    let Ok(Some((automerge::Value::Object(automerge::ObjType::List), list_id))) =
        am.get(automerge::ROOT, "blocks")
    else {
        return targets;
    };
    let len = am.length(&list_id);
    for i in 0..len {
        let Ok(Some((automerge::Value::Scalar(s), _))) = am.get(&list_id, i) else {
            continue;
        };
        if let automerge::ScalarValue::Str(text) = s.as_ref() {
            collect_targets_from_block_json(text, &mut targets);
        }
    }
    targets
}

fn collect_targets_from_block_json(raw: &str, targets: &mut Vec<String>) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return;
    }
    if let Ok(value) = serde_json::from_str::<JsonValue>(trimmed) {
        collect_from_json(&value, targets);
        return;
    }
    // Plain mention / link card tokens: "mention:<id>", "link:<id>", "embed:<id>", "inline_view:<id>"
    for prefix in ["mention:", "link:", "embed:", "inline_view:", "object:"] {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            let id = rest.split_whitespace().next().unwrap_or("").trim();
            if !id.is_empty() {
                targets.push(id.to_string());
            }
        }
    }
    // central://object/<id>
    if let Some(rest) = trimmed.strip_prefix("central://object/") {
        let id = rest.split(|c: char| c == '/' || c.is_whitespace()).next();
        if let Some(id) = id.filter(|s| !s.is_empty()) {
            targets.push(id.to_string());
        }
    }
}

fn collect_from_json(value: &JsonValue, targets: &mut Vec<String>) {
    match value {
        JsonValue::Object(map) => {
            let kind = map
                .get("kind")
                .or_else(|| map.get("type"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            let is_link_kind = matches!(
                kind.as_str(),
                "link" | "link_card" | "mention" | "embed" | "object_embed" | "inline_view"
            );
            if is_link_kind {
                for key in ["target_id", "object_id", "id", "href", "url", "value"] {
                    if let Some(JsonValue::String(s)) = map.get(key) {
                        push_target_id(s, targets);
                    }
                }
            }
            for (k, v) in map {
                if matches!(
                    k.as_str(),
                    "target_id" | "object_id" | "mention" | "href" | "url"
                ) {
                    if let JsonValue::String(s) = v {
                        push_target_id(s, targets);
                    }
                }
                collect_from_json(v, targets);
            }
        }
        JsonValue::Array(items) => {
            for item in items {
                collect_from_json(item, targets);
            }
        }
        JsonValue::String(s) => {
            collect_targets_from_block_json(s, targets);
        }
        _ => {}
    }
}

fn push_target_id(raw: &str, targets: &mut Vec<String>) {
    let s = raw.trim();
    if let Some(rest) = s.strip_prefix("central://object/") {
        let id = rest
            .split(|c: char| c == '/' || c.is_whitespace())
            .next()
            .unwrap_or("")
            .trim();
        if !id.is_empty() {
            targets.push(id.to_string());
        }
        return;
    }
    if looks_like_object_id(s) {
        targets.push(s.to_string());
    }
}

fn looks_like_object_id(s: &str) -> bool {
    let s = s.trim();
    !s.is_empty()
        && !s.contains(' ')
        && s.len() < 200
        && (s.contains('-') || s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
}
