//! Sprint 26 writing tools.
//!
//! Selection, paste choices, collapse, synced blocks, and the table-of-contents
//! rail. Sprint 18 and 21 block kinds and marks stay as they are.

use std::collections::{BTreeMap, BTreeSet};

use automerge::transaction::Transactable;
use automerge::{ReadDoc, ScalarValue, Value};
use serde::{Deserialize, Serialize};

use super::sprint18::{MentionKind, TextMention};
use super::{BlockEditorError, BlockKind, BlockNode, BlockTreeStateMachine};

const WRITING_KEY: &str = "sprint26_writing";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct WritingState {
    #[serde(default)]
    collapsed: BTreeSet<String>,
    #[serde(default)]
    nested: BTreeMap<String, Vec<BlockNode>>,
    #[serde(default)]
    sync_of: BTreeMap<String, String>,
    #[serde(default)]
    block_select: bool,
    #[serde(default)]
    selected: Vec<String>,
    #[serde(default)]
    styles: BTreeMap<String, String>,
    #[serde(default)]
    paste_choice: String,
    #[serde(default)]
    inline_code: BTreeMap<String, CodeSpan>,
    #[serde(default)]
    link_face: BTreeMap<String, String>,
    #[serde(default)]
    cell_color: BTreeMap<String, String>,
    #[serde(default)]
    cell_focus: BTreeMap<String, CellPos>,
    #[serde(default)]
    cell_selected: BTreeMap<String, Vec<CellPos>>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct CodeSpan {
    start: usize,
    end: usize,
}

/// A point inside a block's text, in bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextAnchor {
    pub block_id: String,
    pub offset: usize,
}

/// One cell in a table block. Row 0 is the header.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CellPos {
    pub row: usize,
    pub col: usize,
}

/// Keyboard step between table cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellMove {
    Left,
    Right,
    Up,
    Down,
}

/// How a pasted web address is inserted. The last choice is remembered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasteLinkChoice {
    Mention,
    Bookmark,
    PlainUrl,
    PlainText,
}

impl PasteLinkChoice {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mention => "mention",
            Self::Bookmark => "bookmark",
            Self::PlainUrl => "url",
            Self::PlainText => "text",
        }
    }

    pub fn parse(token: &str) -> Option<Self> {
        match token {
            "mention" => Some(Self::Mention),
            "bookmark" => Some(Self::Bookmark),
            "url" | "plain_url" => Some(Self::PlainUrl),
            "text" | "plain" | "plain_text" => Some(Self::PlainText),
            _ => None,
        }
    }

    pub fn all() -> [Self; 4] {
        [
            Self::Mention,
            Self::Bookmark,
            Self::PlainUrl,
            Self::PlainText,
        ]
    }
}

/// Result of pasting a link with an explicit or remembered choice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PasteLinkOutcome {
    pub choice: PasteLinkChoice,
    pub block_id: String,
    pub rendered: String,
    pub remembered: PasteLinkChoice,
}

/// Canonical body shared by every object that shows one synced block.
#[derive(Clone, Debug, Default)]
pub struct SyncedBlockStore {
    bodies: BTreeMap<String, BlockKind>,
}

impl SyncedBlockStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn kind(&self, sync_id: &str) -> Option<&BlockKind> {
        self.bodies.get(sync_id)
    }
}

/// A find hit. Toggles that contained the query are opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageMatch {
    pub block_id: String,
    pub opened: bool,
}

/// Which face a link card shows besides its title.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkCardFace {
    Description,
    Type,
    Preview,
}

impl LinkCardFace {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Description => "description",
            Self::Type => "type",
            Self::Preview => "preview",
        }
    }

    pub fn parse(token: &str) -> Option<Self> {
        match token {
            "description" => Some(Self::Description),
            "type" => Some(Self::Type),
            "preview" => Some(Self::Preview),
            _ => None,
        }
    }
}

/// Facts the shell already resolved for a link target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkTargetFacts {
    pub description: String,
    pub type_name: String,
    pub preview: String,
}

/// One heading in the table-of-contents rail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TocRailEntry {
    pub block_id: String,
    pub level: u8,
    pub title: String,
    pub inside_collapsed: bool,
}

/// What happens when a web address is opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebAddressOpen {
    pub address: String,
    pub warning: String,
    pub opened: bool,
}

impl BlockTreeStateMachine {
    /// `CVS.BLK.210.101` — words in the open object, including collapsed and nested text.
    pub fn word_count(&self) -> Result<usize, BlockEditorError> {
        let state = self.writing_state()?;
        let mut total = 0;
        for block in self.blocks()? {
            total += count_tree(&block.kind, &block.id, &state);
        }
        Ok(total)
    }

    /// `CVS.BLK.210.307` — move blocks onto another object's block list.
    pub fn move_blocks_to(
        &mut self,
        block_ids: &[&str],
        target: &mut BlockTreeStateMachine,
    ) -> Result<Vec<BlockNode>, BlockEditorError> {
        let blocks = self.blocks()?;
        for id in block_ids {
            if !blocks.iter().any(|block| block.id == *id) {
                return Err(BlockEditorError::MissingBlock {
                    id: (*id).to_string(),
                });
            }
        }
        let moving: Vec<BlockNode> = blocks
            .into_iter()
            .filter(|block| block_ids.iter().any(|id| *id == block.id))
            .collect();
        let mut source_state = self.writing_state()?;
        let mut target_state = target.writing_state()?;
        let mut ids = Vec::new();
        for node in &moving {
            collect_ids(&source_state, &node.id, &mut ids);
        }
        for id in &ids {
            if let Some(children) = source_state.nested.remove(id) {
                target_state.nested.insert(id.clone(), children);
            }
            if source_state.collapsed.remove(id) {
                target_state.collapsed.insert(id.clone());
            }
            if let Some(style) = source_state.styles.remove(id) {
                target_state.styles.insert(id.clone(), style);
            }
            if let Some(sync_id) = source_state.sync_of.remove(id) {
                target_state.sync_of.insert(id.clone(), sync_id);
            }
            if let Some(span) = source_state.inline_code.remove(id) {
                target_state.inline_code.insert(id.clone(), span);
            }
            if let Some(face) = source_state.link_face.remove(id) {
                target_state.link_face.insert(id.clone(), face);
            }
            source_state.selected.retain(|selected| selected != id);
        }
        for node in &moving {
            if !self.delete_block_by_id(&node.id)? {
                return Err(BlockEditorError::MissingBlock {
                    id: node.id.clone(),
                });
            }
            target.append_block(node.clone())?;
        }
        self.save_writing(&source_state)?;
        target.save_writing(&target_state)?;
        Ok(moving)
    }

