//! Tree-shaped block document under Automerge root key `body`.

use std::collections::BTreeMap;
use std::ops::Range;

use automerge::marks::{ExpandMark, Mark};
use automerge::transaction::Transactable;
use automerge::{AutoCommit, ObjId, ObjType, ReadDoc, ScalarValue, Value};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::ops::{BlockOp, BlockSnapshot};
use crate::text::{find_in_text, minimal_splice, word_count_of};

pub const ROOT_BLOCK_ID: &str = "root";
pub const BODY_KEY: &str = "body";
pub const BLOCKS_KEY: &str = "blocks";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct BlockId(pub String);

impl BlockId {
    pub fn new_id() -> Self {
        Self(Uuid::new_v4().to_string())
    }

    pub fn root() -> Self {
        Self(ROOT_BLOCK_ID.to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for BlockId {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

impl From<String> for BlockId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl std::fmt::Display for BlockId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockKindV2 {
    Paragraph,
    Heading1,
    Heading2,
    Heading3,
    Quote,
    Callout,
    Code,
    Toggle,
    Bulleted,
    Numbered,
    Checkbox,
    Divider,
    Toc,
    Table,
    TableRow,
    TableCell,
    Columns,
    Column,
    Link,
    Property,
    Media,
    Bookmark,
    InlineView,
    Embed,
}

impl BlockKindV2 {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Paragraph => "paragraph",
            Self::Heading1 => "heading1",
            Self::Heading2 => "heading2",
            Self::Heading3 => "heading3",
            Self::Quote => "quote",
            Self::Callout => "callout",
            Self::Code => "code",
            Self::Toggle => "toggle",
            Self::Bulleted => "bulleted",
            Self::Numbered => "numbered",
            Self::Checkbox => "checkbox",
            Self::Divider => "divider",
            Self::Toc => "toc",
            Self::Table => "table",
            Self::TableRow => "table_row",
            Self::TableCell => "table_cell",
            Self::Columns => "columns",
            Self::Column => "column",
            Self::Link => "link",
            Self::Property => "property",
            Self::Media => "media",
            Self::Bookmark => "bookmark",
            Self::InlineView => "inline_view",
            Self::Embed => "embed",
        }
    }

    pub fn parse(token: &str) -> Option<Self> {
        Some(match token {
            "paragraph" => Self::Paragraph,
            "heading1" => Self::Heading1,
            "heading2" => Self::Heading2,
            "heading3" => Self::Heading3,
            "quote" => Self::Quote,
            "callout" => Self::Callout,
            "code" => Self::Code,
            "toggle" => Self::Toggle,
            "bulleted" => Self::Bulleted,
            "numbered" => Self::Numbered,
            "checkbox" => Self::Checkbox,
            "divider" => Self::Divider,
            "toc" => Self::Toc,
            "table" => Self::Table,
            "table_row" => Self::TableRow,
            "table_cell" => Self::TableCell,
            "columns" => Self::Columns,
            "column" => Self::Column,
            "link" => Self::Link,
            "property" => Self::Property,
            "media" => Self::Media,
            "bookmark" => Self::Bookmark,
            "inline_view" => Self::InlineView,
            "embed" => Self::Embed,
            _ => return None,
        })
    }

    pub fn is_heading(self) -> bool {
        matches!(self, Self::Heading1 | Self::Heading2 | Self::Heading3)
    }

    pub fn is_container(self) -> bool {
        matches!(
            self,
            Self::Toggle
                | Self::Callout
                | Self::Columns
                | Self::Column
                | Self::Table
                | Self::TableRow
                | Self::TableCell
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkSpan {
    pub start: usize,
    pub end: usize,
    pub name: String,
    pub value: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockView {
    pub id: BlockId,
    pub kind: BlockKindV2,
    pub text: String,
    pub marks: Vec<MarkSpan>,
    pub props: BTreeMap<String, serde_json::Value>,
    pub children: Vec<BlockId>,
    pub depth: usize,
}

#[derive(Debug, Error)]
pub enum BlockError {
    #[error("automerge error: {0}")]
    Automerge(#[from] automerge::AutomergeError),
    #[error("missing body")]
    MissingBody,
    #[error("unknown block {0}")]
    MissingBlock(String),
    #[error("cannot move block into its own subtree")]
    CycleMove,
    #[error("invalid text range")]
    InvalidRange,
    #[error("cannot merge: no previous sibling")]
    NoPreviousSibling,
    #[error("cannot indent: no previous sibling")]
    CannotIndent,
    #[error("cannot outdent: already at root")]
    CannotOutdent,
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Tree document API wrapping an Automerge `AutoCommit` under `body`.
pub struct BlockDoc<'a> {
    pub(crate) doc: &'a mut AutoCommit,
}

impl<'a> BlockDoc<'a> {
    pub fn new(doc: &'a mut AutoCommit) -> Self {
        Self { doc }
    }

    /// Ensure `body.blocks.root` exists. Returns whether body was created.
    pub fn ensure_body(&mut self) -> Result<bool, BlockError> {
        if self.body_obj()?.is_some() {
            return Ok(false);
        }
        let body = self
            .doc
            .put_object(automerge::ROOT, BODY_KEY, ObjType::Map)?;
        let blocks = self.doc.put_object(&body, BLOCKS_KEY, ObjType::Map)?;
        self.create_block_map(&blocks, &BlockId::root(), BlockKindV2::Paragraph, "")?;
        self.commit();
        Ok(true)
    }

    pub fn has_body(&self) -> Result<bool, BlockError> {
        Ok(self.body_obj()?.is_some())
    }

    pub fn outline(&self) -> Result<Vec<BlockView>, BlockError> {
        let blocks = self.blocks_obj()?.ok_or(BlockError::MissingBody)?;
        let mut out = Vec::new();
        self.walk_outline(&blocks, &BlockId::root(), 0, &mut out)?;
        // Drop the synthetic root from the visible outline.
        Ok(out
            .into_iter()
            .filter(|view| view.id.as_str() != ROOT_BLOCK_ID)
            .collect())
    }

    pub fn headings(&self) -> Result<Vec<BlockView>, BlockError> {
        Ok(self
            .outline()?
            .into_iter()
            .filter(|view| view.kind.is_heading())
            .collect())
    }

    pub fn word_count(&self) -> Result<usize, BlockError> {
        Ok(self
            .outline()?
            .into_iter()
            .map(|view| word_count_of(&view.text))
            .sum())
    }

    pub fn find(&self, needle: &str) -> Result<Vec<(BlockId, Range<usize>)>, BlockError> {
        if needle.is_empty() {
            return Ok(Vec::new());
        }
        let mut hits = Vec::new();
        for view in self.outline()? {
            for range in find_in_text(&view.text, needle) {
                hits.push((view.id.clone(), range));
            }
        }
        Ok(hits)
    }

    pub fn insert_after(
        &mut self,
        after: &BlockId,
        kind: BlockKindV2,
    ) -> Result<(BlockId, Vec<BlockOp>), BlockError> {
        self.ensure_body()?;
        let (parent, index) = self.parent_and_index(after)?;
        let insert_at = index + 1;
        let (id, inverse) = self.insert_child_inner(&parent, insert_at, kind, "")?;
        self.commit();
        Ok((id, inverse))
    }

    pub fn insert_child(
        &mut self,
        parent: &BlockId,
        index: usize,
        kind: BlockKindV2,
    ) -> Result<(BlockId, Vec<BlockOp>), BlockError> {
        self.ensure_body()?;
        let (id, inverse) = self.insert_child_inner(parent, index, kind, "")?;
        self.commit();
        Ok((id, inverse))
    }

    pub fn splice_text(
        &mut self,
        id: &BlockId,
        at: usize,
        delete: usize,
        insert: &str,
    ) -> Result<Vec<BlockOp>, BlockError> {
        self.ensure_body()?;
        let text_id = self.text_obj(id)?;
        let current = self.doc.text(&text_id)?;
        if at > current.len() || at + delete > current.len() {
            return Err(BlockError::InvalidRange);
        }
        let deleted = current[at..at + delete].to_string();
        self.doc
            .splice_text(&text_id, at, delete as isize, insert)?;
        self.commit();
        Ok(vec![BlockOp::SpliceText {
            id: id.clone(),
            at,
            delete: insert.len(),
            insert: deleted,
        }])
    }

    /// Replace block text using a minimal common-prefix/suffix splice.
    pub fn replace_text_minimal(
        &mut self,
        id: &BlockId,
        new_text: &str,
    ) -> Result<Vec<BlockOp>, BlockError> {
        let text_id = self.text_obj(id)?;
        let current = self.doc.text(&text_id)?;
        let (at, delete, insert) = minimal_splice(&current, new_text);
        if delete == 0 && insert.is_empty() {
            return Ok(Vec::new());
        }
        self.splice_text(id, at, delete, insert)
    }

    pub fn set_mark(
        &mut self,
        id: &BlockId,
        range: Range<usize>,
        name: &str,
        value: Option<&str>,
    ) -> Result<Vec<BlockOp>, BlockError> {
        self.ensure_body()?;
        let text_id = self.text_obj(id)?;
        let len = self.doc.text(&text_id)?.len();
        if range.start > range.end || range.end > len {
            return Err(BlockError::InvalidRange);
        }
        let inverse = if let Some(v) = value {
            let scalar = match name {
                "bold" | "italic" | "strike" | "underline" | "code" => ScalarValue::Boolean(true),
                _ => ScalarValue::Str(v.into()),
            };
            self.doc.mark(
                &text_id,
                Mark::new(name.to_string(), scalar, range.start, range.end),
                ExpandMark::After,
            )?;
            BlockOp::ClearMark {
                id: id.clone(),
                range: range.clone(),
                name: name.to_string(),
            }
        } else {
            self.doc
                .unmark(&text_id, name, range.start, range.end, ExpandMark::None)?;
            BlockOp::SetMark {
                id: id.clone(),
                range: range.clone(),
                name: name.to_string(),
                value: Some(String::new()),
            }
        };
        self.commit();
        Ok(vec![inverse])
    }

    pub fn split(
        &mut self,
        id: &BlockId,
        at: usize,
    ) -> Result<(BlockId, Vec<BlockOp>), BlockError> {
        self.ensure_body()?;
        let text_id = self.text_obj(id)?;
        let text = self.doc.text(&text_id)?;
        if at > text.len() || !text.is_char_boundary(at) {
            return Err(BlockError::InvalidRange);
        }
        let right = text[at..].to_string();
        let kind = self.block_kind(id)?;
        let continuation = match kind {
            BlockKindV2::Heading1 | BlockKindV2::Heading2 | BlockKindV2::Heading3 => {
                BlockKindV2::Paragraph
            }
            other => other,
        };
        self.doc
            .splice_text(&text_id, at, right.len() as isize, "")?;
        let (parent, index) = self.parent_and_index(id)?;
        let (new_id, mut inverse) =
            self.insert_child_inner(&parent, index + 1, continuation, &right)?;
        // Inverse of split: merge new into old (delete new after merging text back).
        inverse.insert(
            0,
            BlockOp::SpliceText {
                id: id.clone(),
                at,
                delete: 0,
                insert: right,
            },
        );
        inverse.push(BlockOp::Delete { id: new_id.clone() });
        self.commit();
        Ok((new_id, inverse))
    }

    pub fn merge_with_previous(
        &mut self,
        id: &BlockId,
    ) -> Result<(BlockId, Vec<BlockOp>), BlockError> {
        self.ensure_body()?;
        let (parent, index) = self.parent_and_index(id)?;
        if index == 0 {
            return Err(BlockError::NoPreviousSibling);
        }
        let prev = self.child_at(&parent, index - 1)?;
        let prev_text_id = self.text_obj(&prev)?;
        let curr_text_id = self.text_obj(id)?;
        let prev_text = self.doc.text(&prev_text_id)?;
        let curr_text = self.doc.text(&curr_text_id)?;
        let join_at = prev_text.len();
        self.doc
            .splice_text(&prev_text_id, join_at, 0, &curr_text)?;
        // Move children of current under previous, then delete current.
        let curr_children = self.child_ids(id)?;
        let prev_child_len = self.child_ids(&prev)?.len();
        for (offset, child) in curr_children.into_iter().enumerate() {
            self.move_block_raw(&child, &prev, prev_child_len + offset)?;
        }
        let snapshot = self.snapshot_block(id)?;
        self.delete_raw(id)?;
        self.commit();
        Ok((
            prev.clone(),
            vec![
                BlockOp::SpliceText {
                    id: prev.clone(),
                    at: join_at,
                    delete: curr_text.len(),
                    insert: String::new(),
                },
                BlockOp::InsertSnapshot {
                    parent,
                    index,
                    id: snapshot.id.clone(),
                    kind: snapshot.kind,
                    text: snapshot.text,
                    props: snapshot.props,
                    children: snapshot.children,
                },
            ],
        ))
    }

    pub fn move_block(
        &mut self,
        id: &BlockId,
        new_parent: &BlockId,
        index: usize,
    ) -> Result<Vec<BlockOp>, BlockError> {
        self.ensure_body()?;
        if id.as_str() == ROOT_BLOCK_ID {
            return Err(BlockError::CycleMove);
        }
        if self.is_ancestor(id, new_parent)? || id == new_parent {
            return Err(BlockError::CycleMove);
        }
        let (old_parent, old_index) = self.parent_and_index(id)?;
        self.move_block_raw(id, new_parent, index)?;
        self.commit();
        Ok(vec![BlockOp::Move {
            id: id.clone(),
            new_parent: old_parent,
            index: old_index,
        }])
    }

    pub fn indent(&mut self, id: &BlockId) -> Result<Vec<BlockOp>, BlockError> {
        let (parent, index) = self.parent_and_index(id)?;
        if index == 0 {
            return Err(BlockError::CannotIndent);
        }
        let prev = self.child_at(&parent, index - 1)?;
        let new_index = self.child_ids(&prev)?.len();
        self.move_block(id, &prev, new_index)
    }

    pub fn outdent(&mut self, id: &BlockId) -> Result<Vec<BlockOp>, BlockError> {
        let (parent, _index) = self.parent_and_index(id)?;
        if parent.as_str() == ROOT_BLOCK_ID {
            return Err(BlockError::CannotOutdent);
        }
        let (grand, parent_index) = self.parent_and_index(&parent)?;
        self.move_block(id, &grand, parent_index + 1)
    }

    pub fn turn_into(
        &mut self,
        id: &BlockId,
        kind: BlockKindV2,
    ) -> Result<Vec<BlockOp>, BlockError> {
        self.ensure_body()?;
        let old = self.block_kind(id)?;
        let map = self.block_map(id)?;
        self.doc.put(&map, "kind", kind.as_str())?;
        self.commit();
        Ok(vec![BlockOp::TurnInto {
            id: id.clone(),
            kind: old,
        }])
    }

    pub fn set_prop(
        &mut self,
        id: &BlockId,
        key: &str,
        value: serde_json::Value,
    ) -> Result<Vec<BlockOp>, BlockError> {
        self.ensure_body()?;
        let props = self.props_obj(id)?;
        let old = self.read_prop_value(&props, key)?;
        let encoded = serde_json::to_string(&value)?;
        self.doc.put(&props, key, encoded.as_str())?;
        self.commit();
        Ok(match old {
            Some(v) => vec![BlockOp::SetProp {
                id: id.clone(),
                key: key.to_string(),
                value: v,
            }],
            None => vec![BlockOp::ClearProp {
                id: id.clone(),
                key: key.to_string(),
            }],
        })
    }

    pub fn clear_prop(&mut self, id: &BlockId, key: &str) -> Result<Vec<BlockOp>, BlockError> {
        self.ensure_body()?;
        let props = self.props_obj(id)?;
        let old = self.read_prop_value(&props, key)?;
        if old.is_some() {
            self.doc.delete(&props, key)?;
        }
        self.commit();
        Ok(old
            .map(|value| {
                vec![BlockOp::SetProp {
                    id: id.clone(),
                    key: key.to_string(),
                    value,
                }]
            })
            .unwrap_or_default())
    }

    pub fn delete(&mut self, id: &BlockId) -> Result<Vec<BlockOp>, BlockError> {
        self.ensure_body()?;
        if id.as_str() == ROOT_BLOCK_ID {
            return Err(BlockError::MissingBlock(id.0.clone()));
        }
        let (parent, index) = self.parent_and_index(id)?;
        let snapshot = self.snapshot_block(id)?;
        self.delete_raw(id)?;
        self.commit();
        Ok(vec![BlockOp::InsertSnapshot {
            parent,
            index,
            id: snapshot.id,
            kind: snapshot.kind,
            text: snapshot.text,
            props: snapshot.props,
            children: snapshot.children,
        }])
    }

    pub fn duplicate(&mut self, id: &BlockId) -> Result<(BlockId, Vec<BlockOp>), BlockError> {
        self.ensure_body()?;
        let (parent, index) = self.parent_and_index(id)?;
        let snapshot = self.snapshot_block(id)?;
        let new_id = self.restore_snapshot_with_new_ids(&parent, index + 1, &snapshot)?;
        self.commit();
        Ok((new_id.clone(), vec![BlockOp::Delete { id: new_id }]))
    }

    /// `CVS.SCM.400.103` — replace every block here with copies of `source`'s blocks, under
    /// new ids. Returns each source id with its copy's id.
    pub(crate) fn replace_with_copy_of(
        &mut self,
        source: &BlockDoc<'_>,
    ) -> Result<BTreeMap<BlockId, BlockId>, BlockError> {
        self.ensure_body()?;
        let root = BlockId::root();
        for child in self.child_ids(&root)? {
            self.delete_raw(&child)?;
        }
        let mut copies = BTreeMap::new();
        for (index, child) in source.child_ids(&root)?.iter().enumerate() {
            let snapshot = source.snapshot_block(child)?;
            let copy = self.restore_snapshot_with_new_ids(&root, index, &snapshot)?;
            self.pair_copies(&snapshot, &copy, &mut copies)?;
        }
        for (from, to) in &copies {
            for mark in source.read_marks(from)? {
                self.set_mark(to, mark.start..mark.end, &mark.name, mark.value.as_deref())?;
            }
        }
        self.commit();
        Ok(copies)
    }

    fn pair_copies(
        &self,
        source: &BlockSnapshot,
        copy: &BlockId,
        copies: &mut BTreeMap<BlockId, BlockId>,
    ) -> Result<(), BlockError> {
        for (child, child_copy) in source.children.iter().zip(self.child_ids(copy)?) {
            self.pair_copies(child, &child_copy, copies)?;
        }
        copies.insert(source.id.clone(), copy.clone());
        Ok(())
    }

    pub fn wrap_in_columns(
        &mut self,
        left: &BlockId,
        right: &BlockId,
    ) -> Result<(BlockId, Vec<BlockOp>), BlockError> {
        self.ensure_body()?;
        let (parent, left_index) = self.parent_and_index(left)?;
        let (_rp, right_index) = self.parent_and_index(right)?;
        if parent != _rp {
            // Move right next to left first under left's parent.
            let insert_at = if right_index > left_index {
                left_index + 1
            } else {
                left_index
            };
            self.move_block_raw(right, &parent, insert_at)?;
        }
        let (parent, left_index) = self.parent_and_index(left)?;
        let columns_id = BlockId::new_id();
        let blocks = self.blocks_obj()?.ok_or(BlockError::MissingBody)?;
        self.create_block_map(&blocks, &columns_id, BlockKindV2::Columns, "")?;
        self.insert_child_id(&parent, left_index, &columns_id)?;
        // After inserting columns at left_index, left and right shift by +1.
        let left_col = BlockId::new_id();
        let right_col = BlockId::new_id();
        self.create_block_map(&blocks, &left_col, BlockKindV2::Column, "")?;
        self.create_block_map(&blocks, &right_col, BlockKindV2::Column, "")?;
        self.insert_child_id(&columns_id, 0, &left_col)?;
        self.insert_child_id(&columns_id, 1, &right_col)?;
        self.move_block_raw(left, &left_col, 0)?;
        self.move_block_raw(right, &right_col, 0)?;
        self.commit();
        Ok((columns_id.clone(), vec![BlockOp::Delete { id: columns_id }]))
    }

    pub fn restore_snapshot(
        &mut self,
        parent: &BlockId,
        index: usize,
        snapshot: BlockSnapshot,
    ) -> Result<BlockId, BlockError> {
        self.ensure_body()?;
        let id = self.restore_snapshot_keep_ids(parent, index, &snapshot)?;
        self.commit();
        Ok(id)
    }

    pub fn change_count(&mut self) -> usize {
        self.doc.get_changes(&[]).len()
    }

    pub(crate) fn commit(&mut self) {
        let _ = self.doc.commit();
    }

    // --- internals ---

    fn body_obj(&self) -> Result<Option<ObjId>, BlockError> {
        Ok(match self.doc.get(automerge::ROOT, BODY_KEY)? {
            Some((Value::Object(ObjType::Map), id)) => Some(id),
            _ => None,
        })
    }

    fn blocks_obj(&self) -> Result<Option<ObjId>, BlockError> {
        let Some(body) = self.body_obj()? else {
            return Ok(None);
        };
        Ok(match self.doc.get(&body, BLOCKS_KEY)? {
            Some((Value::Object(ObjType::Map), id)) => Some(id),
            _ => None,
        })
    }

    fn block_map(&self, id: &BlockId) -> Result<ObjId, BlockError> {
        let blocks = self.blocks_obj()?.ok_or(BlockError::MissingBody)?;
        match self.doc.get(&blocks, id.as_str())? {
            Some((Value::Object(ObjType::Map), map)) => Ok(map),
            _ => Err(BlockError::MissingBlock(id.0.clone())),
        }
    }

    fn text_obj(&self, id: &BlockId) -> Result<ObjId, BlockError> {
        let map = self.block_map(id)?;
        match self.doc.get(&map, "text")? {
            Some((Value::Object(ObjType::Text), text)) => Ok(text),
            _ => Err(BlockError::MissingBlock(format!("{}:text", id.0))),
        }
    }

    fn props_obj(&self, id: &BlockId) -> Result<ObjId, BlockError> {
        let map = self.block_map(id)?;
        match self.doc.get(&map, "props")? {
            Some((Value::Object(ObjType::Map), props)) => Ok(props),
            _ => Err(BlockError::MissingBlock(format!("{}:props", id.0))),
        }
    }

    fn children_obj(&self, id: &BlockId) -> Result<ObjId, BlockError> {
        let map = self.block_map(id)?;
        match self.doc.get(&map, "children")? {
            Some((Value::Object(ObjType::List), list)) => Ok(list),
            _ => Err(BlockError::MissingBlock(format!("{}:children", id.0))),
        }
    }

    fn create_block_map(
        &mut self,
        blocks: &ObjId,
        id: &BlockId,
        kind: BlockKindV2,
        text: &str,
    ) -> Result<ObjId, BlockError> {
        let map = self.doc.put_object(blocks, id.as_str(), ObjType::Map)?;
        self.doc.put(&map, "kind", kind.as_str())?;
        let text_id = self.doc.put_object(&map, "text", ObjType::Text)?;
        if !text.is_empty() {
            self.doc.splice_text(&text_id, 0, 0, text)?;
        }
        self.doc.put_object(&map, "props", ObjType::Map)?;
        self.doc.put_object(&map, "children", ObjType::List)?;
        Ok(map)
    }

    fn insert_child_inner(
        &mut self,
        parent: &BlockId,
        index: usize,
        kind: BlockKindV2,
        text: &str,
    ) -> Result<(BlockId, Vec<BlockOp>), BlockError> {
        let id = BlockId::new_id();
        let blocks = self.blocks_obj()?.ok_or(BlockError::MissingBody)?;
        self.create_block_map(&blocks, &id, kind, text)?;
        self.insert_child_id(parent, index, &id)?;
        Ok((id.clone(), vec![BlockOp::Delete { id }]))
    }

    fn insert_child_id(
        &mut self,
        parent: &BlockId,
        index: usize,
        child: &BlockId,
    ) -> Result<(), BlockError> {
        let list = self.children_obj(parent)?;
        let len = self.doc.length(&list);
        let at = index.min(len);
        self.doc.insert(&list, at, child.as_str())?;
        Ok(())
    }

    fn child_ids(&self, id: &BlockId) -> Result<Vec<BlockId>, BlockError> {
        let list = self.children_obj(id)?;
        let len = self.doc.length(&list);
        let mut out = Vec::with_capacity(len);
        for i in 0..len {
            match self.doc.get(&list, i)? {
                Some((Value::Scalar(s), _)) => {
                    if let ScalarValue::Str(smol) = s.as_ref() {
                        out.push(BlockId(smol.to_string()));
                    }
                }
                _ => {}
            }
        }
        Ok(out)
    }

    fn child_at(&self, parent: &BlockId, index: usize) -> Result<BlockId, BlockError> {
        let kids = self.child_ids(parent)?;
        kids.get(index)
            .cloned()
            .ok_or_else(|| BlockError::MissingBlock(format!("{parent}:{index}")))
    }

    fn parent_and_index(&self, id: &BlockId) -> Result<(BlockId, usize), BlockError> {
        if id.as_str() == ROOT_BLOCK_ID {
            return Err(BlockError::MissingBlock(id.0.clone()));
        }
        let blocks = self.blocks_obj()?.ok_or(BlockError::MissingBody)?;
        // Scan all blocks' children lists for id.
        if let Some((_, root_map)) = self.doc.get(&blocks, ROOT_BLOCK_ID)? {
            let _ = root_map;
        }
        for key in self.doc.keys(&blocks) {
            let parent = BlockId(key.to_string());
            let kids = self.child_ids(&parent)?;
            if let Some(index) = kids.iter().position(|c| c == id) {
                return Ok((parent, index));
            }
        }
        Err(BlockError::MissingBlock(id.0.clone()))
    }

    fn is_ancestor(&self, ancestor: &BlockId, node: &BlockId) -> Result<bool, BlockError> {
        let mut current = node.clone();
        loop {
            if current.as_str() == ROOT_BLOCK_ID {
                return Ok(false);
            }
            let (parent, _) = self.parent_and_index(&current)?;
            if parent == *ancestor {
                return Ok(true);
            }
            current = parent;
        }
    }

    fn move_block_raw(
        &mut self,
        id: &BlockId,
        new_parent: &BlockId,
        index: usize,
    ) -> Result<(), BlockError> {
        let (old_parent, old_index) = self.parent_and_index(id)?;
        let old_list = self.children_obj(&old_parent)?;
        self.doc.delete(&old_list, old_index)?;
        let mut insert_at = index;
        if old_parent == *new_parent && old_index < index {
            insert_at = index.saturating_sub(1);
        }
        self.insert_child_id(new_parent, insert_at, id)?;
        Ok(())
    }

    fn delete_raw(&mut self, id: &BlockId) -> Result<(), BlockError> {
        // Delete children first (depth-first).
        for child in self.child_ids(id)? {
            self.delete_raw(&child)?;
        }
        let (parent, index) = self.parent_and_index(id)?;
        let list = self.children_obj(&parent)?;
        self.doc.delete(&list, index)?;
        let blocks = self.blocks_obj()?.ok_or(BlockError::MissingBody)?;
        self.doc.delete(&blocks, id.as_str())?;
        Ok(())
    }

    fn block_kind(&self, id: &BlockId) -> Result<BlockKindV2, BlockError> {
        let map = self.block_map(id)?;
        let token = match self.doc.get(&map, "kind")? {
            Some((Value::Scalar(s), _)) => match s.as_ref() {
                ScalarValue::Str(smol) => smol.to_string(),
                _ => String::new(),
            },
            _ => String::new(),
        };
        BlockKindV2::parse(&token).ok_or_else(|| BlockError::MissingBlock(id.0.clone()))
    }

    fn read_props(&self, id: &BlockId) -> Result<BTreeMap<String, serde_json::Value>, BlockError> {
        let props = self.props_obj(id)?;
        let mut out = BTreeMap::new();
        for key in self.doc.keys(&props) {
            if let Some(value) = self.read_prop_value(&props, &key)? {
                out.insert(key.to_string(), value);
            }
        }
        Ok(out)
    }

    fn read_prop_value(
        &self,
        props: &ObjId,
        key: &str,
    ) -> Result<Option<serde_json::Value>, BlockError> {
        Ok(match self.doc.get(props, key)? {
            Some((Value::Scalar(s), _)) => match s.as_ref() {
                ScalarValue::Str(smol) => Some(
                    serde_json::from_str(smol.as_str())
                        .unwrap_or_else(|_| serde_json::Value::String(smol.to_string())),
                ),
                ScalarValue::Boolean(b) => Some(serde_json::Value::Bool(*b)),
                ScalarValue::Int(i) => Some(serde_json::json!(i)),
                ScalarValue::F64(f) => Some(serde_json::json!(f)),
                _ => None,
            },
            _ => None,
        })
    }

    fn read_marks(&self, id: &BlockId) -> Result<Vec<MarkSpan>, BlockError> {
        let text_id = self.text_obj(id)?;
        let marks = self.doc.marks(&text_id)?;
        Ok(marks
            .into_iter()
            .filter(|m| !m.value().is_null())
            .map(|m| MarkSpan {
                start: m.start,
                end: m.end,
                name: m.name().to_string(),
                value: match m.value() {
                    ScalarValue::Str(s) => Some(s.to_string()),
                    ScalarValue::Boolean(true) => Some("true".into()),
                    ScalarValue::Boolean(false) => Some("false".into()),
                    other => Some(other.to_string()),
                },
            })
            .collect())
    }

    fn walk_outline(
        &self,
        _blocks: &ObjId,
        id: &BlockId,
        depth: usize,
        out: &mut Vec<BlockView>,
    ) -> Result<(), BlockError> {
        let kind = self.block_kind(id)?;
        let text = self.doc.text(&self.text_obj(id)?)?;
        let marks = self.read_marks(id)?;
        let props = self.read_props(id)?;
        let children = self.child_ids(id)?;
        out.push(BlockView {
            id: id.clone(),
            kind,
            text,
            marks,
            props,
            children: children.clone(),
            depth,
        });
        for child in &children {
            self.walk_outline(_blocks, child, depth + 1, out)?;
        }
        Ok(())
    }

    pub(crate) fn snapshot_block(&self, id: &BlockId) -> Result<BlockSnapshot, BlockError> {
        let kind = self.block_kind(id)?;
        let text = self.doc.text(&self.text_obj(id)?)?;
        let props = self.read_props(id)?;
        let mut children = Vec::new();
        for child in self.child_ids(id)? {
            children.push(self.snapshot_block(&child)?);
        }
        Ok(BlockSnapshot {
            id: id.clone(),
            kind,
            text,
            props,
            children,
        })
    }

    fn restore_snapshot_keep_ids(
        &mut self,
        parent: &BlockId,
        index: usize,
        snapshot: &BlockSnapshot,
    ) -> Result<BlockId, BlockError> {
        let blocks = self.blocks_obj()?.ok_or(BlockError::MissingBody)?;
        self.create_block_map(&blocks, &snapshot.id, snapshot.kind, &snapshot.text)?;
        let props = self.props_obj(&snapshot.id)?;
        for (key, value) in &snapshot.props {
            let encoded = serde_json::to_string(value)?;
            self.doc.put(&props, key.as_str(), encoded.as_str())?;
        }
        self.insert_child_id(parent, index, &snapshot.id)?;
        for (offset, child) in snapshot.children.iter().enumerate() {
            self.restore_snapshot_keep_ids(&snapshot.id, offset, child)?;
        }
        Ok(snapshot.id.clone())
    }

    fn restore_snapshot_with_new_ids(
        &mut self,
        parent: &BlockId,
        index: usize,
        snapshot: &BlockSnapshot,
    ) -> Result<BlockId, BlockError> {
        let new_id = BlockId::new_id();
        let blocks = self.blocks_obj()?.ok_or(BlockError::MissingBody)?;
        self.create_block_map(&blocks, &new_id, snapshot.kind, &snapshot.text)?;
        let props = self.props_obj(&new_id)?;
        for (key, value) in &snapshot.props {
            let encoded = serde_json::to_string(value)?;
            self.doc.put(&props, key.as_str(), encoded.as_str())?;
        }
        self.insert_child_id(parent, index, &new_id)?;
        for (offset, child) in snapshot.children.iter().enumerate() {
            self.restore_snapshot_with_new_ids(&new_id, offset, child)?;
        }
        Ok(new_id)
    }
}
