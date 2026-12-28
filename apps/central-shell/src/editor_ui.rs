//! Sprint 45/48/52 — translate ObjectPageEditor editor actions into `UiIntent::Editor`.

use std::path::PathBuf;

use db_core::{CalendarDay, ViewColumn, ViewDef, ViewLayout};
use editor_block::BlockKindV2;
use ui_bridge::{filter_slash, EditorIntent, InlineKind, LinkStyle, PasteLinkChoice, UiIntent};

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

fn parse_u32(raw: &str) -> u32 {
    raw.parse().unwrap_or(0)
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
        // Sprint 48
        "insert-table" => EditorIntent::InsertTable {
            after: arg1.to_string(),
            rows: parse_u32(arg2).max(1),
            cols: parse_u32(arg3).max(1),
        },
        "set-table-cell" => {
            // arg2 = "row|col", arg3 = text
            let mut parts = arg2.split('|');
            let row = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            let col = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            EditorIntent::SetTableCell {
                block_id: arg1.to_string(),
                row,
                col,
                text: arg3.to_string(),
            }
        }
        "table-copy" => {
            let (r0, c0, r1, c1) = parse_range(arg2);
            EditorIntent::TableRangeCopy {
                block_id: arg1.to_string(),
                r0,
                c0,
                r1,
                c1,
            }
        }
        "table-clear" => {
            let (r0, c0, r1, c1) = parse_range(arg2);
            EditorIntent::TableRangeClear {
                block_id: arg1.to_string(),
                r0,
                c0,
                r1,
                c1,
            }
        }
        "table-colour" => {
            let (r0, c0, r1, c1) = parse_range(arg2);
            EditorIntent::TableRangeColour {
                block_id: arg1.to_string(),
                r0,
                c0,
                r1,
                c1,
                colour: arg3.to_string(),
            }
        }
        "table-tab" => {
            let mut parts = arg2.split('|');
            let row = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            let col = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            EditorIntent::TableMoveFocus {
                block_id: arg1.to_string(),
                row,
                col,
                forward: arg3 != "back",
            }
        }
        "wrap-columns" => EditorIntent::WrapColumns {
            left: arg1.to_string(),
            right: arg2.to_string(),
        },
        "unwrap-columns" => EditorIntent::UnwrapColumns {
            block_id: arg1.to_string(),
        },
        "column-width" => EditorIntent::SetColumnWidth {
            block_id: arg1.to_string(),
            left_ratio: arg2.parse().unwrap_or(0.5),
        },
        "set-link" => EditorIntent::SetLink {
            block_id: arg1.to_string(),
            target_id: arg2.to_string(),
            style: LinkStyle::parse(arg3).unwrap_or(LinkStyle::Card),
        },
        "insert-mention" => EditorIntent::InsertMention {
            block_id: arg1.to_string(),
            at: arg2.parse().unwrap_or(0),
            target_id: arg3.to_string(),
        },
        "insert-date-mention" => {
            let day = CalendarDay::parse(arg3).unwrap_or_else(|_| CalendarDay("1970-01-01".into()));
            EditorIntent::InsertDateMention {
                block_id: arg1.to_string(),
                at: arg2.parse().unwrap_or(0),
                day,
            }
        }
        "insert-property" => EditorIntent::InsertPropertyBlock {
            after: arg1.to_string(),
            property_key: arg2.to_string(),
        },
        "paste-link" => EditorIntent::PasteLink {
            after: arg1.to_string(),
            url: arg2.to_string(),
            choice: PasteLinkChoice::parse(arg3).unwrap_or(PasteLinkChoice::Mention),
        },
        "open-links-panel" => EditorIntent::OpenLinksPanel,
        "link-without-block" => EditorIntent::LinkWithoutBlock {
            source_id: if arg1.is_empty() {
                object_id.clone()
            } else {
                arg1.to_string()
            },
            target_id: arg2.to_string(),
        },
        "toc-jump" => EditorIntent::TocJump {
            heading_id: arg1.to_string(),
        },
        "drop-blocks" => {
            // Temporary CVS.BLK.210.307 target until sprint 51 sidebar owns drops.
            return Some(UiIntent::Editor {
                object_id: object_id.clone(),
                op: EditorIntent::SetProp {
                    block_id: arg1.to_string(),
                    key: "drop_target".into(),
                    value: serde_json::json!(arg2),
                },
            });
        }
        // Sprint 52
        "insert-media" => EditorIntent::InsertMedia {
            after: arg1.to_string(),
            path: PathBuf::from(arg2),
            as_link: arg3 == "link" || arg3 == "as_link" || arg3 == "true",
        },
        "insert-existing-file" => EditorIntent::InsertExistingFile {
            after: arg1.to_string(),
            file_object_id: arg2.to_string(),
            as_link: arg3 == "link" || arg3 == "as_link" || arg3 == "true",
        },
        "insert-bookmark" => EditorIntent::InsertBookmark {
            after: arg1.to_string(),
            url: arg2.to_string(),
        },
        "retry-bookmark" => EditorIntent::RetryBookmark {
            block_id: arg1.to_string(),
        },
        "resolve-bookmark" => EditorIntent::ResolveBookmark {
            block_id: arg1.to_string(),
            keep_image: arg2 == "keep" || arg2 == "keep_image" || arg2 == "true",
        },
        "place-inline-view" => EditorIntent::PlaceInlineView {
            after: arg1.to_string(),
            owner_id: arg2.to_string(),
            kind: InlineKind::parse(arg3).unwrap_or(InlineKind::Query),
        },
        "update-inline-view" => {
            // arg2 = view id|name|layout, arg3 = comma-separated columns
            let mut parts = arg2.split('|');
            let view_id = parts.next().unwrap_or("local").to_string();
            let name = parts.next().unwrap_or("Local").to_string();
            let layout = match parts.next().unwrap_or("grid") {
                "list" => ViewLayout::List,
                "kanban" | "board" => ViewLayout::Kanban,
                "gallery" => ViewLayout::Gallery,
                "calendar" => ViewLayout::Calendar,
                "graph" => ViewLayout::Graph,
                _ => ViewLayout::Grid,
            };
            let mut view = ViewDef::new(view_id, name, layout);
            view.columns = arg3
                .split(',')
                .filter(|s| !s.is_empty())
                .map(|key| ViewColumn {
                    property_key: key.to_string(),
                    visible: true,
                    width: 120,
                    summary: db_core::Summary::None,
                })
                .collect();
            EditorIntent::UpdateInlineViewLocal {
                block_id: arg1.to_string(),
                view,
            }
        }
        _ => return None,
    };
    Some(UiIntent::Editor {
        object_id,
        op: intent,
    })
}

