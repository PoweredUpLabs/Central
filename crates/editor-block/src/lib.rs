mod bookmark;
mod chrome;
mod markdown;
mod media_object;
mod migrate;
mod ops;
mod sprint18;
mod sprint26;
mod sprint27;
mod text;
mod tree;
mod undo;

pub use bookmark::{
    clear_bookmark_mocks, fetch_bookmark_preview, keep_bookmark_preview, mock_bookmark_body,
    mock_bookmark_fail_times, parse_bookmark_html, preview_bookmark, skip_bookmark_image,
    BookmarkBlockProps, BookmarkError, BookmarkPreview, CENTRAL_BOOKMARK_DESCRIPTION,
    CENTRAL_BOOKMARK_FAIL_URL, CENTRAL_BOOKMARK_FIXTURE_URL, CENTRAL_BOOKMARK_IMAGE,
    CENTRAL_BOOKMARK_TITLE,
};
pub use chrome::{collection_titles, ChromeReadout, ChromeWorkspace};
pub use markdown::normalize_markdown;
pub use media_object::{
    central_media_objects, insert_existing_file, insert_media_from_path, list_space_file_objects,
    media_action_label, media_body, mime_from_path, presentation_summary, props_from_file_doc,
    toggle_media_presentation, MediaBlockProps, MediaCropRect, MediaObjectError, MediaObjectKind,
    MediaObjectView, MediaPresentation, PreviewState,
};
pub use migrate::migrate_flat_blocks;
pub use ops::{BlockOp, BlockSnapshot};
pub use text::minimal_splice;
pub use tree::{
    BlockDoc, BlockError, BlockId, BlockKindV2, BlockView, MarkSpan, BODY_KEY, ROOT_BLOCK_ID,
};
pub use undo::UndoStack;

use automerge::{
    transaction::Transactable, AutoCommit, ObjId, ObjType, ReadDoc, ScalarValue, Value,
};
use db_core::types::{Blake3Hash, ObjectId};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

pub use sprint18::{
    apply_editor_text, apply_sprint18_action, compose_mention_text, inline_property_kind,
    kind_for_type_token, kind_from_slash, link_card_kind, project_blocks, template_line,
    LinkCardStyle, MentionKind, MentionPiece, ObjectDirectory, ProjectedBlock, ResolvedObject,
    Sprint18Surface, TextMention,
};
pub use sprint26::{
    confirm_unsafe_address, open_web_address, render_inline_math, CellMove, CellPos, LinkCardFace,
    LinkTargetFacts, PageMatch, PasteLinkChoice, PasteLinkOutcome, SyncedBlockStore, TextAnchor,
    TocRailEntry, WebAddressOpen,
};
pub use sprint27::{
    image_tools_demo, media_summaries, read_linked_path, BookmarkDraft, BookmarkSave, CanvasEdge,
    CanvasNode, CropRect, FreeformCanvas, ImageTools, InkPoint, InkStroke, LinkedFile,
    LinkedFileMode, MediaToolError, PageInk, PdfAnnotation, PdfDocument,
};