    /// `CVS.BLK.210.308` — copy text that spans blocks. Line breaks stay between blocks.
    pub fn copy_spanning_text(
        &self,
        start: &TextAnchor,
        end: &TextAnchor,
    ) -> Result<String, BlockEditorError> {
        let (start_index, start_offset, end_index, end_offset) =
            self.normalized_span(start, end)?;
        let blocks = self.blocks()?;
        let mut pieces = Vec::new();
        for (offset, block) in blocks[start_index..=end_index].iter().enumerate() {
            let index = start_index + offset;
            let Some(text) = block.kind.text_content() else {
                continue;
            };
            let from = if index == start_index {
                start_offset
            } else {
                0
            };
            let to = if index == end_index {
                end_offset
            } else {
                text.len()
            };
            pieces.push(slice_text(text, from, to)?);
        }
        Ok(pieces.join("\n"))
    }

    /// `CVS.BLK.210.308` — cut the spanned text. The clipboard keeps the line breaks.
    pub fn cut_spanning_text(
        &mut self,
        start: &TextAnchor,
        end: &TextAnchor,
    ) -> Result<String, BlockEditorError> {
        let copied = self.copy_spanning_text(start, end)?;
        let (start_index, start_offset, end_index, end_offset) =
            self.normalized_span(start, end)?;
        let blocks = self.blocks()?;
        let mut updates = Vec::new();
        let mut deletions = Vec::new();
        for (offset, block) in blocks[start_index..=end_index].iter().enumerate() {
            let index = start_index + offset;
            let Some(text) = block.kind.text_content() else {
                continue;
            };
            let from = if index == start_index {
                start_offset
            } else {
                0
            };
            let to = if index == end_index {
                end_offset
            } else {
                text.len()
            };
            let kept = format!("{}{}", &text[..from], &text[to..]);
            if kept.is_empty() {
                deletions.push(block.id.clone());
            } else if let Some(kind) = block.kind.with_updated_text(kept) {
                updates.push((index, block.id.clone(), kind));
            }
        }
        for (index, id, kind) in updates {
            self.update_block(index, BlockNode::with_id(id, kind))?;
        }
        for id in deletions {
            self.delete_block_by_id(&id)?;
        }
        Ok(copied)
    }

    /// `CVS.BLK.210.308` — quote the spanned text without removing it.
    pub fn quote_spanning_text(
        &mut self,
        start: &TextAnchor,
        end: &TextAnchor,
    ) -> Result<BlockNode, BlockEditorError> {
        let text = self.copy_spanning_text(start, end)?;
        let node = BlockNode::new(BlockKind::Quote { text });
        self.append_block(node.clone())?;
        Ok(node)
    }

    /// `CVS.BLK.210.308` — pasted text stays text, including its line breaks.
    pub fn paste_text_preserving_breaks(
        &mut self,
        text: &str,
    ) -> Result<BlockNode, BlockEditorError> {
        let node = BlockNode::new(BlockKind::Paragraph {
            text: text.to_string(),
        });
        self.append_block(node.clone())?;
        Ok(node)
    }

    /// `CVS.BLK.210.309` — block-select mode is separate from typing.
    pub fn set_block_select_mode(&mut self, enabled: bool) -> Result<(), BlockEditorError> {
        let mut state = self.writing_state()?;
        state.block_select = enabled;
        if !enabled {
            state.selected.clear();
        }
        self.save_writing(&state)
    }

    pub fn block_select_mode(&self) -> Result<bool, BlockEditorError> {
        Ok(self.writing_state()?.block_select)
    }

    pub fn select_blocks(&mut self, block_ids: &[&str]) -> Result<(), BlockEditorError> {
        let blocks = self.blocks()?;
        let mut state = self.writing_state()?;
        if !state.block_select {
            return Err(BlockEditorError::UnsupportedAction {
                action: "block-select".to_string(),
            });
        }
        let mut selected = Vec::new();
        for id in block_ids {
            if !blocks.iter().any(|block| block.id == *id) {
                return Err(BlockEditorError::MissingBlock {
                    id: (*id).to_string(),
                });
            }
            if !selected.iter().any(|saved| saved == *id) {
                selected.push((*id).to_string());
            }
        }
        state.selected = selected;
        self.save_writing(&state)
    }

    pub fn selected_block_ids(&self) -> Result<Vec<String>, BlockEditorError> {
        Ok(self.writing_state()?.selected)
    }

    pub fn style_selected_blocks(&mut self, style: &str) -> Result<(), BlockEditorError> {
        let mut state = self.writing_state()?;
        if !state.block_select || state.selected.is_empty() {
            return Err(BlockEditorError::UnsupportedAction {
                action: "block-select".to_string(),
            });
        }
        for id in state.selected.clone() {
            state.styles.insert(id, style.to_string());
        }
        self.save_writing(&state)
    }

    pub fn block_style(&self, block_id: &str) -> Result<String, BlockEditorError> {
        Ok(self
            .writing_state()?
            .styles
            .get(block_id)
            .cloned()
            .unwrap_or_default())
    }