fn parse_range(raw: &str) -> (u32, u32, u32, u32) {
    let mut parts = raw.split('|');
    let r0 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let c0 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let r1 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(r0);
    let c1 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(c0);
    (r0, c0, r1, c1)
}

/// Helper used by tests / shell bootstrap.
pub fn install_editor_defaults() {}

/// The slash menu's rows for `query`, in the frame's order (Figma 1100:16218):
/// its twelve entries in their groups, then the other block kinds. Each row is
/// the token the editor inserts and whether a divider sits above it.
pub fn slash_menu_rows(query: &str) -> Vec<(&'static str, &'static str, bool)> {
    const FRAME: [&[(&str, &str)]; 5] = [
        &[
            ("paragraph", "Text"),
            ("heading1", "Heading 1"),
            ("heading2", "Heading 2"),
            ("heading3", "Heading 3"),
            ("checkbox", "Checkbox"),
        ],
        &[
            ("bulleted", "Bulleted list"),
            ("numbered", "Numbered list"),
            ("toggle", "Toggle"),
            ("quote", "Quote"),
        ],
        &[
            ("callout", "Callout"),
            ("code", "Code"),
            ("divider", "Divider"),
        ],
        &[("table", "Table"), ("link", "Link to object")],
        &[
            ("toc", "Table of contents"),
            ("columns", "Columns"),
            ("embed", "Embed"),
            ("bookmark", "Bookmark"),
            ("media", "Media"),
            ("property", "Property"),
            ("inline_view", "Inline query"),
        ],
    ];
    let matches = filter_slash(query);
    let mut rows = Vec::new();
    for group in FRAME {
        let mut divider = true;
        for (token, label) in group {
            if matches.iter().any(|item| item.kind.as_str() == *token) {
                rows.push((*token, *label, divider));
                divider = false;
            }
        }
    }
    rows
}

/// Slash catalog size for a query (tests).
pub fn slash_row_count(query: &str) -> usize {
    filter_slash(query).len()
}
