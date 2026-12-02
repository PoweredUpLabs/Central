//! Sprint 18 editor blocks.
//!
//! `CVS.BLK.210.306` lists, quote, toggle, callout, divider.
//! `CVS.BLK.230.201` table with a header row and cells.
//! `CVS.BLK.230.202` link card (text, card, inline) and an inline property.
//! `CVS.BLK.230.203` table of contents and side-by-side columns.
//! `CVS.BLK.210.310` object and member mentions inside text.
//!
//! Nested callouts, synced blocks, inline marks, indent, drag, and spellcheck
//! belong to later sprints and are not represented here.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{BlockEditorError, BlockKind, BlockNode, BlockTreeStateMachine};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkCardStyle {
    Text,
    Card,
    Inline,
}

impl LinkCardStyle {
    pub fn parse(token: &str) -> Option<Self> {
        match token {
            "text" | "link_text" => Some(Self::Text),
            "card" | "link_card" | "link" => Some(Self::Card),
            "inline" | "link_inline" => Some(Self::Inline),
            _ => None,
        }
    }

    pub fn as_block_type(self) -> &'static str {
        match self {
            Self::Text => "link_text",
            Self::Card => "link_card",
            Self::Inline => "link_inline",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MentionKind {
    Object,
    Member,
}

impl MentionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Object => "object",
            Self::Member => "member",
        }
    }
}

/// A resolved object or member mention inside a text block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextMention {
    pub target_id: String,
    pub kind: MentionKind,
    pub label: String,
    pub start: usize,
    pub end: usize,
}

/// One object returned by the vault query API. Editor code does not open storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedObject {
    pub id: String,
    pub title: String,
    pub type_name: String,
    pub member: bool,
    pub properties: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ObjectDirectory {
    pub entries: Vec<ResolvedObject>,
}

impl ObjectDirectory {
    pub fn get(&self, id: &str) -> Option<&ResolvedObject> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// One piece of a mention sentence. `target` inserts `@title`; otherwise `text` is copied.
pub struct MentionPiece<'a> {
    pub text: &'a str,
    pub target: Option<&'a ResolvedObject>,
}