    /// Move the block selection as one group. `to_index` is the index after removal.
    pub fn move_selected_blocks(&mut self, to_index: usize) -> Result<(), BlockEditorError> {
        let state = self.writing_state()?;
        if !state.block_select || state.selected.is_empty() {
            return Err(BlockEditorError::UnsupportedAction {
                action: "block-select".to_string(),
            });
        }
        let blocks = self.blocks()?;
        let moving: Vec<BlockNode> = blocks
            .into_iter()
            .filter(|block| state.selected.iter().any(|id| id == &block.id))
            .collect();
        for node in &moving {
            self.delete_block_by_id(&node.id)?;
        }
        let insert_at = to_index.min(self.len());
        for (offset, node) in moving.into_iter().enumerate() {
            self.insert_block(insert_at + offset, node)?;
        }
        Ok(())
    }

    /// `CVS.BLK.210.319` — any block can be collapsed.
    pub fn set_block_collapsed(
        &mut self,
        block_id: &str,
        collapsed: bool,
    ) -> Result<(), BlockEditorError> {
        if !self.contains_block(block_id)? {
            return Err(BlockEditorError::MissingBlock {
                id: block_id.to_string(),
            });
        }
        let mut state = self.writing_state()?;
        if collapsed {
            state.collapsed.insert(block_id.to_string());
        } else {
            state.collapsed.remove(block_id);
        }
        self.save_writing(&state)?;
        // Sprint 40: also store collapsed on the body block prop when present.
        self.sync_collapsed_prop(block_id, collapsed)?;
        Ok(())
    }

    pub fn block_is_collapsed(&self, block_id: &str) -> Result<bool, BlockEditorError> {
        if let Some(value) = self.body_collapsed_prop(block_id)? {
            return Ok(value);
        }
        Ok(self.writing_state()?.collapsed.contains(block_id))
    }

    fn body_collapsed_prop(&self, block_id: &str) -> Result<Option<bool>, BlockEditorError> {
        let body = match self.doc.get(automerge::ROOT, crate::tree::BODY_KEY)? {
            Some((Value::Object(automerge::ObjType::Map), id)) => id,
            _ => return Ok(None),
        };
        let blocks = match self.doc.get(&body, "blocks")? {
            Some((Value::Object(automerge::ObjType::Map), id)) => id,
            _ => return Ok(None),
        };
        let map = match self.doc.get(&blocks, block_id)? {
            Some((Value::Object(automerge::ObjType::Map), id)) => id,
            _ => return Ok(None),
        };
        let props = match self.doc.get(&map, "props")? {
            Some((Value::Object(automerge::ObjType::Map), id)) => id,
            _ => return Ok(None),
        };
        Ok(match self.doc.get(&props, "collapsed")? {
            Some((Value::Scalar(s), _)) => match s.as_ref() {
                ScalarValue::Str(smol) => {
                    let parsed: serde_json::Value =
                        serde_json::from_str(smol.as_str()).unwrap_or(serde_json::Value::Null);
                    parsed.as_bool()
                }
                ScalarValue::Boolean(b) => Some(*b),
                _ => None,
            },
            _ => None,
        })
    }

    /// `CVS.BLK.210.320` — code is shown as typed.
    pub fn literal_code_text(&self, block_id: &str) -> Result<String, BlockEditorError> {
        let block = self.block_by_id(block_id)?;
        match block.kind {
            BlockKind::Code { code, .. } => Ok(code),
            _ => Err(BlockEditorError::WrongKind {
                id: block_id.to_string(),
                expected: "code",
            }),
        }
    }

    pub fn mark_inline_code(
        &mut self,
        block_id: &str,
        start: usize,
        end: usize,
    ) -> Result<(), BlockEditorError> {
        let block = self.block_by_id(block_id)?;
        let text = block
            .kind
            .text_content()
            .ok_or(BlockEditorError::WrongKind {
                id: block_id.to_string(),
                expected: "text",
            })?;
        slice_text(text, start, end)?;
        let mut state = self.writing_state()?;
        state
            .inline_code
            .insert(block_id.to_string(), CodeSpan { start, end });
        self.save_writing(&state)
    }

    pub fn inline_code_literal(&self, block_id: &str) -> Result<String, BlockEditorError> {
        let block = self.block_by_id(block_id)?;
        let text = block
            .kind
            .text_content()
            .ok_or(BlockEditorError::WrongKind {
                id: block_id.to_string(),
                expected: "text",
            })?;
        let span = self
            .writing_state()?
            .inline_code
            .get(block_id)
            .copied()
            .ok_or_else(|| BlockEditorError::MissingBlock {
                id: block_id.to_string(),
            })?;
        slice_text(text, span.start, span.end)
    }

    /// `CVS.BLK.170.102` — find matches inside collapsed toggles and opens them.
    pub fn find_on_page(&mut self, query: &str) -> Result<Vec<PageMatch>, BlockEditorError> {
        if query.is_empty() {
            return Ok(Vec::new());
        }
        let blocks = self.blocks()?;
        let mut state = self.writing_state()?;
        let mut hits = Vec::new();
        let mut open_top = Vec::new();
        let mut uncollapse = Vec::new();
        for (index, block) in blocks.iter().enumerate() {
            let nested_hit = state
                .nested
                .get(&block.id)
                .map(|children| tree_has(children, &state, query))
                .unwrap_or(false);
            let self_hit = kind_blob(&block.kind).contains(query);
            if !self_hit && !nested_hit {
                continue;
            }
            if let BlockKind::Toggle { .. } = &block.kind {
                open_top.push(index);
            }
            if state.collapsed.remove(&block.id) {
                uncollapse.push(block.id.clone());
            }
            if let Some(children) = state.nested.get(&block.id).cloned() {
                let mut children = children;
                open_nested(&mut children, &mut state, query, &mut hits, &mut uncollapse);
                state.nested.insert(block.id.clone(), children);
            }
            if self_hit {
                hits.push(PageMatch {
                    block_id: block.id.clone(),
                    opened: matches!(block.kind, BlockKind::Toggle { .. }) || nested_hit,
                });
            }
        }
        for index in open_top {
            let current = self.get_block(index)?;
            if let BlockKind::Toggle { summary, body, .. } = current.kind {
                self.update_block(
                    index,
                    BlockNode::with_id(
                        current.id,
                        BlockKind::Toggle {
                            summary,
                            body,
                            open: true,
                        },
                    ),
                )?;
            }
        }
        self.save_writing(&state)?;
        for id in uncollapse {
            self.sync_collapsed_prop(&id, false)?;
        }
        Ok(hits)
    }

