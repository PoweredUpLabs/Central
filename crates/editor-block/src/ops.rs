//! Inverse block operations for undo/redo (device-local).

use std::collections::BTreeMap;
use std::ops::Range;

use serde_json::Value as JsonValue;

use crate::tree::{BlockDoc, BlockError, BlockId, BlockKindV2};

/// A recorded inverse of a user-facing block edit.
#[derive(Debug, Clone, PartialEq)]
pub enum BlockOp {
    /// Re-insert a previously deleted block (deep snapshot as markdown-ish fields).
    InsertSnapshot {
        parent: BlockId,
        index: usize,
        id: BlockId,
        kind: BlockKindV2,
        text: String,
        props: BTreeMap<String, JsonValue>,
        children: Vec<BlockSnapshot>,
    },
    Delete {
        id: BlockId,
    },
    SpliceText {
        id: BlockId,
        at: usize,
        delete: usize,
        insert: String,
    },
    SetMark {
        id: BlockId,
        range: Range<usize>,
        name: String,
        value: Option<String>,
    },
    ClearMark {
        id: BlockId,
        range: Range<usize>,
        name: String,
    },
    Move {
        id: BlockId,
        new_parent: BlockId,
        index: usize,
    },
    TurnInto {
        id: BlockId,
        kind: BlockKindV2,
    },
    SetProp {
        id: BlockId,
        key: String,
        value: JsonValue,
    },
    ClearProp {
        id: BlockId,
        key: String,
    },
}

/// Nested block content captured for undo of deletes/duplicates.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockSnapshot {
    pub id: BlockId,
    pub kind: BlockKindV2,
    pub text: String,
    pub props: BTreeMap<String, JsonValue>,
    pub children: Vec<BlockSnapshot>,
}

impl BlockOp {
    /// Apply this inverse (or redo) op as a new change on `doc`.
    pub fn apply(&self, doc: &mut BlockDoc<'_>) -> Result<(), BlockError> {
        match self {
            Self::InsertSnapshot {
                parent,
                index,
                id,
                kind,
                text,
                props,
                children,
            } => {
                doc.restore_snapshot(
                    parent,
                    *index,
                    BlockSnapshot {
                        id: id.clone(),
                        kind: *kind,
                        text: text.clone(),
                        props: props.clone(),
                        children: children.clone(),
                    },
                )?;
                Ok(())
            }
            Self::Delete { id } => {
                doc.delete(id)?;
                Ok(())
            }
            Self::SpliceText {
                id,
                at,
                delete,
                insert,
            } => {
                doc.splice_text(id, *at, *delete, insert)?;
                Ok(())
            }
            Self::SetMark {
                id,
                range,
                name,
                value,
            } => {
                doc.set_mark(id, range.clone(), name, value.as_deref())?;
                Ok(())
            }
            Self::ClearMark { id, range, name } => {
                doc.set_mark(id, range.clone(), name, None)?;
                Ok(())
            }
            Self::Move {
                id,
                new_parent,
                index,
            } => {
                doc.move_block(id, new_parent, *index)?;
                Ok(())
            }
            Self::TurnInto { id, kind } => {
                doc.turn_into(id, *kind)?;
                Ok(())
            }
            Self::SetProp { id, key, value } => {
                doc.set_prop(id, key, value.clone())?;
                Ok(())
            }
            Self::ClearProp { id, key } => {
                doc.clear_prop(id, key)?;
                Ok(())
            }
        }
    }
}