pub fn compose_mention_text(pieces: &[MentionPiece<'_>]) -> BlockKind {
    let mut text = String::new();
    let mut mentions = Vec::new();
    for piece in pieces {
        if let Some(target) = piece.target {
            let start = text.len();
            let token = format!("@{}", target.title);
            text.push_str(&token);
            mentions.push(TextMention {
                target_id: target.id.clone(),
                kind: if target.member {
                    MentionKind::Member
                } else {
                    MentionKind::Object
                },
                label: target.title.clone(),
                start,
                end: text.len(),
            });
        } else {
            text.push_str(piece.text);
        }
    }
    BlockKind::MentionText { text, mentions }
}

pub fn link_card_kind(entry: &ResolvedObject, style: LinkCardStyle) -> BlockKind {
    BlockKind::LinkCard {
        target_object_id: entry.id.clone(),
        title: entry.title.clone(),
        style,
    }
}

pub fn inline_property_kind(entry: &ResolvedObject, key: &str) -> BlockKind {
    let value = entry.properties.get(key).cloned().unwrap_or_default();
    BlockKind::InlineProperty {
        source_object_id: entry.id.clone(),
        property_key: key.to_string(),
        label: key.to_string(),
        value,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectedBlock {
    pub id: String,
    pub index: i32,
    pub block_type: String,
    pub text: String,
    pub checked: bool,
    pub meta: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sprint18Surface {
    pub blocks: Vec<ProjectedBlock>,
    pub prose: String,
    pub table: String,
    pub links: String,
    pub structure: String,
    pub mentions: String,
}

impl Sprint18Surface {
    pub fn from_nodes(nodes: &[BlockNode]) -> Self {
        let blocks = project_blocks(nodes);
        let prose = join_section(&blocks, |block| is_prose(&block.block_type));
        let table = join_section(&blocks, |block| block.block_type == "table");
        let links = join_section(&blocks, |block| is_link(&block.block_type));
        let has_structure = blocks
            .iter()
            .any(|block| block.block_type == "toc" || block.block_type == "columns");
        let structure = if has_structure {
            join_section(&blocks, |block| is_structure(&block.block_type))
        } else {
            String::new()
        };
        let mentions = join_section(&blocks, |block| block.block_type == "mention_text");
        Self {
            blocks,
            prose,
            table,
            links,
            structure,
            mentions,
        }
    }
}

fn join_section(blocks: &[ProjectedBlock], include: impl Fn(&ProjectedBlock) -> bool) -> String {
    blocks
        .iter()
        .filter(|block| include(block))
        .map(section_line)
        .collect::<Vec<_>>()
        .join("\n")
}

fn section_line(block: &ProjectedBlock) -> String {
    let state = if block.checked { "open" } else { "closed" };
    format!("{}|{state}|{}|{}", block.block_type, block.text, block.meta)
}

fn is_prose(block_type: &str) -> bool {
    matches!(
        block_type,
        "bullet" | "numbered" | "quote" | "toggle" | "callout" | "divider"
    )
}

fn is_link(block_type: &str) -> bool {
    matches!(
        block_type,
        "link_text" | "link_card" | "link_inline" | "inline_property"
    )
}

fn is_structure(block_type: &str) -> bool {
    matches!(block_type, "toc" | "columns" | "h1" | "h2")
}

pub fn project_blocks(nodes: &[BlockNode]) -> Vec<ProjectedBlock> {
    let toc_by_depth = toc_listings(nodes);
    let mut number = 0u32;
    nodes
        .iter()
        .enumerate()
        .map(|(index, node)| {
            let numbered = matches!(node.kind, BlockKind::NumberedItem { .. });
            let ordinal = if numbered {
                number += 1;
                Some(number)
            } else {
                number = 0;
                None
            };
            project_one(node, index, ordinal, &toc_by_depth)
        })
        .collect()
}

fn toc_listings(nodes: &[BlockNode]) -> Vec<(u8, String)> {
    let mut listings = Vec::new();
    for node in nodes {
        if let BlockKind::TableOfContents { depth } = node.kind {
            listings.push((depth, toc_text(nodes, depth)));
        }
    }
    listings
}

fn toc_text(nodes: &[BlockNode], depth: u8) -> String {
    let depth = if depth == 0 { 2 } else { depth };
    nodes
        .iter()
        .filter_map(|node| match &node.kind {
            BlockKind::Heading { level, text } if *level >= 1 && *level <= depth => {
                Some(format!("{level}:{}:{text}", node.id))
            }
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn project_one(
    node: &BlockNode,
    index: usize,
    ordinal: Option<u32>,
    toc_by_depth: &[(u8, String)],
) -> ProjectedBlock {
    let (block_type, text, checked, meta) = match &node.kind {
        BlockKind::Heading { level: 1, text } => ("h1", text.clone(), false, "H1".to_string()),
        BlockKind::Heading { text, .. } => ("h2", text.clone(), false, "H2".to_string()),
        BlockKind::Paragraph { text } => ("paragraph", text.clone(), false, "Text".to_string()),
        BlockKind::TaskItem { text, checked } => {
            ("todo", text.clone(), *checked, "[] Todo".to_string())
        }
        BlockKind::Code { language, code } => ("code", code.clone(), false, language.clone()),
        BlockKind::ObjectEmbed {
            target_object_id,
            display_mode,
        } => (
            "embed",
            target_object_id.clone(),
            false,
            display_mode.clone(),
        ),
        BlockKind::MediaAttachment {
            caption, mime_type, ..
        } => ("paragraph", caption.clone(), false, mime_type.clone()),
        BlockKind::BulletedItem { text } => ("bullet", text.clone(), false, String::new()),
        BlockKind::NumberedItem { text } => (
            "numbered",
            text.clone(),
            false,
            ordinal.unwrap_or(1).to_string(),
        ),
        BlockKind::Quote { text } => ("quote", text.clone(), false, String::new()),
        BlockKind::Toggle {
            summary,
            body,
            open,
        } => ("toggle", summary.clone(), *open, body.clone()),
        BlockKind::Callout { text, tone } => ("callout", text.clone(), false, tone.clone()),
        BlockKind::Divider { rule } => ("divider", String::new(), false, rule.clone()),
        BlockKind::Table { headers, rows } => {
            let body = rows
                .iter()
                .map(|row| row.join("\t"))
                .collect::<Vec<_>>()
                .join("\n");
            ("table", body, false, headers.join("\t"))
        }
        BlockKind::LinkCard {
            target_object_id,
            title,
            style,
        } => (
            style.as_block_type(),
            title.clone(),
            false,
            target_object_id.clone(),
        ),
        BlockKind::InlineProperty {
            property_key,
            label,
            value,
            ..
        } => (
            "inline_property",
            value.clone(),
            false,
            format!("{property_key}\t{label}"),
        ),
        BlockKind::TableOfContents { depth } => {
            let listing = toc_by_depth
                .iter()
                .find(|(stored, _)| stored == depth)
                .map(|(_, text)| text.clone())
                .unwrap_or_default();
            ("toc", listing, false, "toc".to_string())
        }
        BlockKind::Columns { left, right } => ("columns", left.clone(), false, right.clone()),
        BlockKind::MentionText { text, mentions } => {
            let meta = mentions
                .iter()
                .map(|mention| {
                    format!(
                        "{}:{}:{}",
                        mention.kind.as_str(),
                        mention.target_id,
                        mention.label
                    )
                })
                .collect::<Vec<_>>()
                .join(";");
            ("mention_text", text.clone(), false, meta)
        }
    };
    ProjectedBlock {
        id: node.id.clone(),
        index: index as i32,
        block_type: block_type.to_string(),
        text,
        checked,
        meta,
    }
}

/// Slash conversion for the sprint 18 kinds. Existing `/h1` `/todo` `/code`
/// commands stay in [`apply_editor_text`] and win when they match first.
pub fn kind_from_slash(trimmed: &str) -> Option<BlockKind> {
    const COMMANDS: &[&str] = &[
        "/link_text",
        "/link_inline",
        "/link",
        "/bullet",
        "/numbered",
        "/quote",
        "/toggle",
        "/callout",
        "/divider",
        "/table",
        "/prop",
        "/toc",
        "/columns",
        "/mention",
    ];
    for command in COMMANDS {
        if let Some(rest) = trimmed.strip_prefix(command) {
            let token = command.trim_start_matches('/');
            return kind_for_type_token(token, rest.trim_start());
        }
    }
    None
}

pub fn kind_for_type_token(token: &str, current_text: &str) -> Option<BlockKind> {
    let text = current_text.to_string();
    Some(match token {
        "h1" => BlockKind::Heading { level: 1, text },
        "h2" => BlockKind::Heading { level: 2, text },
        "todo" => BlockKind::TaskItem {
            text,
            checked: false,
        },
        "code" => BlockKind::Code {
            language: "rust".to_string(),
            code: text,
        },
        "embed" => BlockKind::ObjectEmbed {
            target_object_id: if text.trim().is_empty() {
                "linked-object".to_string()
            } else {
                text
            },
            display_mode: "card".to_string(),
        },
        "bullet" | "bulleted" => BlockKind::BulletedItem { text },
        "numbered" | "number" => BlockKind::NumberedItem { text },
        "quote" => BlockKind::Quote { text },
        "toggle" => BlockKind::Toggle {
            summary: text,
            body: String::new(),
            open: true,
        },
        "callout" => BlockKind::Callout {
            text,
            tone: "note".to_string(),
        },
        "divider" => BlockKind::Divider {
            rule: "horizontal".to_string(),
        },
        "table" => BlockKind::Table {
            headers: vec!["Column 1".to_string(), "Column 2".to_string()],
            rows: vec![vec![text, String::new()]],
        },
        "link" | "link_card" | "card" => BlockKind::LinkCard {
            target_object_id: if text.trim().is_empty() {
                "linked-object".to_string()
            } else {
                text.clone()
            },
            title: text,
            style: LinkCardStyle::Card,
        },
        "link_text" => BlockKind::LinkCard {
            target_object_id: if text.trim().is_empty() {
                "linked-object".to_string()
            } else {
                text.clone()
            },
            title: text,
            style: LinkCardStyle::Text,
        },
        "link_inline" => BlockKind::LinkCard {
            target_object_id: if text.trim().is_empty() {
                "linked-object".to_string()
            } else {
                text.clone()
            },
            title: text,
            style: LinkCardStyle::Inline,
        },
        "prop" | "inline_property" => {
            let key = if text.trim().is_empty() {
                "status".to_string()
            } else {
                text
            };
            BlockKind::InlineProperty {
                source_object_id: String::new(),
                property_key: key.clone(),
                label: key,
                value: String::new(),
            }
        }
        "toc" => BlockKind::TableOfContents { depth: 2 },
        "columns" => {
            let (left, right) = split_columns(&text);
            BlockKind::Columns { left, right }
        }
        "mention" | "mention_text" => BlockKind::MentionText {
            text,
            mentions: Vec::new(),
        },
        "paragraph" | "text" => BlockKind::Paragraph { text },
        _ => return None,
    })
}

fn split_columns(text: &str) -> (String, String) {
    match text.split_once('|') {
        Some((left, right)) => (left.trim().to_string(), right.trim().to_string()),
        None => (text.trim().to_string(), String::new()),
    }
}

/// Applies a typed string, including slash conversion, and keeps non-text blocks intact.
pub fn apply_editor_text(existing: &BlockKind, raw_text: &str) -> BlockKind {
    let trimmed = raw_text.trim_start();
    if let Some(rest) = trimmed.strip_prefix("/h1") {
        return BlockKind::Heading {
            level: 1,
            text: rest.trim_start().to_string(),
        };
    }
    if let Some(rest) = trimmed.strip_prefix("/h2") {
        return BlockKind::Heading {
            level: 2,
            text: rest.trim_start().to_string(),
        };
    }
    if let Some(rest) = trimmed.strip_prefix("/todo") {
        return BlockKind::TaskItem {
            text: rest.trim_start().to_string(),
            checked: false,
        };
    }
    if let Some(rest) = trimmed.strip_prefix("/code") {
        return BlockKind::Code {
            language: "rust".to_string(),
            code: rest.trim_start().to_string(),
        };
    }
    if let Some(rest) = trimmed.strip_prefix("/embed") {
        let target = rest.trim();
        return BlockKind::ObjectEmbed {
            target_object_id: if target.is_empty() {
                "linked-object".to_string()
            } else {
                target.to_string()
            },
            display_mode: "card".to_string(),
        };
    }
    if let Some(rest) = trimmed.strip_prefix("/text") {
        return BlockKind::Paragraph {
            text: rest.trim_start().to_string(),
        };
    }
    if let Some(kind) = kind_from_slash(trimmed) {
        return kind;
    }
    typed_update(existing, raw_text)
}

fn typed_update(existing: &BlockKind, raw_text: &str) -> BlockKind {
    match existing {
        BlockKind::ObjectEmbed { display_mode, .. } => BlockKind::ObjectEmbed {
            target_object_id: raw_text.to_string(),
            display_mode: display_mode.clone(),
        },
        BlockKind::MediaAttachment {
            blob_cid,
            thumbnail_cid,
            mime_type,
            ..
        } => BlockKind::MediaAttachment {
            blob_cid: blob_cid.clone(),
            thumbnail_cid: thumbnail_cid.clone(),
            caption: raw_text.to_string(),
            mime_type: mime_type.clone(),
        },
        BlockKind::Divider { .. } | BlockKind::Table { .. } | BlockKind::TableOfContents { .. } => {
            existing.clone()
        }
        other => other
            .with_updated_text(raw_text.to_string())
            .unwrap_or_else(|| other.clone()),
    }
}

pub fn template_line(kind: &BlockKind) -> String {
    match kind {
        BlockKind::Heading { level: 1, text } => format!("/h1 {text}"),
        BlockKind::Heading { text, .. } => format!("/h2 {text}"),
        BlockKind::TaskItem { text, .. } => format!("/todo {text}"),
        BlockKind::Code { code, .. } => format!("/code {code}"),
        BlockKind::ObjectEmbed {
            target_object_id, ..
        } => format!("/embed {target_object_id}"),
        BlockKind::Paragraph { text } => text.clone(),
        BlockKind::MediaAttachment { caption, .. } => caption.clone(),
        BlockKind::BulletedItem { text } => format!("/bullet {text}"),
        BlockKind::NumberedItem { text } => format!("/numbered {text}"),
        BlockKind::Quote { text } => format!("/quote {text}"),
        BlockKind::Toggle { summary, .. } => format!("/toggle {summary}"),
        BlockKind::Callout { text, .. } => format!("/callout {text}"),
        BlockKind::Divider { .. } => "/divider".to_string(),
        BlockKind::Table { .. } => "/table".to_string(),
        BlockKind::LinkCard {
            target_object_id,
            style,
            ..
        } => match style {
            LinkCardStyle::Text => format!("/link_text {target_object_id}"),
            LinkCardStyle::Card => format!("/link {target_object_id}"),
            LinkCardStyle::Inline => format!("/link_inline {target_object_id}"),
        },
        BlockKind::InlineProperty { property_key, .. } => format!("/prop {property_key}"),
        BlockKind::TableOfContents { .. } => "/toc".to_string(),
        BlockKind::Columns { left, right } => format!("/columns {left}|{right}"),
        BlockKind::MentionText { text, .. } => format!("/mention {text}"),
    }
}

impl BlockTreeStateMachine {
    pub fn toggle_disclosure(&mut self, block_id: &str) -> Result<BlockNode, BlockEditorError> {
        let (index, node) = self.locate(block_id)?;
        let BlockKind::Toggle {
            summary,
            body,
            open,
        } = node.kind
        else {
            return Err(BlockEditorError::WrongKind {
                id: block_id.to_string(),
                expected: "toggle",
            });
        };
        let updated = BlockNode::with_id(
            node.id,
            BlockKind::Toggle {
                summary,
                body,
                open: !open,
            },
        );
        self.update_block(index, updated.clone())?;
        Ok(updated)
    }

    pub fn set_link_style(
        &mut self,
        block_id: &str,
        style: LinkCardStyle,
    ) -> Result<BlockNode, BlockEditorError> {
        let (index, node) = self.locate(block_id)?;
        let BlockKind::LinkCard {
            target_object_id,
            title,
            ..
        } = node.kind
        else {
            return Err(BlockEditorError::WrongKind {
                id: block_id.to_string(),
                expected: "link_card",
            });
        };
        let updated = BlockNode::with_id(
            node.id,
            BlockKind::LinkCard {
                target_object_id,
                title,
                style,
            },
        );
        self.update_block(index, updated.clone())?;
        Ok(updated)
    }

    /// `row` 0 is the header. Later rows are body cells.
    pub fn set_table_cell(
        &mut self,
        block_id: &str,
        row: usize,
        col: usize,
        text: &str,
    ) -> Result<BlockNode, BlockEditorError> {
        let (index, node) = self.locate(block_id)?;
        let BlockKind::Table {
            mut headers,
            mut rows,
        } = node.kind
        else {
            return Err(BlockEditorError::WrongKind {
                id: block_id.to_string(),
                expected: "table",
            });
        };
        if row == 0 {
            if col >= headers.len() {
                return Err(BlockEditorError::TableCellOutOfBounds { row, col });
            }
            headers[col] = text.to_string();
        } else {
            let body = row - 1;
            if body >= rows.len() || col >= rows[body].len() {
                return Err(BlockEditorError::TableCellOutOfBounds { row, col });
            }
            rows[body][col] = text.to_string();
        }
        let updated = BlockNode::with_id(node.id, BlockKind::Table { headers, rows });
        self.update_block(index, updated.clone())?;
        Ok(updated)
    }

    /// Rewrites link titles, inline property values, and mention labels from a directory
    /// that the caller loaded through the vault query API.
    pub fn refresh_from_directory(
        &mut self,
        directory: &ObjectDirectory,
    ) -> Result<(), BlockEditorError> {
        let current = self.blocks()?;
        for (index, node) in current.into_iter().enumerate() {
            let refreshed = refresh_kind(node.kind, directory);
            let updated = BlockNode::with_id(node.id, refreshed);
            self.update_block(index, updated)?;
        }
        Ok(())
    }

    fn locate(&self, block_id: &str) -> Result<(usize, BlockNode), BlockEditorError> {
        let blocks = self.blocks()?;
        let index = blocks
            .iter()
            .position(|block| block.id == block_id)
            .ok_or_else(|| BlockEditorError::MissingBlock {
                id: block_id.to_string(),
            })?;
        Ok((index, blocks[index].clone()))
    }
}

pub fn apply_sprint18_action(
    editor: &mut BlockTreeStateMachine,
    block_id: &str,
    action: &str,
    arg: &str,
    directory: &ObjectDirectory,
) -> Result<(), BlockEditorError> {
    match action {
        "toggle" => {
            editor.toggle_disclosure(block_id)?;
        }
        "link-style" => {
            let style =
                LinkCardStyle::parse(arg).ok_or_else(|| BlockEditorError::UnsupportedAction {
                    action: format!("link-style:{arg}"),
                })?;
            editor.set_link_style(block_id, style)?;
            editor.refresh_from_directory(directory)?;
        }
        "table-cell" => {
            let (row, col, text) =
                parse_cell_arg(arg).ok_or_else(|| BlockEditorError::UnsupportedAction {
                    action: format!("table-cell:{arg}"),
                })?;
            editor.set_table_cell(block_id, row, col, text)?;
        }
        "refresh-mentions" => {
            editor.refresh_from_directory(directory)?;
        }
        other => {
            return Err(BlockEditorError::UnsupportedAction {
                action: other.to_string(),
            });
        }
    }
    Ok(())
}

fn parse_cell_arg(arg: &str) -> Option<(usize, usize, &str)> {
    let mut parts = arg.splitn(3, '\t');
    let row: usize = parts.next()?.parse().ok()?;
    let col: usize = parts.next()?.parse().ok()?;
    let text = parts.next().unwrap_or("");
    Some((row, col, text))
}

fn refresh_kind(kind: BlockKind, directory: &ObjectDirectory) -> BlockKind {
    match kind {
        BlockKind::LinkCard {
            target_object_id,
            title,
            style,
        } => {
            let title = directory
                .get(&target_object_id)
                .map(|entry| entry.title.clone())
                .unwrap_or(title);
            BlockKind::LinkCard {
                target_object_id,
                title,
                style,
            }
        }
        BlockKind::InlineProperty {
            source_object_id,
            property_key,
            label,
            value,
        } => {
            if let Some(entry) = directory.get(&source_object_id) {
                let value = entry
                    .properties
                    .get(&property_key)
                    .cloned()
                    .unwrap_or(value);
                BlockKind::InlineProperty {
                    source_object_id,
                    property_key,
                    label,
                    value,
                }
            } else {
                BlockKind::InlineProperty {
                    source_object_id,
                    property_key,
                    label,
                    value,
                }
            }
        }
        BlockKind::MentionText {
            mut text,
            mut mentions,
        } => {
            let mut order: Vec<usize> = (0..mentions.len()).collect();
            order.sort_by_key(|&index| std::cmp::Reverse(mentions[index].start));
            for index in order {
                let Some(entry) = directory.get(&mentions[index].target_id) else {
                    continue;
                };
                mentions[index].kind = if entry.member {
                    MentionKind::Member
                } else {
                    MentionKind::Object
                };
                if entry.title == mentions[index].label {
                    continue;
                }
                let start = mentions[index].start;
                let end = mentions[index].end;
                if end > text.len() || !text.is_char_boundary(start) || !text.is_char_boundary(end)
                {
                    continue;
                }
                let token = format!("@{}", entry.title);
                let old_len = end - start;
                text.replace_range(start..end, &token);
                mentions[index].end = start + token.len();
                mentions[index].label = entry.title.clone();
                let delta = token.len() as isize - old_len as isize;
                if delta != 0 {
                    for other in &mut mentions {
                        if other.start >= end {
                            other.start = shift_offset(other.start, delta);
                            other.end = shift_offset(other.end, delta);
                        }
                    }
                }
            }
            BlockKind::MentionText { text, mentions }
        }
        other => other,
    }
}

fn shift_offset(offset: usize, delta: isize) -> usize {
    if delta >= 0 {
        offset + delta as usize
    } else {
        offset.saturating_sub((-delta) as usize)
    }
}