    /// `CVS.BLK.230.205` — a callout or toggle holds nested blocks, including headings.
    pub fn nest_blocks(
        &mut self,
        parent_id: &str,
        children: Vec<BlockNode>,
    ) -> Result<(), BlockEditorError> {
        let parent = self.block_by_id(parent_id)?;
        if !is_container(&parent.kind) {
            return Err(BlockEditorError::WrongKind {
                id: parent_id.to_string(),
                expected: "callout or toggle",
            });
        }
        let mut state = self.writing_state()?;
        state
            .nested
            .entry(parent_id.to_string())
            .or_default()
            .extend(children);
        self.save_writing(&state)
    }

    pub fn nested_blocks(&self, parent_id: &str) -> Result<Vec<BlockNode>, BlockEditorError> {
        Ok(self
            .writing_state()?
            .nested
            .get(parent_id)
            .cloned()
            .unwrap_or_default())
    }

    /// `CVS.BLK.230.206` — paste a link as mention, bookmark, URL, or plain text.
    pub fn apply_paste_link(
        &mut self,
        choice: PasteLinkChoice,
        url: &str,
        mention_label: Option<&str>,
    ) -> Result<PasteLinkOutcome, BlockEditorError> {
        let (kind, rendered) = paste_kind(choice, url, mention_label);
        let node = BlockNode::new(kind);
        let block_id = node.id.clone();
        self.append_block(node)?;
        let mut state = self.writing_state()?;
        state.paste_choice = choice.as_str().to_string();
        self.save_writing(&state)?;
        Ok(PasteLinkOutcome {
            choice,
            block_id,
            rendered,
            remembered: choice,
        })
    }

    pub fn apply_remembered_paste_link(
        &mut self,
        url: &str,
    ) -> Result<PasteLinkOutcome, BlockEditorError> {
        let remembered =
            self.remembered_paste_choice()?
                .ok_or_else(|| BlockEditorError::UnsupportedAction {
                    action: "paste-link".to_string(),
                })?;
        self.apply_paste_link(remembered, url, None)
    }

    pub fn remembered_paste_choice(&self) -> Result<Option<PasteLinkChoice>, BlockEditorError> {
        Ok(PasteLinkChoice::parse(&self.writing_state()?.paste_choice))
    }

    /// `CVS.BLK.230.207` — publish this block as the canonical synced body.
    pub fn publish_synced_block(
        &mut self,
        block_id: &str,
        sync_id: &str,
        store: &mut SyncedBlockStore,
    ) -> Result<(), BlockEditorError> {
        let block = self.block_by_id(block_id)?;
        store.bodies.insert(sync_id.to_string(), block.kind.clone());
        let mut state = self.writing_state()?;
        state
            .sync_of
            .insert(block_id.to_string(), sync_id.to_string());
        self.save_writing(&state)
    }

    pub fn insert_synced_block(
        &mut self,
        sync_id: &str,
        store: &SyncedBlockStore,
    ) -> Result<BlockNode, BlockEditorError> {
        let kind =
            store
                .bodies
                .get(sync_id)
                .cloned()
                .ok_or_else(|| BlockEditorError::MissingBlock {
                    id: sync_id.to_string(),
                })?;
        let node = BlockNode::new(kind);
        self.append_block(node.clone())?;
        let mut state = self.writing_state()?;
        state.sync_of.insert(node.id.clone(), sync_id.to_string());
        self.save_writing(&state)?;
        Ok(node)
    }

    pub fn edit_synced_block(
        &mut self,
        block_id: &str,
        text: &str,
        store: &mut SyncedBlockStore,
    ) -> Result<(), BlockEditorError> {
        let state = self.writing_state()?;
        let sync_id =
            state
                .sync_of
                .get(block_id)
                .cloned()
                .ok_or_else(|| BlockEditorError::MissingBlock {
                    id: block_id.to_string(),
                })?;
        let current =
            store
                .bodies
                .get(&sync_id)
                .cloned()
                .ok_or_else(|| BlockEditorError::MissingBlock {
                    id: sync_id.clone(),
                })?;
        let updated =
            current
                .with_updated_text(text.to_string())
                .ok_or(BlockEditorError::WrongKind {
                    id: block_id.to_string(),
                    expected: "text",
                })?;
        store.bodies.insert(sync_id, updated.clone());
        let index = self.index_of(block_id)?;
        self.update_block(index, BlockNode::with_id(block_id, updated))?;
        Ok(())
    }

    pub fn refresh_synced_blocks(
        &mut self,
        store: &SyncedBlockStore,
    ) -> Result<(), BlockEditorError> {
        let state = self.writing_state()?;
        let blocks = self.blocks()?;
        for block in blocks {
            let Some(sync_id) = state.sync_of.get(&block.id) else {
                continue;
            };
            let Some(kind) = store.bodies.get(sync_id) else {
                continue;
            };
            let index = self.index_of(&block.id)?;
            self.update_block(index, BlockNode::with_id(block.id, kind.clone()))?;
        }
        Ok(())
    }

    pub fn sync_id_of(&self, block_id: &str) -> Result<Option<String>, BlockEditorError> {
        Ok(self.writing_state()?.sync_of.get(block_id).cloned())
    }

    /// `CVS.BLK.230.208` — select several table cells.
    pub fn select_table_cells(
        &mut self,
        block_id: &str,
        cells: &[CellPos],
    ) -> Result<(), BlockEditorError> {
        let grid = self.table_grid(block_id)?;
        for cell in cells {
            cell_text(&grid, *cell)?;
        }
        let mut state = self.writing_state()?;
        state
            .cell_selected
            .insert(block_id.to_string(), cells.to_vec());
        if let Some(first) = cells.first() {
            state.cell_focus.insert(block_id.to_string(), *first);
        }
        self.save_writing(&state)
    }

