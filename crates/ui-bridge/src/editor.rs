//! Sprint 45 — editor intents over `BlockDoc` (tree body) with device-local undo.

use std::collections::BTreeMap;

use editor_block::{
    BlockDoc, BlockError, BlockId, BlockKindV2, BlockView, UndoStack, ROOT_BLOCK_ID,
};
use serde::{Deserialize, Serialize};

use crate::UiBlock;

/// Shell → vault editor commands for the block tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "editor_intent", rename_all = "snake_case")]
pub enum EditorIntent {
    Splice {
        block_id: String,
        at: usize,
        delete: usize,
        insert: String,
    },
    Split {
        block_id: String,
        at: usize,
    },
    MergeUp {
        block_id: String,
    },
    InsertAfter {
        block_id: String,
        kind: BlockKindV2,
    },
    TurnInto {
        block_ids: Vec<String>,
        kind: BlockKindV2,
    },
    Indent {
        block_ids: Vec<String>,
    },
    Outdent {
        block_ids: Vec<String>,
    },
    Move {
        block_ids: Vec<String>,
        new_parent: String,
        index: usize,
    },
    Duplicate {
        block_ids: Vec<String>,
    },
    Delete {
        block_ids: Vec<String>,
    },
    Mark {
        block_id: String,
        start: usize,
        end: usize,
        name: String,
        value: Option<String>,
    },
    SetProp {
        block_id: String,
        key: String,
        value: serde_json::Value,
    },
    Undo,
    Redo,
    CopyAsMarkdown {
        block_ids: Vec<String>,
    },
    PasteMarkdown {
        after: String,
        text: String,
    },
    Find {
        text: String,
    },
    Replace {
        text: String,
        with: String,
    },
    /// Enter key: empty list item outdents / turns into paragraph; otherwise splits.
    EnterKey {
        block_id: String,
        at: usize,
    },
    /// Backspace at offset 0: outdent list item or merge with previous.
    BackspaceAtStart {
        block_id: String,
    },
    /// Apply a markdown shortcut when the line starts with a token + space.
    ApplyMarkdownShortcut {
        block_id: String,
    },
    /// Insert the first slash-menu match for `query` after `block_id` (replacing `/query` text).
    SlashInsert {
        block_id: String,
        query: String,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EditorApplyResult {
    pub clipboard_markdown: Option<String>,
    pub find_hits: Vec<(String, usize, usize)>,
    pub replace_count: usize,
}

/// One slash-menu row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlashItem {
    pub kind: BlockKindV2,
    pub label: &'static str,
    pub group: &'static str,
    pub aliases: &'static [&'static str],
}

/// Full slash catalog grouped Text → Lists → Structure → Links → Media → Properties → Types.
pub fn slash_catalog() -> Vec<SlashItem> {
    vec![
        SlashItem {
            kind: BlockKindV2::Paragraph,
            label: "Text",
            group: "Text",
            aliases: &["text", "paragraph", "p"],
        },
        SlashItem {
            kind: BlockKindV2::Heading1,
            label: "Heading 1",
            group: "Text",
            aliases: &["h1", "heading1", "title"],
        },
        SlashItem {
            kind: BlockKindV2::Heading2,
            label: "Heading 2",
            group: "Text",
            aliases: &["h2", "heading2"],
        },
        SlashItem {
            kind: BlockKindV2::Heading3,
            label: "Heading 3",
            group: "Text",
            aliases: &["h3", "heading3"],
        },
        SlashItem {
            kind: BlockKindV2::Quote,
            label: "Quote",
            group: "Text",
            aliases: &["quote", "blockquote"],
        },
        SlashItem {
            kind: BlockKindV2::Callout,
            label: "Callout",
            group: "Text",
            aliases: &["callout"],
        },
        SlashItem {
            kind: BlockKindV2::Code,
            label: "Code",
            group: "Text",
            aliases: &["code", "pre"],
        },
        SlashItem {
            kind: BlockKindV2::Bulleted,
            label: "Bulleted list",
            group: "Lists",
            aliases: &["bullet", "bulleted", "ul", "list"],
        },
        SlashItem {
            kind: BlockKindV2::Numbered,
            label: "Numbered list",
            group: "Lists",
            aliases: &["numbered", "ol", "1."],
        },
        SlashItem {
            kind: BlockKindV2::Checkbox,
            label: "Checkbox",
            group: "Lists",
            aliases: &["todo", "checkbox", "task", "[]"],
        },
        SlashItem {
            kind: BlockKindV2::Toggle,
            label: "Toggle",
            group: "Lists",
            aliases: &["toggle", "disclosure"],
        },
        SlashItem {
            kind: BlockKindV2::Divider,
            label: "Divider",
            group: "Structure",
            aliases: &["divider", "hr", "---"],
        },
        SlashItem {
            kind: BlockKindV2::Toc,
            label: "Table of contents",
            group: "Structure",
            aliases: &["toc", "contents"],
        },
        SlashItem {
            kind: BlockKindV2::Table,
            label: "Table",
            group: "Structure",
            aliases: &["table"],
        },
        SlashItem {
            kind: BlockKindV2::Columns,
            label: "Columns",
            group: "Structure",
            aliases: &["columns", "cols"],
        },
        SlashItem {
            kind: BlockKindV2::Link,
            label: "Link",
            group: "Links",
            aliases: &["link", "url"],
        },
        SlashItem {
            kind: BlockKindV2::Embed,
            label: "Embed",
            group: "Links",
            aliases: &["embed"],
        },
        SlashItem {
            kind: BlockKindV2::Bookmark,
            label: "Bookmark",
            group: "Links",
            aliases: &["bookmark"],
        },
        SlashItem {
            kind: BlockKindV2::Media,
            label: "Media",
            group: "Media",
            aliases: &["media", "image", "file", "audio", "video"],
        },
        SlashItem {
            kind: BlockKindV2::Property,
            label: "Property",
            group: "Properties",
            aliases: &["property", "prop"],
        },
        SlashItem {
            kind: BlockKindV2::InlineView,
            label: "Inline view",
            group: "Types",
            aliases: &["view", "inline", "collection", "query"],
        },
    ]
}

