//! FTS5 upsert / delete helpers for the vault search index.

use automerge::transaction::Transactable;
use automerge::{AutoCommit, ObjType, ReadDoc, ScalarValue, Value};
use rusqlite::{params, Connection};

use crate::types::{ObjectDoc, PropertyValue};
use crate::vault::VaultError;

const ROOT_BLOCK_ID: &str = "root";
const BODY_KEY: &str = "body";
const BLOCKS_KEY: &str = "blocks";

/// One plain-text block extracted from an object for indexing / hit resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlainBlock {
    pub block_id: Option<String>,
    pub text: String,
}

/// Title + body plain-text used to upsert one FTS row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexPayload {
    pub object_id: String,
    pub space_id: String,
    pub title: String,
    pub body_text: String,
    pub blocks: Vec<PlainBlock>,
}

impl IndexPayload {
    pub fn from_doc(doc: &ObjectDoc) -> Self {
        let blocks = plain_blocks(doc);
        let body_text = blocks
            .iter()
            .map(|b| b.text.as_str())
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        Self {
            object_id: doc.id.clone(),
            space_id: doc.space_id.clone(),
            title: doc.title().to_string(),
            body_text,
            blocks,
        }
    }
}

/// Upsert one object's FTS row (delete + insert).
pub fn upsert_search_row(conn: &Connection, payload: &IndexPayload) -> Result<(), VaultError> {
    conn.execute(
        "DELETE FROM search_fts WHERE object_id = ?1",
        params![payload.object_id],
    )
    .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    conn.execute(
        "INSERT INTO search_fts(object_id, space_id, title, body_text) VALUES (?1, ?2, ?3, ?4)",
        params![
            payload.object_id,
            payload.space_id,
            payload.title,
            payload.body_text
        ],
    )
    .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    Ok(())
}

pub fn delete_search_row(conn: &Connection, object_id: &str) -> Result<(), VaultError> {
    conn.execute(
        "DELETE FROM search_fts WHERE object_id = ?1",
        params![object_id],
    )
    .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    Ok(())
}

pub fn search_fts_row_count(conn: &Connection) -> Result<usize, VaultError> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM search_fts", [], |row| row.get(0))
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    Ok(count as usize)
}

/// Collect plain blocks from property body, legacy root `blocks` list, and BlockDoc tree.
pub fn plain_blocks(doc: &ObjectDoc) -> Vec<PlainBlock> {
    let mut out = Vec::new();
    if let Some(PropertyValue::Text(text)) = doc.public_properties.get("body") {
        if !text.trim().is_empty() {
            out.push(PlainBlock {
                block_id: None,
                text: text.clone(),
            });
        }
    }
    let Ok(am) = AutoCommit::load(&doc.automerge_bytes) else {
        return out;
    };
    // Legacy flat list under ROOT "blocks".
    if let Ok(Some((Value::Object(ObjType::List), list_id))) = am.get(automerge::ROOT, "blocks") {
        let len = am.length(&list_id);
        for index in 0..len {
            if let Ok(Some((Value::Scalar(scalar), _))) = am.get(&list_id, index) {
                if let ScalarValue::Str(text) = scalar.as_ref() {
                    let text = text.to_string();
                    if !text.trim().is_empty() {
                        out.push(PlainBlock {
                            block_id: Some(format!("legacy-{index}")),
                            text,
                        });
                    }
                }
            }
        }
    }
    // Sprint 40 BlockDoc tree under body.blocks.
    if let Ok(Some((Value::Object(ObjType::Map), body))) = am.get(automerge::ROOT, BODY_KEY) {
        if let Ok(Some((Value::Object(ObjType::Map), blocks))) = am.get(&body, BLOCKS_KEY) {
            walk_tree_blocks(&am, &blocks, ROOT_BLOCK_ID, &mut out);
        }
    } else {
        flat_editor_blocks(&am, &mut out);
    }
    out
}

/// Editor blocks in the flat list, for pages the editor has not saved as a tree yet.
fn flat_editor_blocks(am: &AutoCommit, out: &mut Vec<PlainBlock>) {
    let Ok(Some((Value::Object(ObjType::List), list))) = am.get(automerge::ROOT, "blocks") else {
        return;
    };
    let text_at = |map: &automerge::ObjId, key: &str| match am.get(map, key) {
        Ok(Some((Value::Scalar(scalar), _))) => scalar.to_str().map(str::to_string),
        _ => None,
    };
    for index in 0..am.length(&list) {
        let Ok(Some((Value::Object(ObjType::Map), map))) = am.get(&list, index) else {
            continue;
        };
        let Some(kind) = text_at(&map, "kind_json")
            .and_then(|json| serde_json::from_str::<serde_json::Value>(&json).ok())
        else {
            continue;
        };
        let text = kind["text"].as_str().or_else(|| kind["title"].as_str());
        if let Some(text) = text.filter(|text| !text.trim().is_empty()) {
            out.push(PlainBlock {
                block_id: text_at(&map, "id"),
                text: text.to_string(),
            });
        }
    }
}

fn walk_tree_blocks(
    am: &AutoCommit,
    blocks: &automerge::ObjId,
    block_id: &str,
    out: &mut Vec<PlainBlock>,
) {
    let Ok(Some((Value::Object(ObjType::Map), map))) = am.get(blocks, block_id) else {
        return;
    };
    if block_id != ROOT_BLOCK_ID {
        let text = read_block_text(am, &map).unwrap_or_default();
        if !text.trim().is_empty() {
            out.push(PlainBlock {
                block_id: Some(block_id.to_string()),
                text,
            });
        }
    }
    let Ok(Some((Value::Object(ObjType::List), children))) = am.get(&map, "children") else {
        return;
    };
    let len = am.length(&children);
    for i in 0..len {
        let Ok(Some((Value::Scalar(scalar), _))) = am.get(&children, i) else {
            continue;
        };
        if let ScalarValue::Str(child) = scalar.as_ref() {
            walk_tree_blocks(am, blocks, child.as_str(), out);
        }
    }
}

fn read_block_text(am: &AutoCommit, map: &automerge::ObjId) -> Result<String, VaultError> {
    match am
        .get(map, "text")
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?
    {
        Some((Value::Object(ObjType::Text), text_id)) => am
            .text(&text_id)
            .map_err(|e| VaultError::InvalidInput(e.to_string())),
        Some((Value::Scalar(scalar), _)) => {
            if let ScalarValue::Str(s) = scalar.as_ref() {
                Ok(s.to_string())
            } else {
                Ok(String::new())
            }
        }
        _ => Ok(String::new()),
    }
}

/// First block whose text contains `needle` (case-insensitive), for hit open targets.
pub fn first_matching_block<'a>(blocks: &'a [PlainBlock], needle: &str) -> Option<&'a PlainBlock> {
    let needle = needle.trim().to_lowercase();
    if needle.is_empty() {
        return None;
    }
    blocks
        .iter()
        .find(|b| b.text.to_lowercase().contains(&needle))
}
