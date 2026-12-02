//! Migrate the legacy flat `blocks` list into `body` tree.

use automerge::transaction::Transactable;
use automerge::{AutoCommit, ObjType, ReadDoc, ScalarValue, Value};
use serde_json::json;

use crate::sprint18::LinkCardStyle;
use crate::tree::{BlockDoc, BlockError, BlockId, BlockKindV2, BODY_KEY, ROOT_BLOCK_ID};
use crate::{BlockKind, BlockNode};

/// Read the old `blocks` list of JSON-encoded nodes and write the tree under `body`.
///
/// Runs when a document has `blocks` and no `body`. Leaves `blocks` in place.
pub fn migrate_flat_blocks(doc: &mut AutoCommit) -> Result<bool, BlockError> {
    let has_blocks = matches!(
        doc.get(automerge::ROOT, "blocks")?,
        Some((Value::Object(ObjType::List), _))
    );
    let has_body = matches!(
        doc.get(automerge::ROOT, BODY_KEY)?,
        Some((Value::Object(ObjType::Map), _))
    );
    if !has_blocks || has_body {
        return Ok(false);
    }

    let flat = read_flat_blocks(doc)?;
    {
        let mut body = BlockDoc::new(doc);
        body.ensure_body()?;
        for node in &flat {
            append_legacy_node(&mut body, &BlockId::root(), node)?;
        }
        body.commit();
    }
    Ok(true)
}

fn read_flat_blocks(doc: &AutoCommit) -> Result<Vec<BlockNode>, BlockError> {
    let list = match doc.get(automerge::ROOT, "blocks")? {
        Some((Value::Object(ObjType::List), id)) => id,
        _ => return Ok(Vec::new()),
    };
    let len = doc.length(&list);
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let map_id = match doc.get(&list, i)? {
            Some((Value::Object(ObjType::Map), id)) => id,
            _ => continue,
        };
        let id = match doc.get(&map_id, "id")? {
            Some((Value::Scalar(s), _)) => match s.as_ref() {
                ScalarValue::Str(smol) => smol.to_string(),
                _ => String::new(),
            },
            _ => String::new(),
        };
        let kind_json = match doc.get(&map_id, "kind_json")? {
            Some((Value::Scalar(s), _)) => match s.as_ref() {
                ScalarValue::Str(smol) => smol.to_string(),
                _ => String::new(),
            },
            _ => String::new(),
        };
        let kind: BlockKind = serde_json::from_str(&kind_json).unwrap_or(BlockKind::Paragraph {
            text: String::new(),
        });
        out.push(BlockNode { id, kind });
    }
    Ok(out)
}