/// Filter slash items by typed query (label or alias substring).
pub fn filter_slash(query: &str) -> Vec<SlashItem> {
    let q = query.trim().trim_start_matches('/').to_ascii_lowercase();
    if q.is_empty() {
        return slash_catalog();
    }
    slash_catalog()
        .into_iter()
        .filter(|item| {
            item.label.to_ascii_lowercase().contains(&q)
                || item.aliases.iter().any(|a| a.contains(q.as_str()))
                || item.kind.as_str().contains(q.as_str())
        })
        .collect()
}

/// Markdown shortcut token (without trailing space) → block kind.
pub fn markdown_shortcut_kind(token: &str) -> Option<BlockKindV2> {
    match token {
        "#" => Some(BlockKindV2::Heading1),
        "##" => Some(BlockKindV2::Heading2),
        "###" => Some(BlockKindV2::Heading3),
        ">" => Some(BlockKindV2::Toggle),
        "*" | "-" => Some(BlockKindV2::Bulleted),
        "1." => Some(BlockKindV2::Numbered),
        "[]" => Some(BlockKindV2::Checkbox),
        "```" => Some(BlockKindV2::Code),
        "---" => Some(BlockKindV2::Divider),
        "#>" => Some(BlockKindV2::Heading1),
        "##>" => Some(BlockKindV2::Heading2),
        "###>" => Some(BlockKindV2::Heading3),
        _ => None,
    }
}

/// Detect a leading markdown shortcut in block text (`token` + space).
pub fn detect_markdown_shortcut(text: &str) -> Option<(BlockKindV2, usize)> {
    let (token, _rest) = text.split_once(' ')?;
    let kind = markdown_shortcut_kind(token)?;
    let delete_len = token.len() + 1; // token + space
    Some((kind, delete_len))
}

fn record(undo: &mut UndoStack, inverse: Vec<editor_block::BlockOp>) {
    undo.record(inverse);
}

fn bid(s: &str) -> BlockId {
    BlockId(s.to_string())
}