    pub fn copy_selected_cells(&self, block_id: &str) -> Result<String, BlockEditorError> {
        let grid = self.table_grid(block_id)?;
        let mut cells = self
            .writing_state()?
            .cell_selected
            .get(block_id)
            .cloned()
            .unwrap_or_default();
        if cells.is_empty() {
            return Err(BlockEditorError::UnsupportedAction {
                action: "table-cells".to_string(),
            });
        }
        cells.sort();
        let mut lines = Vec::new();
        let mut line = Vec::new();
        let mut row = None;
        for cell in cells {
            if row != Some(cell.row) {
                if row.is_some() {
                    lines.push(line.join("\t"));
                    line.clear();
                }
                row = Some(cell.row);
            }
            line.push(cell_text(&grid, cell)?.to_string());
        }
        if row.is_some() {
            lines.push(line.join("\t"));
        }
        Ok(lines.join("\n"))
    }

    pub fn clear_selected_cells(&mut self, block_id: &str) -> Result<(), BlockEditorError> {
        let cells = self.selected_cells(block_id)?;
        self.map_selected_cells(block_id, &cells, |text| text.clear())
    }

    pub fn color_selected_cells(
        &mut self,
        block_id: &str,
        color: &str,
    ) -> Result<(), BlockEditorError> {
        let cells = self.selected_cells(block_id)?;
        let mut state = self.writing_state()?;
        for cell in cells {
            state
                .cell_color
                .insert(color_key(block_id, cell), color.to_string());
        }
        self.save_writing(&state)
    }

    pub fn cell_color(&self, block_id: &str, cell: CellPos) -> Result<String, BlockEditorError> {
        Ok(self
            .writing_state()?
            .cell_color
            .get(&color_key(block_id, cell))
            .cloned()
            .unwrap_or_default())
    }

    pub fn table_cell_text(
        &self,
        block_id: &str,
        cell: CellPos,
    ) -> Result<String, BlockEditorError> {
        let grid = self.table_grid(block_id)?;
        Ok(cell_text(&grid, cell)?.to_string())
    }

    /// Move the focused cell. The focus starts at the header origin.
    pub fn move_table_focus(
        &mut self,
        block_id: &str,
        movement: CellMove,
    ) -> Result<CellPos, BlockEditorError> {
        let grid = self.table_grid(block_id)?;
        let current = self
            .writing_state()?
            .cell_focus
            .get(block_id)
            .copied()
            .unwrap_or(CellPos { row: 0, col: 0 });
        let next = step_cell(&grid, current, movement);
        let mut state = self.writing_state()?;
        state.cell_focus.insert(block_id.to_string(), next);
        self.save_writing(&state)?;
        Ok(next)
    }

    /// `CVS.BLK.230.209` — a link card shows the description, the type, or a short preview.
    pub fn show_link_card(
        &mut self,
        block_id: &str,
        face: LinkCardFace,
        facts: &LinkTargetFacts,
    ) -> Result<String, BlockEditorError> {
        let block = self.block_by_id(block_id)?;
        if !matches!(block.kind, BlockKind::LinkCard { .. }) {
            return Err(BlockEditorError::WrongKind {
                id: block_id.to_string(),
                expected: "link card",
            });
        }
        let shown = link_face_text(face, facts);
        let mut state = self.writing_state()?;
        state
            .link_face
            .insert(block_id.to_string(), face.as_str().to_string());
        self.save_writing(&state)?;
        Ok(shown)
    }

    /// `CVS.BLK.230.101` — inline math inside a link title.
    pub fn link_title_math(&self, block_id: &str) -> Result<String, BlockEditorError> {
        let block = self.block_by_id(block_id)?;
        match &block.kind {
            BlockKind::LinkCard { title, .. } => Ok(rendered_link_title(title)),
            _ => Err(BlockEditorError::WrongKind {
                id: block_id.to_string(),
                expected: "link card",
            }),
        }
    }

    /// `CVS.BLK.230.101` and `CVS.BLK.010.101` — headings for the rail beside the page.
    pub fn table_of_contents_rail(&self) -> Result<Vec<TocRailEntry>, BlockEditorError> {
        let state = self.writing_state()?;
        let mut entries = Vec::new();
        collect_toc(&self.blocks()?, &state, false, &mut entries);
        Ok(entries)
    }

    /// Jump to a heading, opening collapsed sections along the way.
    pub fn jump_toc_rail(&mut self, block_id: &str) -> Result<TocRailEntry, BlockEditorError> {
        let state = self.writing_state()?;
        let blocks = self.blocks()?;
        let mut path = Vec::new();
        let Some((level, title)) = locate_heading(&blocks, &state, block_id, &mut path) else {
            return Err(BlockEditorError::MissingBlock {
                id: block_id.to_string(),
            });
        };
        let mut state = state;
        let mut uncollapse = Vec::new();
        for id in &path {
            if state.collapsed.remove(id) {
                uncollapse.push(id.clone());
            }
            if let Some(index) = blocks.iter().position(|block| block.id == *id) {
                if let BlockKind::Toggle { summary, body, .. } = &blocks[index].kind {
                    self.update_block(
                        index,
                        BlockNode::with_id(
                            id.clone(),
                            BlockKind::Toggle {
                                summary: summary.clone(),
                                body: body.clone(),
                                open: true,
                            },
                        ),
                    )?;
                }
            }
            open_nested_toggle(&mut state, id);
        }
        self.save_writing(&state)?;
        for id in uncollapse {
            self.sync_collapsed_prop(&id, false)?;
        }
        Ok(TocRailEntry {
            block_id: block_id.to_string(),
            level,
            title: render_inline_math(&title),
            inside_collapsed: false,
        })
    }