fn append_legacy_node(
    body: &mut BlockDoc<'_>,
    parent: &BlockId,
    node: &BlockNode,
) -> Result<BlockId, BlockError> {
    let insert_at = child_count(body, parent)?;

    match &node.kind {
        BlockKind::Heading { level, text } => {
            let kind = match level {
                1 => BlockKindV2::Heading1,
                2 => BlockKindV2::Heading2,
                _ => BlockKindV2::Heading3,
            };
            insert_with_id(body, parent, insert_at, &node.id, kind, text, None)
        }
        BlockKind::Paragraph { text } => insert_with_id(
            body,
            parent,
            insert_at,
            &node.id,
            BlockKindV2::Paragraph,
            text,
            None,
        ),
        BlockKind::Code { language, code } => insert_with_id(
            body,
            parent,
            insert_at,
            &node.id,
            BlockKindV2::Code,
            code,
            Some(("language", json!(language))),
        ),
        BlockKind::TaskItem { text, checked } => insert_with_id(
            body,
            parent,
            insert_at,
            &node.id,
            BlockKindV2::Checkbox,
            text,
            Some(("checked", json!(checked))),
        ),
        BlockKind::BulletedItem { text } => insert_with_id(
            body,
            parent,
            insert_at,
            &node.id,
            BlockKindV2::Bulleted,
            text,
            None,
        ),
        BlockKind::NumberedItem { text } => insert_with_id(
            body,
            parent,
            insert_at,
            &node.id,
            BlockKindV2::Numbered,
            text,
            None,
        ),
        BlockKind::Quote { text } => insert_with_id(
            body,
            parent,
            insert_at,
            &node.id,
            BlockKindV2::Quote,
            text,
            None,
        ),
        BlockKind::Callout { text, tone } => insert_with_id(
            body,
            parent,
            insert_at,
            &node.id,
            BlockKindV2::Callout,
            text,
            Some(("style", json!(tone))),
        ),
        BlockKind::Toggle {
            summary,
            body: toggle_body,
            open,
        } => {
            let id = insert_with_id(
                body,
                parent,
                insert_at,
                &node.id,
                BlockKindV2::Toggle,
                summary,
                Some(("collapsed", json!(!open))),
            )?;
            if !toggle_body.is_empty() {
                let child_id = BlockId::new_id();
                insert_with_id(
                    body,
                    &id,
                    0,
                    child_id.as_str(),
                    BlockKindV2::Paragraph,
                    toggle_body,
                    None,
                )?;
            }
            Ok(id)
        }
        BlockKind::Divider { rule } => insert_with_id(
            body,
            parent,
            insert_at,
            &node.id,
            BlockKindV2::Divider,
            "",
            Some(("style", json!(rule))),
        ),
        BlockKind::Table { headers, rows } => {
            let table_id = insert_with_id(
                body,
                parent,
                insert_at,
                &node.id,
                BlockKindV2::Table,
                "",
                None,
            )?;
            let header_row = BlockId::new_id();
            insert_with_id(
                body,
                &table_id,
                0,
                header_row.as_str(),
                BlockKindV2::TableRow,
                "",
                None,
            )?;
            for (col, header) in headers.iter().enumerate() {
                let cell = BlockId::new_id();
                insert_with_id(
                    body,
                    &header_row,
                    col,
                    cell.as_str(),
                    BlockKindV2::TableCell,
                    header,
                    None,
                )?;
            }
            for (row_idx, row) in rows.iter().enumerate() {
                let row_id = BlockId::new_id();
                insert_with_id(
                    body,
                    &table_id,
                    row_idx + 1,
                    row_id.as_str(),
                    BlockKindV2::TableRow,
                    "",
                    None,
                )?;
                for (col, cell_text) in row.iter().enumerate() {
                    let cell = BlockId::new_id();
                    insert_with_id(
                        body,
                        &row_id,
                        col,
                        cell.as_str(),
                        BlockKindV2::TableCell,
                        cell_text,
                        None,
                    )?;
                }
            }
            Ok(table_id)
        }
        BlockKind::Columns { left, right } => {
            let columns_id = insert_with_id(
                body,
                parent,
                insert_at,
                &node.id,
                BlockKindV2::Columns,
                "",
                None,
            )?;
            let left_col = BlockId::new_id();
            let right_col = BlockId::new_id();
            insert_with_id(
                body,
                &columns_id,
                0,
                left_col.as_str(),
                BlockKindV2::Column,
                "",
                None,
            )?;
            insert_with_id(
                body,
                &columns_id,
                1,
                right_col.as_str(),
                BlockKindV2::Column,
                "",
                None,
            )?;
            let left_p = BlockId::new_id();
            let right_p = BlockId::new_id();
            insert_with_id(
                body,
                &left_col,
                0,
                left_p.as_str(),
                BlockKindV2::Paragraph,
                left,
                None,
            )?;
            insert_with_id(
                body,
                &right_col,
                0,
                right_p.as_str(),
                BlockKindV2::Paragraph,
                right,
                None,
            )?;
            Ok(columns_id)
        }
        BlockKind::LinkCard {
            target_object_id,
            title,
            style,
        } => {
            let style_str = match style {
                LinkCardStyle::Text => "text",
                LinkCardStyle::Card => "card",
                LinkCardStyle::Inline => "inline",
            };
            insert_with_id(
                body,
                parent,
                insert_at,
                &node.id,
                BlockKindV2::Link,
                title,
                Some((
                    "target_id",
                    json!({
                        "id": target_object_id,
                        "style": style_str,
                    }),
                )),
            )
        }
        BlockKind::InlineProperty {
            source_object_id,
            property_key,
            label,
            value,
        } => insert_with_id(
            body,
            parent,
            insert_at,
            &node.id,
            BlockKindV2::Property,
            value,
            Some((
                "property_key",
                json!({
                    "key": property_key,
                    "label": label,
                    "owner_id": source_object_id,
                }),
            )),
        ),
        BlockKind::TableOfContents { depth } => insert_with_id(
            body,
            parent,
            insert_at,
            &node.id,
            BlockKindV2::Toc,
            "",
            Some(("style", json!({ "depth": depth }))),
        ),
        BlockKind::ObjectEmbed {
            target_object_id,
            display_mode,
        } => insert_with_id(
            body,
            parent,
            insert_at,
            &node.id,
            BlockKindV2::Embed,
            "",
            Some((
                "target_id",
                json!({
                    "id": target_object_id,
                    "style": display_mode,
                }),
            )),
        ),
        BlockKind::MediaAttachment {
            blob_cid,
            thumbnail_cid,
            caption,
            mime_type,
        } => insert_with_id(
            body,
            parent,
            insert_at,
            &node.id,
            BlockKindV2::Media,
            caption,
            Some((
                "file_id",
                json!({
                    "blob_cid": blob_cid.to_string(),
                    "thumbnail_cid": thumbnail_cid.as_ref().map(|c| c.to_string()),
                    "mime_type": mime_type,
                }),
            )),
        ),
        BlockKind::MentionText { text, mentions } => insert_with_id(
            body,
            parent,
            insert_at,
            &node.id,
            BlockKindV2::Paragraph,
            text,
            Some(("mentions", json!(mentions))),
        ),
    }
}