/// Apply one editor intent; records undo when the op mutates the doc.
pub fn apply_editor_intent(
    doc: &mut BlockDoc<'_>,
    undo: &mut UndoStack,
    intent: &EditorIntent,
) -> Result<EditorApplyResult, BlockError> {
    let mut result = EditorApplyResult::default();
    match intent {
        EditorIntent::Splice {
            block_id,
            at,
            delete,
            insert,
        } => {
            let inverse = doc.splice_text(&bid(block_id), *at, *delete, insert)?;
            record(undo, inverse);
        }
        EditorIntent::Split { block_id, at } => {
            let (_id, inverse) = doc.split(&bid(block_id), *at)?;
            record(undo, inverse);
        }
        EditorIntent::MergeUp { block_id } => {
            let (_prev, inverse) = doc.merge_with_previous(&bid(block_id))?;
            record(undo, inverse);
        }
        EditorIntent::InsertAfter { block_id, kind } => {
            let (_id, inverse) = doc.insert_after(&bid(block_id), *kind)?;
            record(undo, inverse);
        }
        EditorIntent::TurnInto { block_ids, kind } => {
            let mut inverse = Vec::new();
            for id in block_ids {
                inverse.extend(doc.turn_into(&bid(id), *kind)?);
            }
            record(undo, inverse);
        }
        EditorIntent::Indent { block_ids } => {
            let mut inverse = Vec::new();
            for id in block_ids {
                if let Ok(inv) = doc.indent(&bid(id)) {
                    inverse.extend(inv);
                }
            }
            record(undo, inverse);
        }
        EditorIntent::Outdent { block_ids } => {
            let mut inverse = Vec::new();
            for id in block_ids {
                if let Ok(inv) = doc.outdent(&bid(id)) {
                    inverse.extend(inv);
                }
            }
            record(undo, inverse);
        }
        EditorIntent::Move {
            block_ids,
            new_parent,
            index,
        } => {
            let mut inverse = Vec::new();
            for (at, id) in (*index..).zip(block_ids.iter()) {
                inverse.extend(doc.move_block(&bid(id), &bid(new_parent), at)?);
            }
            record(undo, inverse);
        }
        EditorIntent::Duplicate { block_ids } => {
            let mut inverse = Vec::new();
            for id in block_ids {
                let (_new_id, inv) = doc.duplicate(&bid(id))?;
                inverse.extend(inv);
            }
            record(undo, inverse);
        }
        EditorIntent::Delete { block_ids } => {
            let mut inverse = Vec::new();
            for id in block_ids {
                inverse.extend(doc.delete(&bid(id))?);
            }
            record(undo, inverse);
        }
        EditorIntent::Mark {
            block_id,
            start,
            end,
            name,
            value,
        } => {
            let inverse = doc.set_mark(&bid(block_id), *start..*end, name, value.as_deref())?;
            record(undo, inverse);
        }
        EditorIntent::SetProp {
            block_id,
            key,
            value,
        } => {
            let inverse = doc.set_prop(&bid(block_id), key, value.clone())?;
            record(undo, inverse);
        }
        EditorIntent::Undo => {
            let _ = undo.undo(doc);
        }
        EditorIntent::Redo => {
            let _ = undo.redo(doc);
        }
        EditorIntent::CopyAsMarkdown { block_ids } => {
            let ids: Vec<BlockId> = block_ids.iter().map(|s| bid(s)).collect();
            result.clipboard_markdown = Some(doc.to_markdown(&ids)?);
        }
        EditorIntent::PasteMarkdown { after, text } => {
            let (_created, inverse) = doc.insert_markdown(&bid(after), text)?;
            record(undo, inverse);
        }
        EditorIntent::Find { text } => {
            result.find_hits = doc
                .find(text)?
                .into_iter()
                .map(|(id, range)| (id.0, range.start, range.end))
                .collect();
        }
        EditorIntent::Replace { text, with } => {
            let hits = doc.find(text)?;
            let mut inverse = Vec::new();
            // Replace from the end so earlier offsets stay valid.
            let mut ordered = hits;
            ordered.sort_by(|a, b| {
                b.1.start
                    .cmp(&a.1.start)
                    .then_with(|| b.0.as_str().cmp(a.0.as_str()))
            });
            for (id, range) in ordered {
                let delete = range.end.saturating_sub(range.start);
                inverse.extend(doc.splice_text(&id, range.start, delete, with)?);
                result.replace_count += 1;
            }
            record(undo, inverse);
        }
        EditorIntent::EnterKey { block_id, at } => {
            apply_enter(doc, undo, block_id, *at)?;
        }
        EditorIntent::BackspaceAtStart { block_id } => {
            apply_backspace_at_start(doc, undo, block_id)?;
        }
        EditorIntent::ApplyMarkdownShortcut { block_id } => {
            apply_markdown_shortcut(doc, undo, block_id)?;
        }
        EditorIntent::SlashInsert { block_id, query } => {
            apply_slash_insert(doc, undo, block_id, query)?;
        }
    }
    Ok(result)
}

