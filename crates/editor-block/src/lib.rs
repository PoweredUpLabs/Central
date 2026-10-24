mod bookmark;
mod chrome;
mod media_object;

pub use bookmark::{
    fetch_bookmark_preview, parse_bookmark_html, BookmarkError, BookmarkPreview,
    CENTRAL_BOOKMARK_DESCRIPTION, CENTRAL_BOOKMARK_FIXTURE_URL, CENTRAL_BOOKMARK_IMAGE,
    CENTRAL_BOOKMARK_TITLE,
};
pub use chrome::{collection_titles, ChromeReadout, ChromeWorkspace};
pub use media_object::{
    central_media_objects, media_action_label, media_body, presentation_summary,
    toggle_media_presentation, MediaObjectKind, MediaObjectView, MediaPresentation,
};

use automerge::{transaction::Transactable, AutoCommit, ObjId, ObjType, ReadDoc, ScalarValue, Value};
use db_core::types::{Blake3Hash, ObjectId};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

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
}

impl BlockKind {
    pub fn text_content(&self) -> Option<&str> {
        match self {
            Self::Heading { text, .. } => Some(text.as_str()),
            Self::Paragraph { text } => Some(text.as_str()),
            Self::Code { code, .. } => Some(code.as_str()),
            Self::TaskItem { text, .. } => Some(text.as_str()),
            Self::ObjectEmbed { .. } | Self::MediaAttachment { .. } => None,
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
            Self::ObjectEmbed { .. } | Self::MediaAttachment { .. } => None,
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
            Self::ObjectEmbed { .. } | Self::MediaAttachment { .. } => None,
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
        Ok(Self {
            doc,
            blocks_list_id,
            mutation_count: 0,
        })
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
        self.update_block(index - 1, merged_node.clone())?;
        self.doc.delete(&self.blocks_list_id, index)?;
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
        let map_id = self
            .doc
            .insert_object(&self.blocks_list_id, to_index, ObjType::Map)?;
        self.write_block_to_map(&map_id, &node)?;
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
            self.mutation_count += 1;
            return Ok(true);
        }
        Ok(false)
    }

    /// Updates a block's text and converts its `BlockKind` if the text begins with a slash command
    /// (`/h1`, `/h2`, `/todo`, `/code`, `/embed`, `/text`).
    pub fn update_block_text_or_slash(
        &mut self,
        block_id: &str,
        raw_text: &str,
    ) -> Result<Option<BlockNode>, BlockEditorError> {
        let current_blocks = self.blocks()?;
        let Some(idx) = current_blocks.iter().position(|b| b.id == block_id) else {
            return Ok(None);
        };
        let existing = &current_blocks[idx];
        let trimmed = raw_text.trim_start();

        let new_kind = if let Some(rest) = trimmed.strip_prefix("/h1") {
            BlockKind::Heading {
                level: 1,
                text: rest.trim_start().to_string(),
            }
        } else if let Some(rest) = trimmed.strip_prefix("/h2") {
            BlockKind::Heading {
                level: 2,
                text: rest.trim_start().to_string(),
            }
        } else if let Some(rest) = trimmed.strip_prefix("/todo") {
            BlockKind::TaskItem {
                text: rest.trim_start().to_string(),
                checked: false,
            }
        } else if let Some(rest) = trimmed.strip_prefix("/code") {
            BlockKind::Code {
                language: "rust".to_string(),
                code: rest.trim_start().to_string(),
            }
        } else if let Some(rest) = trimmed.strip_prefix("/embed") {
            let target = rest.trim();
            BlockKind::ObjectEmbed {
                target_object_id: if target.is_empty() {
                    "linked-object".to_string()
                } else {
                    target.to_string()
                },
                display_mode: "card".to_string(),
            }
        } else if let Some(rest) = trimmed.strip_prefix("/text") {
            BlockKind::Paragraph {
                text: rest.trim_start().to_string(),
            }
        } else {
            match &existing.kind {
                BlockKind::Heading { level, .. } => BlockKind::Heading {
                    level: *level,
                    text: raw_text.to_string(),
                },
                BlockKind::Paragraph { .. } => BlockKind::Paragraph {
                    text: raw_text.to_string(),
                },
                BlockKind::Code { language, .. } => BlockKind::Code {
                    language: language.clone(),
                    code: raw_text.to_string(),
                },
                BlockKind::TaskItem { checked, .. } => BlockKind::TaskItem {
                    text: raw_text.to_string(),
                    checked: *checked,
                },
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
            }
        };

        let updated = BlockNode::with_id(existing.id.clone(), new_kind);
        self.update_block(idx, updated.clone())?;
        Ok(Some(updated))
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
        self.doc.put(map_id, "kind_json", serialized_kind.as_str())?;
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
}