    pub fn block_by_id(&self, block_id: &str) -> Result<BlockNode, BlockEditorError> {
        self.blocks()?
            .into_iter()
            .find(|block| block.id == block_id)
            .ok_or_else(|| BlockEditorError::MissingBlock {
                id: block_id.to_string(),
            })
    }

    fn index_of(&self, block_id: &str) -> Result<usize, BlockEditorError> {
        self.blocks()?
            .iter()
            .position(|block| block.id == block_id)
            .ok_or_else(|| BlockEditorError::MissingBlock {
                id: block_id.to_string(),
            })
    }

    fn contains_block(&self, block_id: &str) -> Result<bool, BlockEditorError> {
        if self.blocks()?.iter().any(|block| block.id == block_id) {
            return Ok(true);
        }
        let state = self.writing_state()?;
        Ok(state
            .nested
            .values()
            .any(|children| tree_contains_id(children, &state, block_id)))
    }

    fn normalized_span(
        &self,
        start: &TextAnchor,
        end: &TextAnchor,
    ) -> Result<(usize, usize, usize, usize), BlockEditorError> {
        let (start_index, start_offset, _) = self.locate_text(start)?;
        let (end_index, end_offset, _) = self.locate_text(end)?;
        if start_index < end_index || (start_index == end_index && start_offset <= end_offset) {
            Ok((start_index, start_offset, end_index, end_offset))
        } else {
            Ok((end_index, end_offset, start_index, start_offset))
        }
    }

    fn locate_text(&self, anchor: &TextAnchor) -> Result<(usize, usize, String), BlockEditorError> {
        let blocks = self.blocks()?;
        let index = blocks
            .iter()
            .position(|block| block.id == anchor.block_id)
            .ok_or_else(|| BlockEditorError::MissingBlock {
                id: anchor.block_id.clone(),
            })?;
        let text = blocks[index]
            .kind
            .text_content()
            .ok_or(BlockEditorError::NonTextBlock { index })?
            .to_string();
        if anchor.offset > text.len() || !text.is_char_boundary(anchor.offset) {
            return Err(BlockEditorError::InvalidCursorOffset {
                offset: anchor.offset,
                len: text.len(),
            });
        }
        Ok((index, anchor.offset, text))
    }

    fn table_grid(&self, block_id: &str) -> Result<Vec<Vec<String>>, BlockEditorError> {
        let block = self.block_by_id(block_id)?;
        match block.kind {
            BlockKind::Table { headers, rows } => {
                let mut grid = vec![headers];
                grid.extend(rows);
                Ok(grid)
            }
            _ => Err(BlockEditorError::WrongKind {
                id: block_id.to_string(),
                expected: "table",
            }),
        }
    }

    fn selected_cells(&self, block_id: &str) -> Result<Vec<CellPos>, BlockEditorError> {
        let cells = self
            .writing_state()?
            .cell_selected
            .get(block_id)
            .cloned()
            .unwrap_or_default();
        if cells.is_empty() {
            return Err(BlockEditorError::UnsupportedAction {
                action: "table-cells".to_string(),
            });
        }
        Ok(cells)
    }

    fn map_selected_cells(
        &mut self,
        block_id: &str,
        cells: &[CellPos],
        mutate: impl Fn(&mut String),
    ) -> Result<(), BlockEditorError> {
        let mut grid = self.table_grid(block_id)?;
        for cell in cells {
            let text = grid
                .get_mut(cell.row)
                .and_then(|row| row.get_mut(cell.col))
                .ok_or(BlockEditorError::TableCellOutOfBounds {
                    row: cell.row,
                    col: cell.col,
                })?;
            mutate(text);
        }
        let headers = grid.first().cloned().unwrap_or_default();
        let rows = grid.into_iter().skip(1).collect();
        let index = self.index_of(block_id)?;
        self.update_block(
            index,
            BlockNode::with_id(block_id, BlockKind::Table { headers, rows }),
        )?;
        Ok(())
    }

    fn writing_state(&self) -> Result<WritingState, BlockEditorError> {
        let raw = match self.doc.get(automerge::ROOT, WRITING_KEY)? {
            Some((Value::Scalar(value), _)) => match value.as_ref() {
                ScalarValue::Str(text) => text.to_string(),
                _ => String::new(),
            },
            _ => String::new(),
        };
        if raw.is_empty() {
            return Ok(WritingState::default());
        }
        Ok(serde_json::from_str(&raw).unwrap_or_default())
    }

    fn save_writing(&mut self, state: &WritingState) -> Result<(), BlockEditorError> {
        let raw = serde_json::to_string(state).expect("writing state serializes");
        self.doc.put(automerge::ROOT, WRITING_KEY, raw.as_str())?;
        Ok(())
    }
}

/// `CVS.BLK.230.101` — render `$...$` inline math without a TeX package.
pub fn render_inline_math(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] != '$' {
            out.push(chars[index]);
            index += 1;
            continue;
        }
        let close = chars[index + 1..]
            .iter()
            .position(|ch| *ch == '$')
            .map(|offset| index + 1 + offset);
        let Some(close) = close else {
            out.push('$');
            index += 1;
            continue;
        };
        let inner: String = chars[index + 1..close].iter().collect();
        out.push_str(&render_math_inner(&inner));
        index = close + 1;
    }
    out
}

/// `CVS.BLK.230.401` — opening a web address warns when it looks unsafe.
pub fn open_web_address(address: &str) -> WebAddressOpen {
    let address = address.trim().to_string();
    let warning = unsafe_reason(&address);
    WebAddressOpen {
        opened: warning.is_empty(),
        warning,
        address,
    }
}

/// The warning stays, and the address opens after the person confirms it.
pub fn confirm_unsafe_address(address: &str) -> WebAddressOpen {
    let mut open = open_web_address(address);
    if !open.warning.is_empty() {
        open.opened = true;
    }
    open
}

pub fn rendered_link_title(title: &str) -> String {
    render_inline_math(title)
}

