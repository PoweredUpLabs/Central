//! Device-local undo/redo stack. Undo applies inverse ops as new changes.

use crate::ops::BlockOp;
use crate::tree::{BlockDoc, BlockError};

/// Per open object, device-local undo/redo.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct UndoStack {
    undo: Vec<Vec<BlockOp>>,
    redo: Vec<Vec<BlockOp>>,
}

impl UndoStack {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, inverse: Vec<BlockOp>) {
        if inverse.is_empty() {
            return;
        }
        self.undo.push(inverse);
        self.redo.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Apply the last inverse as a new change. Returns false if nothing to undo.
    pub fn undo(&mut self, doc: &mut BlockDoc<'_>) -> bool {
        let Some(ops) = self.undo.pop() else {
            return false;
        };
        let mut redo_ops = Vec::new();
        for op in ops {
            if let Ok(inverse) = apply_collecting_inverse(doc, &op) {
                redo_ops.extend(inverse);
            } else if op.apply(doc).is_err() {
                // Best-effort: push remaining back if apply failed hard.
                self.undo.push(vec![op]);
                return false;
            }
        }
        if !redo_ops.is_empty() {
            self.redo.push(redo_ops);
        } else {
            // Fallback: store the original ops reversed as redo is imperfect;
            // callers that need exact redo rely on apply_collecting_inverse.
            self.redo.push(Vec::new());
        }
        true
    }

    pub fn redo(&mut self, doc: &mut BlockDoc<'_>) -> bool {
        let Some(ops) = self.redo.pop() else {
            return false;
        };
        if ops.is_empty() {
            return false;
        }
        let mut undo_ops = Vec::new();
        for op in ops {
            match apply_collecting_inverse(doc, &op) {
                Ok(inverse) => undo_ops.extend(inverse),
                Err(_) => {
                    if op.apply(doc).is_err() {
                        return false;
                    }
                }
            }
        }
        self.undo.push(undo_ops);
        true
    }
}

fn apply_collecting_inverse(
    doc: &mut BlockDoc<'_>,
    op: &BlockOp,
) -> Result<Vec<BlockOp>, BlockError> {
    match op {
        BlockOp::Delete { id } => doc.delete(id),
        BlockOp::SpliceText {
            id,
            at,
            delete,
            insert,
        } => doc.splice_text(id, *at, *delete, insert),
        BlockOp::SetMark {
            id,
            range,
            name,
            value,
        } => doc.set_mark(id, range.clone(), name, value.as_deref()),
        BlockOp::ClearMark { id, range, name } => doc.set_mark(id, range.clone(), name, None),
        BlockOp::Move {
            id,
            new_parent,
            index,
        } => doc.move_block(id, new_parent, *index),
        BlockOp::TurnInto { id, kind } => doc.turn_into(id, *kind),
        BlockOp::SetProp { id, key, value } => doc.set_prop(id, key, value.clone()),
        BlockOp::ClearProp { id, key } => doc.clear_prop(id, key),
        BlockOp::InsertSnapshot {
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
                crate::ops::BlockSnapshot {
                    id: id.clone(),
                    kind: *kind,
                    text: text.clone(),
                    props: props.clone(),
                    children: children.clone(),
                },
            )?;
            Ok(vec![BlockOp::Delete { id: id.clone() }])
        }
    }
}
