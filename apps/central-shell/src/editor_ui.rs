//! Sprint 45 — translate ObjectPageEditor editor actions into `UiIntent::Editor`.

use editor_block::BlockKindV2;
use ui_bridge::{filter_slash, EditorIntent, UiIntent};

fn kind_from_token(token: &str) -> BlockKindV2 {
    BlockKindV2::parse(token)
        .or(match token {
            "h1" => Some(BlockKindV2::Heading1),
            "h2" => Some(BlockKindV2::Heading2),
            "h3" => Some(BlockKindV2::Heading3),
            "todo" => Some(BlockKindV2::Checkbox),
            _ => None,
        })
        .unwrap_or(BlockKindV2::Paragraph)
}

fn parse_mark_args(arg3: &str) -> (Option<String>, usize, usize) {
    // value|start|end
    let mut parts = arg3.split('|');
    let value = parts.next().map(str::to_string);
    let start = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let end = parts.next().and_then(|s| s.parse().ok()).unwrap_or(start);
    (value, start, end)
}

/// Translate a Slint `editor-intent` callback into a vault `UiIntent::Editor`.
pub fn editor_intent_from_ui(
    object_id: &str,
    action: &str,
    arg1: &str,
    arg2: &str,
    arg3: &str,
) -> Option<UiIntent> {
    let object_id = object_id.to_string();
    let intent = match action {
        "undo" => EditorIntent::Undo,
        "redo" => EditorIntent::Redo,
        "indent" => EditorIntent::Indent {
            block_ids: vec![arg1.to_string()],
        },
        "outdent" => EditorIntent::Outdent {
            block_ids: vec![arg1.to_string()],
        },
        "enter" => {
            let at = arg2.parse().unwrap_or(0);
            EditorIntent::EnterKey {
                block_id: arg1.to_string(),
                at,
            }
        }
        "backspace-start" => EditorIntent::BackspaceAtStart {
            block_id: arg1.to_string(),
        },
        "md-shortcut" => EditorIntent::ApplyMarkdownShortcut {
            block_id: arg1.to_string(),
        },
        "slash-insert" => {
            let known_kind = !arg2.is_empty()
                && (BlockKindV2::parse(arg2).is_some()
                    || matches!(arg2, "h1" | "h2" | "h3" | "todo"));
            if known_kind {
                // Menu picked an explicit kind: clear slash text via turn-into on the block.
                EditorIntent::SlashInsert {
                    block_id: arg1.to_string(),
                    query: arg2.to_string(),
                }
            } else {
                let query = if arg3.is_empty() { arg2 } else { arg3 };
                EditorIntent::SlashInsert {
                    block_id: arg1.to_string(),
                    query: query.trim_start_matches('/').to_string(),
                }
            }
        }
        "slash-filter" => return None,
        "turn-into" => EditorIntent::TurnInto {
            block_ids: vec![arg1.to_string()],
            kind: kind_from_token(arg2),
        },
        "duplicate" => EditorIntent::Duplicate {
            block_ids: vec![arg1.to_string()],
        },
        "copy-md" => EditorIntent::CopyAsMarkdown {
            block_ids: vec![arg1.to_string()],
        },
        "set-prop" => EditorIntent::SetProp {
            block_id: arg1.to_string(),
            key: arg2.to_string(),
            value: serde_json::json!(arg3),
        },
        "mark" => {
            let (value, start, end) = parse_mark_args(arg3);
            EditorIntent::Mark {
                block_id: arg1.to_string(),
                start,
                end,
                name: arg2.to_string(),
                value,
            }
        }
        "find" => EditorIntent::Find {
            text: arg1.to_string(),
        },
        "replace" => EditorIntent::Replace {
            text: arg1.to_string(),
            with: arg2.to_string(),
        },
        "move-to" => {
            if arg2.is_empty() {
                return None;
            }
            EditorIntent::Move {
                block_ids: vec![arg1.to_string()],
                new_parent: arg2.to_string(),
                index: 0,
            }
        }
        _ => return None,
    };
    Some(UiIntent::Editor {
        object_id,
        op: intent,
    })
}

/// Helper used by tests / shell bootstrap.
pub fn install_editor_defaults() {}

/// Slash catalog size for a query (tests).
pub fn slash_row_count(query: &str) -> usize {
    filter_slash(query).len()
}