fn paste_kind(
    choice: PasteLinkChoice,
    url: &str,
    mention_label: Option<&str>,
) -> (BlockKind, String) {
    match choice {
        PasteLinkChoice::Mention => {
            let label = mention_label.unwrap_or(url);
            let text = format!("@{label}");
            let kind = BlockKind::MentionText {
                mentions: vec![TextMention {
                    target_id: format!("url:{url}"),
                    kind: MentionKind::Object,
                    label: label.to_string(),
                    start: 0,
                    end: text.len(),
                }],
                text: text.clone(),
            };
            (kind, format!("mention:{text}"))
        }
        PasteLinkChoice::Bookmark => (
            BlockKind::Paragraph {
                text: url.to_string(),
            },
            format!("bookmark:{url}"),
        ),
        PasteLinkChoice::PlainUrl => (
            BlockKind::Paragraph {
                text: url.to_string(),
            },
            format!("url:{url}"),
        ),
        PasteLinkChoice::PlainText => (
            BlockKind::Paragraph {
                text: url.to_string(),
            },
            format!("text:{url}"),
        ),
    }
}

fn link_face_text(face: LinkCardFace, facts: &LinkTargetFacts) -> String {
    match face {
        LinkCardFace::Description => facts.description.clone(),
        LinkCardFace::Type => facts.type_name.clone(),
        LinkCardFace::Preview => short_preview(&facts.preview),
    }
}

fn short_preview(text: &str) -> String {
    let mut chars = text.chars();
    let head: String = chars.by_ref().take(80).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

fn unsafe_reason(address: &str) -> String {
    if address.is_empty() {
        return "empty".to_string();
    }
    if address
        .chars()
        .any(|ch| ch.is_whitespace() || ch.is_control())
    {
        return "malformed".to_string();
    }
    let Some((scheme, rest)) = address.split_once(':') else {
        return "malformed".to_string();
    };
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return "scheme".to_string();
    }
    let Some(after) = rest.strip_prefix("//") else {
        return "malformed".to_string();
    };
    if after.contains('\\') {
        return "malformed".to_string();
    }
    let authority = after.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() {
        return "malformed".to_string();
    }
    if authority.contains('@') {
        return "credentials".to_string();
    }
    if authority.starts_with('[') {
        return "address".to_string();
    }
    let host = authority.split(':').next().unwrap_or("");
    if host.is_empty() {
        return "malformed".to_string();
    }
    if is_ipv4(host) {
        return "address".to_string();
    }
    let lower = host.to_ascii_lowercase();
    if lower.split('.').any(|label| label.starts_with("xn--")) {
        return "punycode".to_string();
    }
    if scheme == "http" {
        return "unencrypted".to_string();
    }
    if !lower.contains('.') {
        return "address".to_string();
    }
    String::new()
}

fn is_ipv4(host: &str) -> bool {
    let parts: Vec<&str> = host.split('.').collect();
    if parts.len() != 4 {
        return false;
    }
    parts.iter().all(|part| {
        !part.is_empty()
            && part.len() <= 3
            && part.chars().all(|ch| ch.is_ascii_digit())
            && part
                .parse::<u16>()
                .map(|value| value <= 255)
                .unwrap_or(false)
    })
}

