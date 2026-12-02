//! Dewey tests for the object block tree (`CVS.BLK.210.*`).

use editor_block::{BlockEditorError, BlockKind, BlockNode, BlockTreeStateMachine};

/// Dewey: `CVS.BLK.210.301.DSK`
#[test]
fn cvs_blk_210_301_enter_splits_or_inserts_block() {
    let mut editor = BlockTreeStateMachine::new();
    editor
        .append_block(BlockNode::with_id(
            "h",
            BlockKind::Heading {
                level: 1,
                text: "Central Architecture".to_string(),
            },
        ))
        .unwrap();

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

    let inserted = editor.split_or_insert_after("h").unwrap();
    assert_eq!(
        inserted.kind,
        BlockKind::Paragraph {
            text: String::new()
        }
    );
    assert_eq!(editor.len(), 3);
    assert_eq!(editor.get_block(0).unwrap().id, "h");
}

/// Dewey: `CVS.BLK.210.302.DSK`
#[test]
fn cvs_blk_210_302_backspace_merges_into_previous() {
    let mut editor = BlockTreeStateMachine::new();
    editor
        .append_block(BlockNode::with_id(
            "a",
            BlockKind::Paragraph {
                text: "Hello ".to_string(),
            },
        ))
        .unwrap();
    editor
        .append_block(BlockNode::with_id(
            "b",
            BlockKind::Paragraph {
                text: "world".to_string(),
            },
        ))
        .unwrap();

    let first = editor.merge_with_previous(0).unwrap_err();
    assert!(matches!(first, BlockEditorError::CannotMergeFirstBlock));

    let (merged, offset) = editor.merge_with_previous(1).unwrap();
    assert_eq!(offset, "Hello ".len());
    assert_eq!(
        merged.kind,
        BlockKind::Paragraph {
            text: "Hello world".to_string()
        }
    );
    assert_eq!(editor.len(), 1);
    assert_eq!(editor.get_block(0).unwrap().id, "a");
}

/// Dewey: `CVS.BLK.210.303.DSK`
#[test]
fn cvs_blk_210_303_slash_kind_conversion() {
    let mut editor = BlockTreeStateMachine::new();
    editor
        .append_block(BlockNode::with_id(
            "b",
            BlockKind::Paragraph {
                text: String::new(),
            },
        ))
        .unwrap();

    let heading = editor
        .update_block_text_or_slash("b", "/h1 Title")
        .unwrap()
        .unwrap();
    assert_eq!(
        heading.kind,
        BlockKind::Heading {
            level: 1,
            text: "Title".to_string()
        }
    );

    let todo = editor
        .update_block_text_or_slash("b", "/todo Ship")
        .unwrap()
        .unwrap();
    assert_eq!(
        todo.kind,
        BlockKind::TaskItem {
            text: "Ship".to_string(),
            checked: false
        }
    );

    let code = editor
        .update_block_text_or_slash("b", "/code fn main() {}")
        .unwrap()
        .unwrap();
    assert_eq!(
        code.kind,
        BlockKind::Code {
            language: "rust".to_string(),
            code: "fn main() {}".to_string()
        }
    );

    let embed = editor
        .update_block_text_or_slash("b", "/embed obj-9")
        .unwrap()
        .unwrap();
    assert_eq!(
        embed.kind,
        BlockKind::ObjectEmbed {
            target_object_id: "obj-9".to_string(),
            display_mode: "card".to_string()
        }
    );
}

/// Dewey: `CVS.BLK.210.304.DSK`
#[test]
fn cvs_blk_210_304_reorder_up_and_down() {
    let mut editor = BlockTreeStateMachine::new();
    for (id, text) in [("a", "A"), ("b", "B"), ("c", "C")] {
        editor
            .append_block(BlockNode::with_id(
                id,
                BlockKind::Paragraph {
                    text: text.to_string(),
                },
            ))
            .unwrap();
    }

    editor.reorder_block(0, 1).unwrap();
    let down: Vec<_> = editor
        .blocks()
        .unwrap()
        .into_iter()
        .map(|block| block.id)
        .collect();
    assert_eq!(
        down,
        vec!["b".to_string(), "a".to_string(), "c".to_string()]
    );

    editor.reorder_block(1, 0).unwrap();
    let up: Vec<_> = editor
        .blocks()
        .unwrap()
        .into_iter()
        .map(|block| block.id)
        .collect();
    assert_eq!(up, vec!["a".to_string(), "b".to_string(), "c".to_string()]);
}

/// Dewey: `CVS.BLK.210.305.DSK`
#[test]
fn cvs_blk_210_305_delete_empty_or_selected_block() {
    let mut editor = BlockTreeStateMachine::new();
    editor
        .append_block(BlockNode::with_id(
            "a",
            BlockKind::Paragraph {
                text: String::new(),
            },
        ))
        .unwrap();
    editor
        .append_block(BlockNode::with_id(
            "b",
            BlockKind::Paragraph {
                text: "keep".to_string(),
            },
        ))
        .unwrap();

    assert!(editor.delete_block_by_id("a").unwrap());
    assert_eq!(editor.len(), 1);
    assert_eq!(editor.get_block(0).unwrap().id, "b");
    assert!(!editor.delete_block_by_id("missing").unwrap());
}