fn apply_enter(
    doc: &mut BlockDoc<'_>,
    undo: &mut UndoStack,
    block_id: &str,
    at: usize,
) -> Result<(), BlockError> {
    let id = bid(block_id);
    let view = view_of(doc, &id)?;
    let empty = view.text.is_empty() || (at == 0 && view.text.is_empty());
    let is_list = matches!(
        view.kind,
        BlockKindV2::Bulleted | BlockKindV2::Numbered | BlockKindV2::Checkbox | BlockKindV2::Toggle
    );
    if empty && is_list {
        // Outdent; if already at root depth, turn into paragraph.
        if doc.outdent(&id).is_ok() {
            // outdent already committed; re-record via a follow-up turn_into if needed
            let again = view_of(doc, &id)?;
            if again.depth <= 1 {
                let inverse = doc.turn_into(&id, BlockKindV2::Paragraph)?;
                record(undo, inverse);
            }
            return Ok(());
        }
        let inverse = doc.turn_into(&id, BlockKindV2::Paragraph)?;
        record(undo, inverse);
        return Ok(());
    }
    let (_new_id, inverse) = doc.split(&id, at)?;
    record(undo, inverse);
    Ok(())
}

fn apply_backspace_at_start(
    doc: &mut BlockDoc<'_>,
    undo: &mut UndoStack,
    block_id: &str,
) -> Result<(), BlockError> {
    let id = bid(block_id);
    let view = view_of(doc, &id)?;
    let is_list = matches!(
        view.kind,
        BlockKindV2::Bulleted | BlockKindV2::Numbered | BlockKindV2::Checkbox | BlockKindV2::Toggle
    );
    if is_list && view.depth > 1 {
        if let Ok(inverse) = doc.outdent(&id) {
            record(undo, inverse);
            return Ok(());
        }
    }
    match doc.merge_with_previous(&id) {
        Ok((_prev, inverse)) => {
            record(undo, inverse);
            Ok(())
        }
        Err(BlockError::NoPreviousSibling) if is_list => {
            let inverse = doc.turn_into(&id, BlockKindV2::Paragraph)?;
            record(undo, inverse);
            Ok(())
        }
        Err(err) => Err(err),
    }
}

fn apply_markdown_shortcut(
    doc: &mut BlockDoc<'_>,
    undo: &mut UndoStack,
    block_id: &str,
) -> Result<(), BlockError> {
    let id = bid(block_id);
    let view = view_of(doc, &id)?;
    let Some((kind, delete_len)) = detect_markdown_shortcut(&view.text) else {
        return Ok(());
    };
    // Toggle headings: `#>` family turns into/out of heading when already that kind.
    let target = if matches!(
        view.text.split_once(' ').map(|(t, _)| t),
        Some("#>" | "##>" | "###>")
    ) && view.kind == kind
    {
        BlockKindV2::Paragraph
    } else if kind == BlockKindV2::Toggle && view.kind == BlockKindV2::Toggle {
        BlockKindV2::Paragraph
    } else {
        kind
    };
    let mut inverse = doc.splice_text(&id, 0, delete_len, "")?;
    inverse.extend(doc.turn_into(&id, target)?);
    record(undo, inverse);
    Ok(())
}

fn apply_slash_insert(
    doc: &mut BlockDoc<'_>,
    undo: &mut UndoStack,
    block_id: &str,
    query: &str,
) -> Result<(), BlockError> {
    let matches = filter_slash(query);
    let Some(item) = matches.first() else {
        return Ok(());
    };
    let id = bid(block_id);
    let view = view_of(doc, &id)?;
    // Clear `/query` text then turn into or insert after.
    let mut inverse = Vec::new();
    if view.text.starts_with('/') {
        inverse.extend(doc.splice_text(&id, 0, view.text.len(), "")?);
        inverse.extend(doc.turn_into(&id, item.kind)?);
    } else {
        let (_new_id, inv) = doc.insert_after(&id, item.kind)?;
        inverse.extend(inv);
    }
    record(undo, inverse);
    Ok(())
}

fn view_of(doc: &BlockDoc<'_>, id: &BlockId) -> Result<BlockView, BlockError> {
    doc.outline()?
        .into_iter()
        .find(|v| &v.id == id)
        .ok_or_else(|| BlockError::MissingBlock(id.0.clone()))
}