fn child_count(body: &BlockDoc<'_>, parent: &BlockId) -> Result<usize, BlockError> {
    let views = body.outline()?;
    if parent.as_str() == ROOT_BLOCK_ID {
        return Ok(views.iter().filter(|v| v.depth == 1).count());
    }
    Ok(views
        .iter()
        .find(|v| v.id == *parent)
        .map(|v| v.children.len())
        .unwrap_or(0))
}

fn insert_with_id(
    body: &mut BlockDoc<'_>,
    parent: &BlockId,
    index: usize,
    id: &str,
    kind: BlockKindV2,
    text: &str,
    prop: Option<(&str, serde_json::Value)>,
) -> Result<BlockId, BlockError> {
    let block_id = BlockId(id.to_string());
    let blocks = match body.doc.get(automerge::ROOT, BODY_KEY)? {
        Some((Value::Object(ObjType::Map), body_id)) => match body.doc.get(&body_id, "blocks")? {
            Some((Value::Object(ObjType::Map), blocks)) => blocks,
            _ => return Err(BlockError::MissingBody),
        },
        _ => return Err(BlockError::MissingBody),
    };

    let map = body
        .doc
        .put_object(&blocks, block_id.as_str(), ObjType::Map)?;
    body.doc.put(&map, "kind", kind.as_str())?;
    let text_obj = body.doc.put_object(&map, "text", ObjType::Text)?;
    if !text.is_empty() {
        body.doc.splice_text(&text_obj, 0, 0, text)?;
    }
    let props = body.doc.put_object(&map, "props", ObjType::Map)?;
    body.doc.put_object(&map, "children", ObjType::List)?;
    if let Some((key, value)) = prop {
        let encoded = serde_json::to_string(&value)?;
        body.doc.put(&props, key, encoded.as_str())?;
    }

    let parent_map = match body.doc.get(&blocks, parent.as_str())? {
        Some((Value::Object(ObjType::Map), m)) => m,
        _ => return Err(BlockError::MissingBlock(parent.0.clone())),
    };
    let children = match body.doc.get(&parent_map, "children")? {
        Some((Value::Object(ObjType::List), list)) => list,
        _ => return Err(BlockError::MissingBlock(format!("{}:children", parent.0))),
    };
    let len = body.doc.length(&children);
    body.doc
        .insert(&children, index.min(len), block_id.as_str())?;
    Ok(block_id)
}