fn render_math_inner(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '\\' {
            let rest: String = chars[index + 1..].iter().collect();
            if let Some((symbol, len)) = math_command(&rest) {
                out.push_str(symbol);
                index += 1 + len;
                continue;
            }
        }
        if chars[index] == '^' {
            if chars.get(index + 1) == Some(&'{') {
                if let Some(end) = chars[index + 2..].iter().position(|ch| *ch == '}') {
                    let body: String = chars[index + 2..index + 2 + end].iter().collect();
                    out.push_str(&superscript_run(&body));
                    index += 3 + end;
                    continue;
                }
            } else if let Some(digit) = chars.get(index + 1).copied() {
                if let Some(symbol) = superscript_digit(digit) {
                    out.push(symbol);
                    index += 2;
                    continue;
                }
            }
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

fn math_command(rest: &str) -> Option<(&'static str, usize)> {
    const COMMANDS: &[(&str, &str)] = &[
        ("alpha", "α"),
        ("beta", "β"),
        ("gamma", "γ"),
        ("pi", "π"),
        ("times", "×"),
        ("cdot", "·"),
        ("leq", "≤"),
        ("geq", "≥"),
        ("neq", "≠"),
        ("infty", "∞"),
        ("pm", "±"),
    ];
    for (name, symbol) in COMMANDS {
        if rest.starts_with(name) {
            return Some((symbol, name.len()));
        }
    }
    None
}

fn superscript_run(input: &str) -> String {
    input
        .chars()
        .map(|ch| superscript_digit(ch).unwrap_or(ch))
        .collect()
}

fn superscript_digit(ch: char) -> Option<char> {
    Some(match ch {
        '0' => '⁰',
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        '4' => '⁴',
        '5' => '⁵',
        '6' => '⁶',
        '7' => '⁷',
        '8' => '⁸',
        '9' => '⁹',
        _ => return None,
    })
}

fn kind_blob(kind: &BlockKind) -> String {
    match kind {
        BlockKind::Heading { text, .. }
        | BlockKind::Paragraph { text }
        | BlockKind::BulletedItem { text }
        | BlockKind::NumberedItem { text }
        | BlockKind::Quote { text }
        | BlockKind::Callout { text, .. }
        | BlockKind::MentionText { text, .. } => text.clone(),
        BlockKind::Code { code, .. } => code.clone(),
        BlockKind::TaskItem { text, .. } => text.clone(),
        BlockKind::Toggle { summary, body, .. } => format!("{summary}\n{body}"),
        BlockKind::LinkCard { title, .. } => title.clone(),
        BlockKind::InlineProperty { label, value, .. } => format!("{label} {value}"),
        BlockKind::Columns { left, right } => format!("{left} {right}"),
        BlockKind::MediaAttachment { caption, .. } => caption.clone(),
        BlockKind::Table { headers, rows } => {
            let mut parts = headers.clone();
            for row in rows {
                parts.extend(row.clone());
            }
            parts.join(" ")
        }
        BlockKind::ObjectEmbed { .. }
        | BlockKind::Divider { .. }
        | BlockKind::TableOfContents { .. } => String::new(),
    }
}

fn count_tree(kind: &BlockKind, id: &str, state: &WritingState) -> usize {
    let mut total = kind_blob(kind).split_whitespace().count();
    if let Some(children) = state.nested.get(id) {
        for child in children {
            total += count_tree(&child.kind, &child.id, state);
        }
    }
    total
}

fn is_container(kind: &BlockKind) -> bool {
    matches!(kind, BlockKind::Callout { .. } | BlockKind::Toggle { .. })
}

fn slice_text(text: &str, start: usize, end: usize) -> Result<String, BlockEditorError> {
    if start > end
        || end > text.len()
        || !text.is_char_boundary(start)
        || !text.is_char_boundary(end)
    {
        return Err(BlockEditorError::InvalidCursorOffset {
            offset: start,
            len: text.len(),
        });
    }
    Ok(text[start..end].to_string())
}

fn collect_ids(state: &WritingState, id: &str, out: &mut Vec<String>) {
    if out.iter().any(|seen| seen == id) {
        return;
    }
    out.push(id.to_string());
    if let Some(children) = state.nested.get(id) {
        for child in children {
            collect_ids(state, &child.id, out);
        }
    }
}

fn tree_contains_id(children: &[BlockNode], state: &WritingState, id: &str) -> bool {
    children.iter().any(|child| {
        child.id == id
            || state
                .nested
                .get(&child.id)
                .map(|grand| tree_contains_id(grand, state, id))
                .unwrap_or(false)
    })
}

fn tree_has(children: &[BlockNode], state: &WritingState, query: &str) -> bool {
    children.iter().any(|child| {
        kind_blob(&child.kind).contains(query)
            || state
                .nested
                .get(&child.id)
                .map(|grand| tree_has(grand, state, query))
                .unwrap_or(false)
    })
}

fn open_nested(
    children: &mut [BlockNode],
    state: &mut WritingState,
    query: &str,
    hits: &mut Vec<PageMatch>,
    uncollapse: &mut Vec<String>,
) {
    for child in children.iter_mut() {
        let self_hit = kind_blob(&child.kind).contains(query);
        let nested_hit = state
            .nested
            .get(&child.id)
            .map(|grand| tree_has(grand, state, query))
            .unwrap_or(false);
        if self_hit || nested_hit {
            if let BlockKind::Toggle { open, .. } = &mut child.kind {
                *open = true;
            }
            if state.collapsed.remove(&child.id) {
                uncollapse.push(child.id.clone());
            }
        }
        if self_hit {
            hits.push(PageMatch {
                block_id: child.id.clone(),
                opened: true,
            });
        }
        if let Some(mut grand) = state.nested.get(&child.id).cloned() {
            open_nested(&mut grand, state, query, hits, uncollapse);
            state.nested.insert(child.id.clone(), grand);
        }
    }
}

fn open_nested_toggle(state: &mut WritingState, id: &str) {
    for children in state.nested.values_mut() {
        for child in children.iter_mut() {
            if child.id == *id {
                if let BlockKind::Toggle { open, .. } = &mut child.kind {
                    *open = true;
                }
            }
        }
    }
}

fn collect_toc(
    blocks: &[BlockNode],
    state: &WritingState,
    section_collapsed: bool,
    out: &mut Vec<TocRailEntry>,
) {
    for block in blocks {
        let here = section_collapsed || state.collapsed.contains(&block.id);
        if let BlockKind::Heading { level, text } = &block.kind {
            out.push(TocRailEntry {
                block_id: block.id.clone(),
                level: *level,
                title: render_inline_math(text),
                inside_collapsed: here,
            });
        }
        let child_section = match &block.kind {
            BlockKind::Toggle { open, .. } => here || !*open,
            _ => here,
        };
        if let Some(children) = state.nested.get(&block.id) {
            collect_toc(children, state, child_section, out);
        }
    }
}

fn locate_heading(
    blocks: &[BlockNode],
    state: &WritingState,
    target: &str,
    path: &mut Vec<String>,
) -> Option<(u8, String)> {
    for block in blocks {
        path.push(block.id.clone());
        if block.id == target {
            if let BlockKind::Heading { level, text } = &block.kind {
                return Some((*level, text.clone()));
            }
            path.pop();
            continue;
        }
        if let Some(children) = state.nested.get(&block.id) {
            if let Some(found) = locate_heading(children, state, target, path) {
                return Some(found);
            }
        }
        path.pop();
    }
    None
}

fn cell_text(grid: &[Vec<String>], cell: CellPos) -> Result<&str, BlockEditorError> {
    grid.get(cell.row)
        .and_then(|row| row.get(cell.col))
        .map(String::as_str)
        .ok_or(BlockEditorError::TableCellOutOfBounds {
            row: cell.row,
            col: cell.col,
        })
}

fn step_cell(grid: &[Vec<String>], current: CellPos, movement: CellMove) -> CellPos {
    let rows = grid.len();
    let cols = grid.get(current.row).map(Vec::len).unwrap_or(0);
    let next = match movement {
        CellMove::Left => CellPos {
            row: current.row,
            col: current.col.saturating_sub(1),
        },
        CellMove::Right => CellPos {
            row: current.row,
            col: current.col.saturating_add(1),
        },
        CellMove::Up => CellPos {
            row: current.row.saturating_sub(1),
            col: current.col,
        },
        CellMove::Down => CellPos {
            row: current.row.saturating_add(1),
            col: current.col,
        },
    };
    if next.row >= rows {
        return current;
    }
    let width = grid.get(next.row).map(Vec::len).unwrap_or(0);
    if next.col >= width || (movement == CellMove::Right && next.col >= cols) {
        return current;
    }
    next
}

fn color_key(block_id: &str, cell: CellPos) -> String {
    format!("{block_id}/{}/{}", cell.row, cell.col)
}