/// Publish outline rows as flat `UiBlock`s with depth and list numbering in `meta`.
pub fn outline_to_ui_blocks(outline: &[BlockView]) -> Vec<UiBlock> {
    let mut numbered: BTreeMap<(usize, String), u32> = BTreeMap::new();
    // Stack of block ids by depth (index 0 unused; depth 1's parent is root).
    let mut id_at_depth: Vec<String> = vec![ROOT_BLOCK_ID.to_string()];
    let mut out = Vec::with_capacity(outline.len());
    for (index, view) in outline.iter().enumerate() {
        let depth = view.depth.max(1);
        id_at_depth.truncate(depth);
        let parent = id_at_depth
            .last()
            .cloned()
            .unwrap_or_else(|| ROOT_BLOCK_ID.to_string());
        let number = if view.kind == BlockKindV2::Numbered {
            let key = (depth, parent);
            let n = numbered.entry(key).or_insert(0);
            *n += 1;
            *n
        } else {
            0
        };
        let checked = view
            .props
            .get("checked")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let collapsed = view
            .props
            .get("collapsed")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let language = view
            .props
            .get("language")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let marks = view
            .marks
            .iter()
            .map(|m| {
                format!(
                    "{}:{}-{}{}",
                    m.name,
                    m.start,
                    m.end,
                    m.value
                        .as_ref()
                        .map(|v| format!("={v}"))
                        .unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let meta = format!(
            "depth:{}|num:{}|lang:{}|collapsed:{}|marks:{}|kind:{}",
            view.depth,
            number,
            language,
            collapsed,
            marks,
            view.kind.as_str()
        );
        out.push(UiBlock {
            id: view.id.0.clone(),
            index: i32::try_from(index).unwrap_or(i32::MAX),
            block_type: kind_to_ui_type(view.kind),
            text: view.text.clone(),
            checked,
            meta,
            depth: i32::try_from(view.depth).unwrap_or(0),
        });
        if id_at_depth.len() == depth {
            id_at_depth.push(view.id.0.clone());
        } else {
            id_at_depth.resize(depth, ROOT_BLOCK_ID.to_string());
            id_at_depth.push(view.id.0.clone());
        }
    }
    out
}

fn kind_to_ui_type(kind: BlockKindV2) -> String {
    match kind {
        BlockKindV2::Heading1 => "h1".into(),
        BlockKindV2::Heading2 => "h2".into(),
        BlockKindV2::Heading3 => "h3".into(),
        BlockKindV2::Checkbox => "todo".into(),
        BlockKindV2::Code => "code".into(),
        BlockKindV2::Embed | BlockKindV2::InlineView => "embed".into(),
        other => other.as_str().to_string(),
    }
}

/// Ensure the document has a body tree with at least one paragraph under root.
pub fn ensure_editable_body(doc: &mut BlockDoc<'_>) -> Result<BlockId, BlockError> {
    doc.ensure_body()?;
    let outline = doc.outline()?;
    if let Some(first) = outline.first() {
        return Ok(first.id.clone());
    }
    let (id, _) = doc.insert_child(&BlockId::root(), 0, BlockKindV2::Paragraph)?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use editor_block::{BlockId, BlockKindV2, BlockTreeStateMachine, UndoStack};

    use super::*;

    #[test]
    fn slash_h2_filters_and_inserts() {
        let mut sm = BlockTreeStateMachine::new();
        let mut undo = UndoStack::new();
        let block_id = {
            let mut body = sm.block_doc();
            let (id, _) = body
                .insert_child(&BlockId::root(), 0, BlockKindV2::Paragraph)
                .unwrap();
            body.splice_text(&id, 0, 0, "/h2").unwrap();
            id.0
        };
        {
            let mut body = sm.block_doc();
            apply_editor_intent(
                &mut body,
                &mut undo,
                &EditorIntent::SlashInsert {
                    block_id,
                    query: "h2".into(),
                },
            )
            .unwrap();
            let outline = body.outline().unwrap();
            assert!(outline.iter().any(|v| v.kind == BlockKindV2::Heading2));
        }
    }

    #[test]
    fn markdown_heading_shortcut() {
        let mut sm = BlockTreeStateMachine::new();
        let mut undo = UndoStack::new();
        let block_id = {
            let mut body = sm.block_doc();
            let (id, _) = body
                .insert_child(&BlockId::root(), 0, BlockKindV2::Paragraph)
                .unwrap();
            body.splice_text(&id, 0, 0, "## ").unwrap();
            id.0
        };
        {
            let mut body = sm.block_doc();
            apply_editor_intent(
                &mut body,
                &mut undo,
                &EditorIntent::ApplyMarkdownShortcut {
                    block_id: block_id.clone(),
                },
            )
            .unwrap();
            let view = body
                .outline()
                .unwrap()
                .into_iter()
                .find(|v| v.id.0 == block_id)
                .unwrap();
            assert_eq!(view.kind, BlockKindV2::Heading2);
            assert!(view.text.is_empty());
        }
    }
}