#[derive(Debug, Error)]
pub enum BlockEditorError {
    #[error("automerge error: {0}")]
    Automerge(#[from] automerge::AutomergeError),
    #[error("block index out of bounds: {index} (len {len})")]
    IndexOutOfBounds { index: usize, len: usize },
    #[error("cursor offset {offset} out of bounds for text length {len}")]
    InvalidCursorOffset { offset: usize, len: usize },
    #[error("block at index {index} does not support text splitting/merging")]
    NonTextBlock { index: usize },
    #[error("cannot merge first block (index 0) with previous")]
    CannotMergeFirstBlock,
    #[error("unknown block {id}")]
    MissingBlock { id: String },
    #[error("block {id} is not a {expected}")]
    WrongKind { id: String, expected: &'static str },
    #[error("table cell {row},{col} is outside the table")]
    TableCellOutOfBounds { row: usize, col: usize },
    #[error("unsupported editor action {action}")]
    UnsupportedAction { action: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "block_type", rename_all = "snake_case")]
pub enum BlockKind {
    Heading {
        level: u8,
        text: String,
    },
    Paragraph {
        text: String,
    },
    Code {
        language: String,
        code: String,
    },
    TaskItem {
        text: String,
        checked: bool,
    },
    ObjectEmbed {
        target_object_id: ObjectId,
        display_mode: String,
    },
    MediaAttachment {
        blob_cid: Blake3Hash,
        thumbnail_cid: Option<Blake3Hash>,
        caption: String,
        mime_type: String,
    },
    /// `CVS.BLK.210.306` — one bulleted item. A run of these is a bulleted list.
    BulletedItem {
        text: String,
    },
    /// `CVS.BLK.210.306` — one numbered item. The number is assigned from the run.
    NumberedItem {
        text: String,
    },
    /// `CVS.BLK.210.306` — a quote. The body is this block's text, not nested blocks.
    Quote {
        text: String,
    },
    /// `CVS.BLK.210.306` — a toggle. `body` is text on this block. Nested blocks are later.
    Toggle {
        summary: String,
        body: String,
        open: bool,
    },
    /// `CVS.BLK.210.306` — a callout with a single text body. Nested callouts are later.
    Callout {
        text: String,
        tone: String,
    },
    /// `CVS.BLK.210.306` — a horizontal divider.
    Divider {
        rule: String,
    },
    /// `CVS.BLK.230.201` — header row plus body cells.
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    /// `CVS.BLK.230.202` — a link to another object as text, a card, or an inline chip.
    LinkCard {
        target_object_id: ObjectId,
        title: String,
        style: LinkCardStyle,
    },
    /// `CVS.BLK.230.202` — one property shown inside the page.
    InlineProperty {
        source_object_id: ObjectId,
        property_key: String,
        label: String,
        value: String,
    },
    /// `CVS.BLK.230.203` — table of contents. `depth` 2 keeps heading levels 1 and 2.
    TableOfContents {
        depth: u8,
    },
    /// `CVS.BLK.230.203` — two columns of text. Dragging blocks into a column is later.
    Columns {
        left: String,
        right: String,
    },
    /// `CVS.BLK.210.310` — text that contains object and member mentions.
    MentionText {
        text: String,
        mentions: Vec<TextMention>,
    },
}

impl BlockKind {
    pub fn text_content(&self) -> Option<&str> {
        match self {
            Self::Heading { text, .. }
            | Self::Paragraph { text }
            | Self::TaskItem { text, .. }
            | Self::BulletedItem { text }
            | Self::NumberedItem { text }
            | Self::Quote { text }
            | Self::Callout { text, .. }
            | Self::MentionText { text, .. } => Some(text.as_str()),
            Self::Code { code, .. } => Some(code.as_str()),
            Self::Toggle { summary, .. } => Some(summary.as_str()),
            Self::LinkCard { title, .. } => Some(title.as_str()),
            Self::InlineProperty { value, .. } => Some(value.as_str()),
            Self::Columns { left, .. } => Some(left.as_str()),
            Self::ObjectEmbed { .. }
            | Self::MediaAttachment { .. }
            | Self::Divider { .. }
            | Self::Table { .. }
            | Self::TableOfContents { .. } => None,
        }
    }

    pub fn with_updated_text(&self, new_text: String) -> Option<Self> {
        match self {
            Self::Heading { level, .. } => Some(Self::Heading {
                level: *level,
                text: new_text,
            }),
            Self::Paragraph { .. } => Some(Self::Paragraph { text: new_text }),
            Self::Code { language, .. } => Some(Self::Code {
                language: language.clone(),
                code: new_text,
            }),
            Self::TaskItem { checked, .. } => Some(Self::TaskItem {
                text: new_text,
                checked: *checked,
            }),
            Self::BulletedItem { .. } => Some(Self::BulletedItem { text: new_text }),
            Self::NumberedItem { .. } => Some(Self::NumberedItem { text: new_text }),
            Self::Quote { .. } => Some(Self::Quote { text: new_text }),
            Self::Callout { tone, .. } => Some(Self::Callout {
                text: new_text,
                tone: tone.clone(),
            }),
            Self::Toggle { body, open, .. } => Some(Self::Toggle {
                summary: new_text,
                body: body.clone(),
                open: *open,
            }),
            Self::LinkCard {
                target_object_id,
                style,
                ..
            } => Some(Self::LinkCard {
                target_object_id: target_object_id.clone(),
                title: new_text,
                style: *style,
            }),
            Self::InlineProperty {
                source_object_id,
                property_key,
                label,
                ..
            } => Some(Self::InlineProperty {
                source_object_id: source_object_id.clone(),
                property_key: property_key.clone(),
                label: label.clone(),
                value: new_text,
            }),
            Self::Columns { right, .. } => Some(Self::Columns {
                left: new_text,
                right: right.clone(),
            }),
            Self::MentionText { mentions, .. } => {
                let mentions = mentions
                    .iter()
                    .filter(|mention| mention.end <= new_text.len())
                    .cloned()
                    .collect();
                Some(Self::MentionText {
                    text: new_text,
                    mentions,
                })
            }
            Self::ObjectEmbed { .. }
            | Self::MediaAttachment { .. }
            | Self::Divider { .. }
            | Self::Table { .. }
            | Self::TableOfContents { .. } => None,
        }
    }

    pub fn continuation_block(&self, remainder_text: String) -> Option<Self> {
        match self {
            // Pressing Enter on a Heading creates a Paragraph below it
            Self::Heading { .. } | Self::Paragraph { .. } => Some(Self::Paragraph {
                text: remainder_text,
            }),
            Self::Code { language, .. } => Some(Self::Code {
                language: language.clone(),
                code: remainder_text,
            }),
            Self::TaskItem { .. } => Some(Self::TaskItem {
                text: remainder_text,
                checked: false,
            }),
            Self::BulletedItem { .. } => Some(Self::BulletedItem {
                text: remainder_text,
            }),
            Self::NumberedItem { .. } => Some(Self::NumberedItem {
                text: remainder_text,
            }),
            Self::Quote { .. } => Some(Self::Quote {
                text: remainder_text,
            }),
            Self::Callout { tone, .. } => Some(Self::Callout {
                text: remainder_text,
                tone: tone.clone(),
            }),
            Self::Toggle { .. }
            | Self::LinkCard { .. }
            | Self::InlineProperty { .. }
            | Self::Columns { .. }
            | Self::MentionText { .. } => Some(Self::Paragraph {
                text: remainder_text,
            }),
            Self::ObjectEmbed { .. }
            | Self::MediaAttachment { .. }
            | Self::Divider { .. }
            | Self::Table { .. }
            | Self::TableOfContents { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockNode {
    pub id: String,
    pub kind: BlockKind,
}

impl BlockNode {
    pub fn new(kind: BlockKind) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            kind,
        }
    }

    pub fn with_id(id: impl Into<String>, kind: BlockKind) -> Self {
        Self {
            id: id.into(),
            kind,
        }
    }
}

/// Headless polymorphic block-tree state machine backed by an Automerge CRDT list.
pub struct BlockTreeStateMachine {
    doc: AutoCommit,
    blocks_list_id: ObjId,
    mutation_count: usize,
}

impl Default for BlockTreeStateMachine {
    fn default() -> Self {
        Self::new()
    }
}

impl BlockTreeStateMachine {
    pub fn new() -> Self {
        let mut doc = AutoCommit::new();
        let blocks_list_id = doc
            .put_object(automerge::ROOT, "blocks", ObjType::List)
            .expect("failed to initialize blocks list in Automerge root");
        // Sprint 40: also seed the tree body so shell paths can use BlockDoc.
        {
            let mut body = BlockDoc::new(&mut doc);
            let _ = body.ensure_body();
        }
        Self {
            doc,
            blocks_list_id,
            mutation_count: 0,
        }
    }

    pub fn from_automerge_bytes(bytes: &[u8]) -> Result<Self, BlockEditorError> {
        let mut doc = AutoCommit::load(bytes)?;
        let blocks_list_id = match doc.get(automerge::ROOT, "blocks")? {
            Some((Value::Object(ObjType::List), id)) => id,
            _ => doc.put_object(automerge::ROOT, "blocks", ObjType::List)?,
        };
        // Migrate legacy flat list → body tree when needed; leave `blocks` in place.
        let _ = migrate_flat_blocks(&mut doc);
        Ok(Self {
            doc,
            blocks_list_id,
            mutation_count: 0,
        })
    }

    /// Borrow the Automerge document as a [`BlockDoc`] tree API.
    pub fn block_doc(&mut self) -> BlockDoc<'_> {
        BlockDoc::new(&mut self.doc)
    }

    pub fn to_automerge_bytes(&mut self) -> Vec<u8> {
        self.doc.save()
    }

    pub fn mutation_count(&self) -> usize {
        self.mutation_count
    }

    pub fn len(&self) -> usize {
        self.doc.length(&self.blocks_list_id)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// `CVS.SCM.400.103` — start this document from a template's blocks: everything here is
    /// replaced with copies of `template`'s blocks. A template with no text changes nothing.
    pub fn start_from(&mut self, template: &mut Self) -> Result<(), BlockEditorError> {
        let _ = migrate_flat_blocks(&mut template.doc);
        let source = template.block_doc();
        if source.outline().map_or(true, |blocks| blocks.is_empty()) {
            return Ok(());
        }
        let copies = self
            .block_doc()
            .replace_with_copy_of(&source)
            .map_err(|err| BlockEditorError::UnsupportedAction {
                action: format!("start from a template: {err}"),
            })?;
        for index in (0..self.len()).rev() {
            self.doc.delete(&self.blocks_list_id, index)?;
        }
        for block in template.blocks()? {
            let Some(copy) = copies.get(&BlockId(block.id.clone())) else {
                continue;
            };
            let index = self.len();
            let map_id = self
                .doc
                .insert_object(&self.blocks_list_id, index, ObjType::Map)?;
            let block = BlockNode::with_id(copy.0.clone(), block.kind);
            self.write_block_to_map(&map_id, &block)?;
        }
        self.mutation_count += 1;
        Ok(())
    }

    pub fn append_block(&mut self, block: BlockNode) -> Result<usize, BlockEditorError> {
        let idx = self.len();
        self.insert_block(idx, block)?;
        Ok(idx)
    }

    pub fn insert_block(&mut self, index: usize, block: BlockNode) -> Result<(), BlockEditorError> {
        let len = self.len();
        if index > len {
            return Err(BlockEditorError::IndexOutOfBounds { index, len });
        }
        let map_id = self
            .doc
            .insert_object(&self.blocks_list_id, index, ObjType::Map)?;
        self.write_block_to_map(&map_id, &block)?;
        self.mirror_insert_to_body(index, &block);
        self.mutation_count += 1;
        Ok(())
    }

    pub fn update_block(&mut self, index: usize, block: BlockNode) -> Result<(), BlockEditorError> {
        let len = self.len();
        if index >= len {
            return Err(BlockEditorError::IndexOutOfBounds { index, len });
        }
        let map_id = self.get_block_obj_id(index)?;
        self.write_block_to_map(&map_id, &block)?;
        self.mirror_update_to_body(&block);
        self.mutation_count += 1;
        Ok(())
    }

    pub fn get_block(&self, index: usize) -> Result<BlockNode, BlockEditorError> {
        let len = self.len();
        if index >= len {
            return Err(BlockEditorError::IndexOutOfBounds { index, len });
        }
        let map_id = self.get_block_obj_id(index)?;
        self.read_block_from_map(&map_id)
    }

    pub fn blocks(&self) -> Result<Vec<BlockNode>, BlockEditorError> {
        let len = self.len();
        let mut out = Vec::with_capacity(len);
        for i in 0..len {
            out.push(self.get_block(i)?);
        }
        Ok(out)
    }

    /// Splits the block at `index` at `cursor_offset` (`Enter` key behavior).
    /// Updates `index` with the prefix before `cursor_offset` and inserts a continuation
    /// block at `index + 1` with the suffix after `cursor_offset`.
    pub fn split_block(
        &mut self,
        index: usize,
        cursor_offset: usize,
    ) -> Result<(BlockNode, BlockNode), BlockEditorError> {
        let current = self.get_block(index)?;
        let text = current
            .kind
            .text_content()
            .ok_or(BlockEditorError::NonTextBlock { index })?;

        if cursor_offset > text.len() || !text.is_char_boundary(cursor_offset) {
            return Err(BlockEditorError::InvalidCursorOffset {
                offset: cursor_offset,
                len: text.len(),
            });
        }

        let left = text[..cursor_offset].to_string();
        let right = text[cursor_offset..].to_string();

        let updated_kind = current
            .kind
            .with_updated_text(left)
            .ok_or(BlockEditorError::NonTextBlock { index })?;
        let next_kind = current
            .kind
            .continuation_block(right)
            .ok_or(BlockEditorError::NonTextBlock { index })?;

        let updated_current = BlockNode::with_id(current.id, updated_kind);
        let inserted_next = BlockNode::new(next_kind);

        self.update_block(index, updated_current.clone())?;
        self.insert_block(index + 1, inserted_next.clone())?;

        Ok((updated_current, inserted_next))
    }

    /// Merges the block at `index` into `index - 1` (`Backspace` at offset 0 behavior).
    /// Returns the merged block at `index - 1` and the byte offset where the cursor should land.
    pub fn merge_with_previous(
        &mut self,
        index: usize,
    ) -> Result<(BlockNode, usize), BlockEditorError> {
        if index == 0 {
            return Err(BlockEditorError::CannotMergeFirstBlock);
        }
        let prev = self.get_block(index - 1)?;
        let curr = self.get_block(index)?;

        let prev_text = prev
            .kind
            .text_content()
            .ok_or(BlockEditorError::NonTextBlock { index: index - 1 })?;
        let curr_text = curr
            .kind
            .text_content()
            .ok_or(BlockEditorError::NonTextBlock { index })?;

        let join_offset = prev_text.len();
        let combined = format!("{prev_text}{curr_text}");
        let merged_kind = prev
            .kind
            .with_updated_text(combined)
            .ok_or(BlockEditorError::NonTextBlock { index: index - 1 })?;

        let merged_node = BlockNode::with_id(prev.id, merged_kind);
        let removed_id = curr.id.clone();
        self.update_block(index - 1, merged_node.clone())?;
        self.doc.delete(&self.blocks_list_id, index)?;
        self.mirror_delete_to_body(&removed_id);
        self.mutation_count += 1;

        Ok((merged_node, join_offset))
    }

    /// Reorders a block from `from_index` to `to_index` inside the Automerge list.
    pub fn reorder_block(
        &mut self,
        from_index: usize,
        to_index: usize,
    ) -> Result<(), BlockEditorError> {
        let len = self.len();
        if from_index >= len {
            return Err(BlockEditorError::IndexOutOfBounds {
                index: from_index,
                len,
            });
        }
        if to_index >= len {
            return Err(BlockEditorError::IndexOutOfBounds {
                index: to_index,
                len,
            });
        }
        if from_index == to_index {
            return Ok(());
        }

        let node = self.get_block(from_index)?;
        self.doc.delete(&self.blocks_list_id, from_index)?;
        self.mirror_delete_to_body(&node.id);
        let map_id = self
            .doc
            .insert_object(&self.blocks_list_id, to_index, ObjType::Map)?;
        self.write_block_to_map(&map_id, &node)?;
        self.mirror_insert_to_body(to_index, &node);
        self.mutation_count += 1;
        Ok(())
    }

    /// Inserts a new continuation block right after `after_block_id` via `split_block` at the end of the block.
    pub fn split_or_insert_after(
        &mut self,
        after_block_id: &str,
    ) -> Result<BlockNode, BlockEditorError> {
        let current_blocks = self.blocks()?;
        if let Some(idx) = current_blocks.iter().position(|b| b.id == after_block_id) {
            if let Some(txt) = current_blocks[idx].kind.text_content() {
                let (_, inserted) = self.split_block(idx, txt.len())?;
                return Ok(inserted);
            }
            let next_node = BlockNode::new(BlockKind::Paragraph {
                text: String::new(),
            });
            self.insert_block(idx + 1, next_node.clone())?;
            return Ok(next_node);
        }
        let next_node = BlockNode::new(BlockKind::Paragraph {
            text: String::new(),
        });
        self.append_block(next_node.clone())?;
        Ok(next_node)
    }

    /// Deletes a block by its `block_id` (`Backspace` on an empty block).
    pub fn delete_block_by_id(&mut self, block_id: &str) -> Result<bool, BlockEditorError> {
        let current_blocks = self.blocks()?;
        if let Some(idx) = current_blocks.iter().position(|b| b.id == block_id) {
            self.doc.delete(&self.blocks_list_id, idx)?;
            self.mirror_delete_to_body(block_id);
            self.mutation_count += 1;
            return Ok(true);
        }
        Ok(false)
    }

    /// Updates a block's text and converts its `BlockKind` if the text begins with a slash command
    /// (`/h1`, `/h2`, `/todo`, `/code`, `/embed`, `/text`, plus the sprint 18 kinds).
    ///
    /// Text updates use a minimal common-prefix/suffix splice on the body tree when present,
    /// and always keep the flat `blocks` list in sync for the shell.
    pub fn update_block_text_or_slash(
        &mut self,
        block_id: &str,
        raw_text: &str,
    ) -> Result<Option<BlockNode>, BlockEditorError> {
        let current_blocks = self.blocks()?;
        let Some(idx) = current_blocks.iter().position(|b| b.id == block_id) else {
            // CVS.BLK.210.301 — blocks made by the editor's Enter key live only in the
            // body tree, not the flat list. Their text used to be dropped here, so
            // anything typed after pressing Enter was lost. Save it to the body.
            self.update_body_only_text(block_id, raw_text);
            return Ok(None);
        };
        let existing = &current_blocks[idx];
        let existing_kind = existing.kind.clone();
        let new_kind = apply_editor_text(&existing.kind, raw_text);
        let updated = BlockNode::with_id(existing.id.clone(), new_kind);
        if legacy_kind_to_v2(&existing_kind) == legacy_kind_to_v2(&updated.kind) {
            // `update_block` would copy the flat list's kind onto the body; the
            // text alone is mirrored below.
            let map_id = self.get_block_obj_id(idx)?;
            self.write_block_to_map(&map_id, &updated)?;
            self.mutation_count += 1;
        } else {
            self.update_block(idx, updated.clone())?;
        }

        // Delegate character-level text to BlockDoc when the body tree exists.
        if let Ok(true) = BlockDoc::new(&mut self.doc).has_body() {
            let id = BlockId(block_id.to_string());
            let mut body = BlockDoc::new(&mut self.doc);
            if body.ensure_body().is_ok() {
                // Mirror kind + text for the matching body block when present.
                if let Ok(views) = body.outline() {
                    if views.iter().any(|v| v.id.as_str() == block_id) {
                        let text = updated.kind.text_content().unwrap_or("");
                        let _ = body.replace_text_minimal(&id, text);
                        // Only when the typing itself changed the kind (a shortcut). The
                        // body may hold a kind picked from the slash or block menu that
                        // the flat list never learnt, and typing must not undo it.
                        let was = legacy_kind_to_v2(&existing_kind);
                        if let Some(v2) = legacy_kind_to_v2(&updated.kind) {
                            if was != Some(v2) {
                                let _ = body.turn_into(&id, v2);
                            }
                        }
                    }
                }
            }
        }
        Ok(Some(updated))
    }

    /// Writes text to a block that exists only in the body tree (no flat-list row).
    fn update_body_only_text(&mut self, block_id: &str, raw_text: &str) {
        let mut body = BlockDoc::new(&mut self.doc);
        if !body.has_body().unwrap_or(false) {
            return;
        }
        let in_body = body
            .outline()
            .ok()
            .is_some_and(|views| views.iter().any(|v| v.id.as_str() == block_id));
        if in_body {
            let _ = body.replace_text_minimal(&BlockId(block_id.to_string()), raw_text);
        }
    }

    /// Sync collapsed writing-state onto the body block `collapsed` prop when present.
    pub fn sync_collapsed_prop(
        &mut self,
        block_id: &str,
        collapsed: bool,
    ) -> Result<(), BlockEditorError> {
        if let Ok(true) = BlockDoc::new(&mut self.doc).has_body() {
            let mut body = BlockDoc::new(&mut self.doc);
            let id = BlockId(block_id.to_string());
            if body
                .outline()
                .ok()
                .is_some_and(|views| views.iter().any(|v| v.id.as_str() == block_id))
            {
                let _ = body.set_prop(&id, "collapsed", serde_json::json!(collapsed));
            }
        }
        Ok(())
    }

    fn mirror_insert_to_body(&mut self, index: usize, block: &BlockNode) {
        let Ok(true) = BlockDoc::new(&mut self.doc).has_body() else {
            return;
        };
        let Some(kind) = legacy_kind_to_v2(&block.kind) else {
            return;
        };
        let text = block.kind.text_content().unwrap_or("").to_string();
        let mut body = BlockDoc::new(&mut self.doc);
        let root = BlockId::root();
        let id = BlockId(block.id.clone());
        // Prefer preserving the flat-list id via restore snapshot.
        let _ = body.restore_snapshot(
            &root,
            index,
            BlockSnapshot {
                id,
                kind,
                text,
                props: legacy_props(&block.kind),
                children: Vec::new(),
            },
        );
    }

    fn mirror_update_to_body(&mut self, block: &BlockNode) {
        let Ok(true) = BlockDoc::new(&mut self.doc).has_body() else {
            return;
        };
        let id = BlockId(block.id.clone());
        let mut body = BlockDoc::new(&mut self.doc);
        let Ok(views) = body.outline() else {
            return;
        };
        if !views.iter().any(|v| v.id == id) {
            return;
        }
        if let Some(kind) = legacy_kind_to_v2(&block.kind) {
            let _ = body.turn_into(&id, kind);
        }
        let text = block.kind.text_content().unwrap_or("");
        let _ = body.replace_text_minimal(&id, text);
        for (key, value) in legacy_props(&block.kind) {
            let _ = body.set_prop(&id, &key, value);
        }
    }

    fn mirror_delete_to_body(&mut self, block_id: &str) {
        let Ok(true) = BlockDoc::new(&mut self.doc).has_body() else {
            return;
        };
        let mut body = BlockDoc::new(&mut self.doc);
        let id = BlockId(block_id.to_string());
        if body
            .outline()
            .ok()
            .is_some_and(|views| views.iter().any(|v| v.id == id))
        {
            let _ = body.delete(&id);
        }
    }

    fn get_block_obj_id(&self, index: usize) -> Result<ObjId, BlockEditorError> {
        match self.doc.get(&self.blocks_list_id, index)? {
            Some((Value::Object(ObjType::Map), id)) => Ok(id),
            _ => Err(BlockEditorError::IndexOutOfBounds {
                index,
                len: self.len(),
            }),
        }
    }

    fn write_block_to_map(
        &mut self,
        map_id: &ObjId,
        block: &BlockNode,
    ) -> Result<(), BlockEditorError> {
        self.doc.put(map_id, "id", block.id.as_str())?;
        let serialized_kind =
            serde_json::to_string(&block.kind).expect("BlockKind serialization is infallible");
        self.doc
            .put(map_id, "kind_json", serialized_kind.as_str())?;
        Ok(())
    }

    fn read_block_from_map(&self, map_id: &ObjId) -> Result<BlockNode, BlockEditorError> {
        let id = match self.doc.get(map_id, "id")? {
            Some((Value::Scalar(s), _)) => match s.as_ref() {
                ScalarValue::Str(smol) => smol.to_string(),
                _ => String::new(),
            },
            _ => String::new(),
        };
        let kind_json = match self.doc.get(map_id, "kind_json")? {
            Some((Value::Scalar(s), _)) => match s.as_ref() {
                ScalarValue::Str(smol) => smol.to_string(),
                _ => String::new(),
            },
            _ => String::new(),
        };
        let kind: BlockKind = serde_json::from_str(&kind_json).unwrap_or(BlockKind::Paragraph {
            text: String::new(),
        });
        Ok(BlockNode { id, kind })
    }
}

fn legacy_kind_to_v2(kind: &BlockKind) -> Option<BlockKindV2> {
    Some(match kind {
        BlockKind::Heading { level: 1, .. } => BlockKindV2::Heading1,
        BlockKind::Heading { level: 2, .. } => BlockKindV2::Heading2,
        BlockKind::Heading { .. } => BlockKindV2::Heading3,
        BlockKind::Paragraph { .. } | BlockKind::MentionText { .. } => BlockKindV2::Paragraph,
        BlockKind::Code { .. } => BlockKindV2::Code,
        BlockKind::TaskItem { .. } => BlockKindV2::Checkbox,
        BlockKind::BulletedItem { .. } => BlockKindV2::Bulleted,
        BlockKind::NumberedItem { .. } => BlockKindV2::Numbered,
        BlockKind::Quote { .. } => BlockKindV2::Quote,
        BlockKind::Callout { .. } => BlockKindV2::Callout,
        BlockKind::Toggle { .. } => BlockKindV2::Toggle,
        BlockKind::Divider { .. } => BlockKindV2::Divider,
        BlockKind::Table { .. } => BlockKindV2::Table,
        BlockKind::Columns { .. } => BlockKindV2::Columns,
        BlockKind::LinkCard { .. } => BlockKindV2::Link,
        BlockKind::InlineProperty { .. } => BlockKindV2::Property,
        BlockKind::TableOfContents { .. } => BlockKindV2::Toc,
        BlockKind::ObjectEmbed { .. } => BlockKindV2::Embed,
        BlockKind::MediaAttachment { .. } => BlockKindV2::Media,
    })
}

fn legacy_props(kind: &BlockKind) -> std::collections::BTreeMap<String, serde_json::Value> {
    let mut props = std::collections::BTreeMap::new();
    match kind {
        BlockKind::Code { language, .. } => {
            props.insert("language".into(), serde_json::json!(language));
        }
        BlockKind::TaskItem { checked, .. } => {
            props.insert("checked".into(), serde_json::json!(checked));
        }
        // Do not map Toggle.open → props.collapsed. Collapse is writing-state /
        // set_block_collapsed; open is the toggle's own expand flag (CVS.BLK.170.102).
        BlockKind::Callout { tone, .. } => {
            props.insert("style".into(), serde_json::json!(tone));
        }
        _ => {}
    }
    props
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_polymorphic_block_split_merge_and_reorder() {
        let mut editor = BlockTreeStateMachine::new();

        editor
            .append_block(BlockNode::new(BlockKind::Heading {
                level: 1,
                text: "Central Architecture".to_string(),
            }))
            .unwrap();
        editor
            .append_block(BlockNode::new(BlockKind::TaskItem {
                text: "Build CAS engine".to_string(),
                checked: true,
            }))
            .unwrap();
        editor
            .append_block(BlockNode::new(BlockKind::Code {
                language: "rust".to_string(),
                code: "fn main() {}".to_string(),
            }))
            .unwrap();
        editor
            .append_block(BlockNode::new(BlockKind::ObjectEmbed {
                target_object_id: "obj-person-1".to_string(),
                display_mode: "card".to_string(),
            }))
            .unwrap();
        editor
            .append_block(BlockNode::new(BlockKind::MediaAttachment {
                blob_cid: Blake3Hash::from_bytes(b"sample-image"),
                thumbnail_cid: Some(Blake3Hash::from_bytes(b"sample-thumb")),
                caption: "Receipt scan".to_string(),
                mime_type: "image/webp".to_string(),
            }))
            .unwrap();

        assert_eq!(editor.len(), 5);

        // Split Heading at "Central " -> Heading("Central") + Paragraph("Architecture")
        let (left, right) = editor.split_block(0, 8).unwrap();
        assert_eq!(
            left.kind,
            BlockKind::Heading {
                level: 1,
                text: "Central ".to_string()
            }
        );
        assert_eq!(
            right.kind,
            BlockKind::Paragraph {
                text: "Architecture".to_string()
            }
        );
        assert_eq!(editor.len(), 6);

        // Merge Paragraph("Architecture") back into Heading("Central ")
        let (merged, cursor) = editor.merge_with_previous(1).unwrap();
        assert_eq!(cursor, 8);
        assert_eq!(
            merged.kind,
            BlockKind::Heading {
                level: 1,
                text: "Central Architecture".to_string()
            }
        );
        assert_eq!(editor.len(), 5);

        // Reorder Code block (index 2) to index 1
        editor.reorder_block(2, 1).unwrap();
        let blocks = editor.blocks().unwrap();
        assert!(matches!(blocks[1].kind, BlockKind::Code { .. }));
        assert!(matches!(blocks[2].kind, BlockKind::TaskItem { .. }));

        // Round-trip through Automerge bytes
        let saved = editor.to_automerge_bytes();
        let restored = BlockTreeStateMachine::from_automerge_bytes(&saved).unwrap();
        assert_eq!(restored.blocks().unwrap(), blocks);
    }

    #[test]
    fn cvs_scm_400_103_starts_from_a_templates_blocks() {
        let mut template = BlockTreeStateMachine::new();
        template
            .append_block(BlockNode::with_id(
                "t1",
                BlockKind::Heading {
                    level: 1,
                    text: "Agenda".into(),
                },
            ))
            .unwrap();
        // The editor's Enter key adds blocks to the body tree only.
        let first = BlockId::from("t1");
        let (second, _) = template.block_doc().split(&first, 6).unwrap();
        template
            .block_doc()
            .replace_text_minimal(&second, "Notes")
            .unwrap();
        template
            .block_doc()
            .set_mark(&second, 0..5, "bold", Some("true"))
            .unwrap();

        let mut note = BlockTreeStateMachine::new();
        note.append_block(BlockNode::with_id(
            "n1",
            BlockKind::Paragraph {
                text: String::new(),
            },
        ))
        .unwrap();
        note.start_from(&mut template).unwrap();

        let mut saved = BlockTreeStateMachine::from_automerge_bytes(&note.to_automerge_bytes())
            .expect("the copy loads again");
        let outline = saved.block_doc().outline().unwrap();
        let texts: Vec<_> = outline.iter().map(|block| block.text.as_str()).collect();
        assert_eq!(texts, ["Agenda", "Notes"]);
        assert_eq!(outline[0].kind, BlockKindV2::Heading1);
        assert_eq!(outline[1].marks[0].name, "bold");
        // Copies carry their own ids, and the flat list follows the same ones.
        assert_ne!(outline[0].id.as_str(), "t1");
        assert_eq!(saved.blocks().unwrap()[0].id, outline[0].id.0);

        // An empty template leaves what is there.
        note.start_from(&mut BlockTreeStateMachine::new()).unwrap();
        assert_eq!(note.blocks().unwrap().len(), 1);
    }
}
