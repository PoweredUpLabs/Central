//! Sprint 26 writing tests. One test per Dewey ID.

#[path = "support/sprint26.rs"]
mod support;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use db_core::{
    FilterOperator, FilterPredicate, ObjectType, PropertyValue, QueryCapability, VaultManager,
    BLANK_TEMPLATE_START, INLINE_QUERY_VIEWS_KEY, SOURCE_TEMPLATE_ID_KEY, TEMPLATE_LABEL_KEY,
};
use editor_block::{
    confirm_unsafe_address, open_web_address, BlockKind, BlockNode, BlockTreeStateMachine,
    CellMove, CellPos, LinkCardFace, LinkCardStyle, LinkTargetFacts, PasteLinkChoice,
    SyncedBlockStore, TextAnchor,
};
use slint::ComponentHandle;
use support::{accessible_value, click_label, drive, escape_text};

fn push(editor: &mut BlockTreeStateMachine, id: &str, kind: BlockKind) {
    editor
        .append_block(BlockNode::with_id(id, kind))
        .expect("append");
}

fn text_of(editor: &BlockTreeStateMachine, id: &str) -> String {
    editor
        .block_by_id(id)
        .expect("block")
        .kind
        .text_content()
        .unwrap_or("")
        .to_string()
}

fn toggle_open(editor: &BlockTreeStateMachine, id: &str) -> bool {
    match editor.block_by_id(id).expect("block").kind {
        BlockKind::Toggle { open, .. } => open,
        _ => false,
    }
}

fn bridge(window: &central_shell::CentralWin11Shell) -> central_shell::Sprint26Bridge<'_> {
    window.global::<central_shell::Sprint26Bridge>()
}

/// Dewey: `CVS.BLK.210.101.DSK`
pub fn cvs_blk_210_101() {
    drive(|window| async move {
        let mut editor = BlockTreeStateMachine::new();
        push(
            &mut editor,
            "h",
            BlockKind::Heading {
                level: 1,
                text: "Two words".into(),
            },
        );
        push(
            &mut editor,
            "p",
            BlockKind::Paragraph {
                text: "three more words".into(),
            },
        );
        push(
            &mut editor,
            "code",
            BlockKind::Code {
                language: "plain".into(),
                code: "fn main".into(),
            },
        );
        push(
            &mut editor,
            "toggle",
            BlockKind::Toggle {
                summary: "one".into(),
                body: "two three".into(),
                open: false,
            },
        );
        editor
            .nest_blocks(
                "toggle",
                vec![BlockNode::with_id(
                    "nested",
                    BlockKind::Paragraph {
                        text: "four five".into(),
                    },
                )],
            )
            .map_err(|err| err.to_string())?;
        push(
            &mut editor,
            "table",
            BlockKind::Table {
                headers: vec!["Col".into()],
                rows: vec![vec!["six".into()]],
            },
        );
        editor
            .set_block_collapsed("p", true)
            .map_err(|err| err.to_string())?;
        let count = editor.word_count().map_err(|err| err.to_string())?;
        if count != 14 {
            return Err(format!("word count was {count}"));
        }
        let value = format!("words:{count}|collapsed:yes");
        bridge(&window).set_cvs_blk_210_101(value.clone().into());
        let shown = accessible_value(&window, "CVS.BLK.210.101.DSK")?;
        if shown != "words:14|collapsed:yes" {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.210.307.DSK`
pub fn cvs_blk_210_307() {
    drive(|window| async move {
        let mut source = BlockTreeStateMachine::new();
        push(
            &mut source,
            "a",
            BlockKind::Paragraph {
                text: "Stay".into(),
            },
        );
        push(
            &mut source,
            "b",
            BlockKind::Paragraph {
                text: "Moving".into(),
            },
        );
        push(
            &mut source,
            "c",
            BlockKind::Paragraph {
                text: "Also".into(),
            },
        );
        source
            .set_block_collapsed("b", true)
            .map_err(|err| err.to_string())?;
        let mut target = BlockTreeStateMachine::new();
        push(
            &mut target,
            "t",
            BlockKind::Paragraph {
                text: "Home".into(),
            },
        );
        let source = Rc::new(RefCell::new(source));
        let target = Rc::new(RefCell::new(target));
        let source_cb = source.clone();
        let target_cb = target.clone();
        let weak = window.as_weak();
        bridge(&window).on_move_blocks(move || {
            let value = (|| {
                let mut source = source_cb.borrow_mut();
                let mut target = target_cb.borrow_mut();
                source
                    .move_blocks_to(&["b"], &mut target)
                    .map_err(|err| err.to_string())?;
                let source_ids = source
                    .blocks()
                    .map_err(|err| err.to_string())?
                    .into_iter()
                    .map(|block| block.id)
                    .collect::<Vec<_>>()
                    .join(",");
                let target_ids = target
                    .blocks()
                    .map_err(|err| err.to_string())?
                    .into_iter()
                    .map(|block| block.id)
                    .collect::<Vec<_>>()
                    .join(",");
                let moved_text = text_of(&target, "b");
                let collapsed = target.block_is_collapsed("b").map_err(|err| err.to_string())?;
                let reloaded = {
                    let bytes = target.to_automerge_bytes();
                    BlockTreeStateMachine::from_automerge_bytes(&bytes)
                        .map_err(|err| err.to_string())?
                };
                let still = reloaded.block_is_collapsed("b").map_err(|err| err.to_string())?;
                let _ = reloaded;
                Ok::<_, String>(format!(
                    "source:{source_ids}|target:{target_ids}|text:{moved_text}|collapsed:{collapsed}|reloaded:{still}"
                ))
            })();
            if let Some(window) = weak.upgrade() {
                let text = value.unwrap_or_else(|err| format!("error:{err}"));
                window
                    .global::<central_shell::Sprint26Bridge>()
                    .set_cvs_blk_210_307(text.into());
            }
        });
        click_label(&window, "Sprint 26 move blocks").await?;
        let shown = accessible_value(&window, "CVS.BLK.210.307.DSK")?;
        if shown != "source:a,c|target:t,b|text:Moving|collapsed:true|reloaded:true" {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.210.308.DSK`
pub fn cvs_blk_210_308() {
    drive(|window| async move {
        let mut editor = BlockTreeStateMachine::new();
        push(
            &mut editor,
            "a",
            BlockKind::Paragraph {
                text: "Hello world".into(),
            },
        );
        push(
            &mut editor,
            "b",
            BlockKind::Paragraph {
                text: "second line".into(),
            },
        );
        push(
            &mut editor,
            "c",
            BlockKind::Paragraph {
                text: "END here".into(),
            },
        );
        let start = TextAnchor {
            block_id: "a".into(),
            offset: 6,
        };
        let end = TextAnchor {
            block_id: "c".into(),
            offset: 3,
        };
        let copied = editor
            .copy_spanning_text(&start, &end)
            .map_err(|err| err.to_string())?;
        if copied != "world\nsecond line\nEND" {
            return Err(format!("copy was {copied:?}"));
        }
        let quote = editor
            .quote_spanning_text(&start, &end)
            .map_err(|err| err.to_string())?;
        let quote_text = match quote.kind {
            BlockKind::Quote { text } => text,
            other => return Err(format!("quote kind {other:?}")),
        };
        if quote_text != copied {
            return Err(format!("quote lost line breaks: {quote_text:?}"));
        }
        let cut = editor
            .cut_spanning_text(&start, &end)
            .map_err(|err| err.to_string())?;
        if cut != copied {
            return Err(format!("cut was {cut:?}"));
        }
        let left = text_of(&editor, "a");
        let right = text_of(&editor, "c");
        if editor.block_by_id("b").is_ok() {
            return Err("middle block was not cut".into());
        }
        let pasted = editor
            .paste_text_preserving_breaks("/h1 Hello\n- item")
            .map_err(|err| err.to_string())?;
        let (kind, paste_text) = match pasted.kind {
            BlockKind::Paragraph { text } => ("paragraph", text),
            other => return Err(format!("paste became {other:?}")),
        };
        if paste_text != "/h1 Hello\n- item" {
            return Err(format!("paste text {paste_text:?}"));
        }
        let value = format!(
            "copy:{}|quote:{}|left:{left}|right:{right}|paste:{}|kind:{kind}",
            escape_text(&copied),
            escape_text(&quote_text),
            escape_text(&paste_text)
        );
        bridge(&window).set_cvs_blk_210_308(value.into());
        let shown = accessible_value(&window, "CVS.BLK.210.308.DSK")?;
        if shown != "copy:world\\nsecond line\\nEND|quote:world\\nsecond line\\nEND|left:Hello |right: here|paste:/h1 Hello\\n- item|kind:paragraph"
        {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.210.309.DSK`
pub fn cvs_blk_210_309() {
    drive(|window| async move {
        let mut editor = BlockTreeStateMachine::new();
        for (id, text) in [("a", "A"), ("b", "B"), ("c", "C"), ("d", "D")] {
            push(&mut editor, id, BlockKind::Paragraph { text: text.into() });
        }
        let blocked = editor.style_selected_blocks("accent").is_err();
        editor
            .set_block_select_mode(true)
            .map_err(|err| err.to_string())?;
        editor
            .select_blocks(&["b", "d"])
            .map_err(|err| err.to_string())?;
        editor
            .style_selected_blocks("accent")
            .map_err(|err| err.to_string())?;
        editor
            .move_selected_blocks(0)
            .map_err(|err| err.to_string())?;
        editor
            .set_block_select_mode(false)
            .map_err(|err| err.to_string())?;
        let order = editor
            .blocks()
            .map_err(|err| err.to_string())?
            .into_iter()
            .map(|block| block.id)
            .collect::<Vec<_>>()
            .join(",");
        let style_b = editor.block_style("b").map_err(|err| err.to_string())?;
        let style_d = editor.block_style("d").map_err(|err| err.to_string())?;
        let style_a = editor.block_style("a").map_err(|err| err.to_string())?;
        let typing = !editor.block_select_mode().map_err(|err| err.to_string())?;
        let selected = editor
            .selected_block_ids()
            .map_err(|err| err.to_string())?
            .len();
        if !blocked
            || order != "b,d,a,c"
            || style_b != "accent"
            || style_d != "accent"
            || !style_a.is_empty()
            || !typing
            || selected != 0
        {
            return Err(format!(
                "blocked {blocked} order {order} styles {style_b}/{style_d}/{style_a} typing {typing} selected {selected}"
            ));
        }
        let value = format!("order:{order}|style:b={style_b},d={style_d},a={style_a}|mode:typing|selected:{selected}");
        bridge(&window).set_cvs_blk_210_309(value.into());
        let shown = accessible_value(&window, "CVS.BLK.210.309.DSK")?;
        if shown != "order:b,d,a,c|style:b=accent,d=accent,a=|mode:typing|selected:0" {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.210.319.DSK`
pub fn cvs_blk_210_319() {
    drive(|window| async move {
        let mut editor = BlockTreeStateMachine::new();
        push(
            &mut editor,
            "h",
            BlockKind::Heading {
                level: 1,
                text: "Title".into(),
            },
        );
        push(
            &mut editor,
            "p",
            BlockKind::Paragraph {
                text: "Body".into(),
            },
        );
        push(
            &mut editor,
            "code",
            BlockKind::Code {
                language: "rust".into(),
                code: "let x = 1;".into(),
            },
        );
        push(
            &mut editor,
            "divider",
            BlockKind::Divider {
                rule: "horizontal".into(),
            },
        );
        push(
            &mut editor,
            "extra",
            BlockKind::Paragraph {
                text: "Extra".into(),
            },
        );
        for id in ["h", "p", "code", "divider"] {
            editor
                .set_block_collapsed(id, true)
                .map_err(|err| err.to_string())?;
        }
        let editor = Rc::new(RefCell::new(editor));
        let editor_cb = editor.clone();
        let weak = window.as_weak();
        bridge(&window).on_collapse_block(move || {
            let value = {
                let mut editor = editor_cb.borrow_mut();
                match editor.set_block_collapsed("extra", true) {
                    Ok(()) => collapse_line(&editor),
                    Err(err) => format!("error:{err}"),
                }
            };
            if let Some(window) = weak.upgrade() {
                window
                    .global::<central_shell::Sprint26Bridge>()
                    .set_cvs_blk_210_319(value.into());
            }
        });
        let initial = collapse_line(&editor.borrow());
        bridge(&window).set_cvs_blk_210_319(initial.clone().into());
        let shown = accessible_value(&window, "CVS.BLK.210.319.DSK")?;
        if shown != "collapsed:h,p,code,divider" {
            return Err(format!("before click {shown}"));
        }
        click_label(&window, "Sprint 26 collapse").await?;
        let shown = accessible_value(&window, "CVS.BLK.210.319.DSK")?;
        if shown != "collapsed:h,p,code,divider,extra" {
            return Err(format!("after click {shown}"));
        }
        let mut saved = editor.borrow_mut();
        let reloaded = {
            let bytes = saved.to_automerge_bytes();
            BlockTreeStateMachine::from_automerge_bytes(&bytes).map_err(|err| err.to_string())?
        };
        if !reloaded
            .block_is_collapsed("extra")
            .map_err(|err| err.to_string())?
        {
            return Err("collapse did not persist".into());
        }
        Ok(())
    });
}

fn collapse_line(editor: &BlockTreeStateMachine) -> String {
    let mut ids = Vec::new();
    for id in ["h", "p", "code", "divider", "extra"] {
        if editor.block_is_collapsed(id).unwrap_or(false) {
            ids.push(id);
        }
    }
    format!("collapsed:{}", ids.join(","))
}

/// Dewey: `CVS.BLK.210.320.DSK`
pub fn cvs_blk_210_320() {
    drive(|window| async move {
        let source = "**bold**\n# heading\n`tick`\n_em_";
        let mut editor = BlockTreeStateMachine::new();
        push(
            &mut editor,
            "code",
            BlockKind::Code {
                language: "plain".into(),
                code: source.into(),
            },
        );
        push(
            &mut editor,
            "p",
            BlockKind::Paragraph {
                text: "use **md** now".into(),
            },
        );
        editor
            .mark_inline_code("p", 4, 10)
            .map_err(|err| err.to_string())?;
        let literal = editor
            .literal_code_text("code")
            .map_err(|err| err.to_string())?;
        let inline = editor
            .inline_code_literal("p")
            .map_err(|err| err.to_string())?;
        let kind = editor.block_by_id("code").map_err(|err| err.to_string())?;
        let language = match kind.kind {
            BlockKind::Code { language, .. } => language,
            other => return Err(format!("code became {other:?}")),
        };
        if literal != source || inline != "**md**" || language != "plain" {
            return Err(format!(
                "literal {literal:?} inline {inline:?} language {language}"
            ));
        }
        let value = format!(
            "code:{}|inline:{inline}|language:{language}",
            escape_text(&literal)
        );
        bridge(&window).set_cvs_blk_210_320(value.into());
        let shown = accessible_value(&window, "CVS.BLK.210.320.DSK")?;
        if shown != "code:**bold**\\n# heading\\n`tick`\\n_em_|inline:**md**|language:plain" {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.170.102.DSK`
pub fn cvs_blk_170_102() {
    drive(|window| async move {
        let mut editor = BlockTreeStateMachine::new();
        push(
            &mut editor,
            "a",
            BlockKind::Toggle {
                summary: "Box".into(),
                body: "hidden needle".into(),
                open: false,
            },
        );
        push(
            &mut editor,
            "b",
            BlockKind::Toggle {
                summary: "Other".into(),
                body: "nope".into(),
                open: false,
            },
        );
        push(
            &mut editor,
            "c",
            BlockKind::Toggle {
                summary: "Nest".into(),
                body: String::new(),
                open: false,
            },
        );
        editor
            .nest_blocks(
                "c",
                vec![BlockNode::with_id(
                    "buried",
                    BlockKind::Heading {
                        level: 2,
                        text: "needle point".into(),
                    },
                )],
            )
            .map_err(|err| err.to_string())?;
        editor
            .set_block_collapsed("a", true)
            .map_err(|err| err.to_string())?;
        editor
            .set_block_collapsed("c", true)
            .map_err(|err| err.to_string())?;
        let editor = Rc::new(RefCell::new(editor));
        let editor_cb = editor.clone();
        let weak = window.as_weak();
        bridge(&window).on_find_on_page(move || {
            let value = {
                let mut editor = editor_cb.borrow_mut();
                match editor.find_on_page("needle") {
                    Ok(hits) => find_line(
                        &editor,
                        &hits
                            .iter()
                            .map(|hit| hit.block_id.clone())
                            .collect::<Vec<_>>(),
                    ),
                    Err(err) => format!("error:{err}"),
                }
            };
            if let Some(window) = weak.upgrade() {
                window
                    .global::<central_shell::Sprint26Bridge>()
                    .set_cvs_blk_170_102(value.into());
            }
        });
        bridge(&window).set_cvs_blk_170_102("a:closed|b:closed|c:closed".into());
        click_label(&window, "Sprint 26 find").await?;
        let shown = accessible_value(&window, "CVS.BLK.170.102.DSK")?;
        if shown != "a:open:shown|b:closed:shown|c:open:shown|hit:buried" {
            return Err(format!("label was {shown}"));
        }
        let editor = editor.borrow();
        if !toggle_open(&editor, "a") || toggle_open(&editor, "b") || !toggle_open(&editor, "c") {
            return Err("toggles were not opened selectively".into());
        }
        if editor
            .block_is_collapsed("a")
            .map_err(|err| err.to_string())?
            || editor
                .block_is_collapsed("c")
                .map_err(|err| err.to_string())?
        {
            return Err("collapsed toggles stayed collapsed".into());
        }
        Ok(())
    });
}

fn find_line(editor: &BlockTreeStateMachine, hits: &[String]) -> String {
    let flag = |id| {
        let open = if toggle_open(editor, id) {
            "open"
        } else {
            "closed"
        };
        let collapsed = if editor.block_is_collapsed(id).unwrap_or(false) {
            "hidden"
        } else {
            "shown"
        };
        format!("{id}:{open}:{collapsed}")
    };
    let hit = if hits.iter().any(|id| id == "buried") {
        "buried"
    } else {
        "missing"
    };
    format!("{}|{}|{}|hit:{hit}", flag("a"), flag("b"), flag("c"))
}

/// Legacy proof (pre-sprint-48 meaning: nested callout/toggle). Remapped ID lives in cvs_blk_sprint48.
pub fn sprint26_nested_callout_and_toggle() {
    drive(|window| async move {
        let mut editor = BlockTreeStateMachine::new();
        push(
            &mut editor,
            "callout",
            BlockKind::Callout {
                text: "Note".into(),
                tone: "info".into(),
            },
        );
        push(
            &mut editor,
            "toggle",
            BlockKind::Toggle {
                summary: "More".into(),
                body: String::new(),
                open: true,
            },
        );
        editor
            .nest_blocks(
                "callout",
                vec![
                    BlockNode::with_id(
                        "inside",
                        BlockKind::Heading {
                            level: 2,
                            text: "Inside".into(),
                        },
                    ),
                    BlockNode::with_id(
                        "body",
                        BlockKind::Paragraph {
                            text: "Body".into(),
                        },
                    ),
                    BlockNode::with_id(
                        "inner",
                        BlockKind::Toggle {
                            summary: "Deep".into(),
                            body: "Hidden".into(),
                            open: false,
                        },
                    ),
                ],
            )
            .map_err(|err| err.to_string())?;
        editor
            .nest_blocks(
                "toggle",
                vec![BlockNode::with_id(
                    "section",
                    BlockKind::Heading {
                        level: 3,
                        text: "Section".into(),
                    },
                )],
            )
            .map_err(|err| err.to_string())?;
        let callout = nested_kinds(&editor, "callout")?;
        let toggle = nested_kinds(&editor, "toggle")?;
        let heading = editor
            .nested_blocks("callout")
            .map_err(|err| err.to_string())?
            .into_iter()
            .find(|block| block.id == "inside")
            .map(|block| text_of_kind(&block.kind))
            .unwrap_or_default();
        let reloaded = {
            let bytes = editor.to_automerge_bytes();
            BlockTreeStateMachine::from_automerge_bytes(&bytes).map_err(|err| err.to_string())?
        };
        let again = nested_kinds(&reloaded, "callout")?;
        if callout != "heading,paragraph,toggle"
            || toggle != "heading"
            || heading != "Inside"
            || again != callout
        {
            return Err(format!(
                "callout {callout} toggle {toggle} heading {heading} again {again}"
            ));
        }
        let value = format!("callout:{callout}|toggle:{toggle}|heading:{heading}|reloaded:{again}");
        bridge(&window).set_cvs_blk_230_205(value.into());
        let shown = accessible_value(&window, "CVS.BLK.230.205.DSK")?;
        if shown != "callout:heading,paragraph,toggle|toggle:heading|heading:Inside|reloaded:heading,paragraph,toggle"
        {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}

fn nested_kinds(editor: &BlockTreeStateMachine, id: &str) -> Result<String, String> {
    let kinds = editor
        .nested_blocks(id)
        .map_err(|err| err.to_string())?
        .into_iter()
        .map(|block| kind_name(&block.kind).to_string())
        .collect::<Vec<_>>()
        .join(",");
    Ok(kinds)
}

fn kind_name(kind: &BlockKind) -> &'static str {
    match kind {
        BlockKind::Heading { .. } => "heading",
        BlockKind::Paragraph { .. } => "paragraph",
        BlockKind::Code { .. } => "code",
        BlockKind::TaskItem { .. } => "task",
        BlockKind::ObjectEmbed { .. } => "embed",
        BlockKind::MediaAttachment { .. } => "media",
        BlockKind::BulletedItem { .. } => "bullet",
        BlockKind::NumberedItem { .. } => "numbered",
        BlockKind::Quote { .. } => "quote",
        BlockKind::Toggle { .. } => "toggle",
        BlockKind::Callout { .. } => "callout",
        BlockKind::Divider { .. } => "divider",
        BlockKind::Table { .. } => "table",
        BlockKind::LinkCard { .. } => "link",
        BlockKind::InlineProperty { .. } => "property",
        BlockKind::TableOfContents { .. } => "toc",
        BlockKind::Columns { .. } => "columns",
        BlockKind::MentionText { .. } => "mention",
    }
}

fn text_of_kind(kind: &BlockKind) -> String {
    kind.text_content().unwrap_or("").to_string()
}

/// Legacy proof (pre-sprint-48 paste-link surface). Remapped acceptance is cvs_blk_230_206_paste_link_menu_remembers_choice.
pub fn sprint26_paste_link_choice_surface() {
    drive(|window| async move {
        let mut editor = BlockTreeStateMachine::new();
        let offers = PasteLinkChoice::all()
            .into_iter()
            .map(PasteLinkChoice::as_str)
            .collect::<Vec<_>>()
            .join("|");
        let mention = editor
            .apply_paste_link(
                PasteLinkChoice::Mention,
                "https://docs.example.com/a",
                Some("Ada"),
            )
            .map_err(|err| err.to_string())?;
        let plain = editor
            .apply_paste_link(
                PasteLinkChoice::PlainText,
                "https://docs.example.com/a",
                None,
            )
            .map_err(|err| err.to_string())?;
        let bookmark = editor
            .apply_paste_link(
                PasteLinkChoice::Bookmark,
                "https://docs.example.com/a",
                None,
            )
            .map_err(|err| err.to_string())?;
        let plain_text = text_of(&editor, &plain.block_id);
        if offers != "mention|bookmark|url|text"
            || mention.rendered != "mention:@Ada"
            || plain.rendered != "text:https://docs.example.com/a"
            || plain_text != "https://docs.example.com/a"
            || bookmark.remembered != PasteLinkChoice::Bookmark
        {
            return Err(format!(
                "offers {offers} mention {} plain {} text {plain_text} remembered {:?}",
                mention.rendered, plain.rendered, bookmark.remembered
            ));
        }
        let editor = Rc::new(RefCell::new(editor));
        let editor_cb = editor.clone();
        let weak = window.as_weak();
        bridge(&window).on_paste_again(move || {
            let value = {
                let mut editor = editor_cb.borrow_mut();
                match editor.apply_remembered_paste_link("https://docs.example.com/b") {
                    Ok(again) => format!(
                        "offers:mention|bookmark|url|text|mention:@Ada|plain:text:https://docs.example.com/a|again:{}:{}",
                        again.choice.as_str(),
                        again.rendered
                    ),
                    Err(err) => format!("error:{err}"),
                }
            };
            if let Some(window) = weak.upgrade() {
                window
                    .global::<central_shell::Sprint26Bridge>()
                    .set_cvs_blk_230_206(value.into());
            }
        });
        click_label(&window, "Sprint 26 paste again").await?;
        let shown = accessible_value(&window, "CVS.BLK.230.206.DSK")?;
        if shown != "offers:mention|bookmark|url|text|mention:@Ada|plain:text:https://docs.example.com/a|again:bookmark:bookmark:https://docs.example.com/b"
        {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}

/// Legacy proof (pre-sprint-48 synced block). Remapped ID is date mention in cvs_blk_sprint48.
pub fn sprint26_synced_block_surface() {
    drive(|window| async move {
        let mut store = SyncedBlockStore::new();
        let mut first = BlockTreeStateMachine::new();
        push(
            &mut first,
            "a",
            BlockKind::Paragraph {
                text: "Alpha".into(),
            },
        );
        first
            .publish_synced_block("a", "sync-1", &mut store)
            .map_err(|err| err.to_string())?;
        let mut second = BlockTreeStateMachine::new();
        let copy = second
            .insert_synced_block("sync-1", &store)
            .map_err(|err| err.to_string())?;
        first
            .edit_synced_block("a", "Alpha beta", &mut store)
            .map_err(|err| err.to_string())?;
        second
            .refresh_synced_blocks(&store)
            .map_err(|err| err.to_string())?;
        second
            .edit_synced_block(&copy.id, "Alpha beta gamma", &mut store)
            .map_err(|err| err.to_string())?;
        first
            .refresh_synced_blocks(&store)
            .map_err(|err| err.to_string())?;
        let left = text_of(&first, "a");
        let right = text_of(&second, &copy.id);
        let left_sync = first.sync_id_of("a").map_err(|err| err.to_string())?;
        let right_sync = second.sync_id_of(&copy.id).map_err(|err| err.to_string())?;
        let mut reloaded = {
            let bytes = first.to_automerge_bytes();
            BlockTreeStateMachine::from_automerge_bytes(&bytes).map_err(|err| err.to_string())?
        };
        reloaded
            .refresh_synced_blocks(&store)
            .map_err(|err| err.to_string())?;
        let reloaded_text = text_of(&reloaded, "a");
        if left != "Alpha beta gamma"
            || right != left
            || left_sync.as_deref() != Some("sync-1")
            || right_sync.as_deref() != Some("sync-1")
            || reloaded_text != left
        {
            return Err(format!("left {left} right {right} sync {left_sync:?}/{right_sync:?} reloaded {reloaded_text}"));
        }
        let value = format!("same:{left}|sync:sync-1|reloaded:{reloaded_text}");
        bridge(&window).set_cvs_blk_230_207(value.into());
        let shown = accessible_value(&window, "CVS.BLK.230.207.DSK")?;
        if shown != "same:Alpha beta gamma|sync:sync-1|reloaded:Alpha beta gamma" {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}

/// Legacy proof (pre-sprint-48 table multi-cell). Remapped acceptance is cvs_blk_230_208_table_multi_cell_actions.
pub fn sprint26_table_multi_cell_surface() {
    drive(|window| async move {
        let mut editor = BlockTreeStateMachine::new();
        push(
            &mut editor,
            "table",
            BlockKind::Table {
                headers: vec!["Name".into(), "Status".into()],
                rows: vec![
                    vec!["Ada".into(), "Open".into()],
                    vec!["Bea".into(), "Done".into()],
                ],
            },
        );
        editor
            .select_table_cells(
                "table",
                &[
                    CellPos { row: 0, col: 0 },
                    CellPos { row: 0, col: 1 },
                    CellPos { row: 1, col: 0 },
                ],
            )
            .map_err(|err| err.to_string())?;
        let copied = editor
            .copy_selected_cells("table")
            .map_err(|err| err.to_string())?;
        editor
            .color_selected_cells("table", "amber")
            .map_err(|err| err.to_string())?;
        editor
            .clear_selected_cells("table")
            .map_err(|err| err.to_string())?;
        let color = editor
            .cell_color("table", CellPos { row: 0, col: 0 })
            .map_err(|err| err.to_string())?;
        let cleared = editor
            .table_cell_text("table", CellPos { row: 0, col: 0 })
            .map_err(|err| err.to_string())?;
        let kept = editor
            .table_cell_text("table", CellPos { row: 1, col: 1 })
            .map_err(|err| err.to_string())?;
        let bea = editor
            .table_cell_text("table", CellPos { row: 2, col: 0 })
            .map_err(|err| err.to_string())?;
        if copied != "Name\tStatus\nAda"
            || color != "amber"
            || !cleared.is_empty()
            || kept != "Open"
            || bea != "Bea"
        {
            return Err(format!(
                "copy {copied:?} color {color} cleared {cleared:?} kept {kept} bea {bea}"
            ));
        }
        let editor = Rc::new(RefCell::new(editor));
        let editor_cb = editor.clone();
        let weak = window.as_weak();
        bridge(&window).on_move_cell(move || {
            let value = {
                let mut editor = editor_cb.borrow_mut();
                match (|| {
                    editor
                        .move_table_focus("table", CellMove::Right)
                        .map_err(|err| err.to_string())?;
                    let focus = editor
                        .move_table_focus("table", CellMove::Down)
                        .map_err(|err| err.to_string())?;
                    Ok::<_, String>(format!(
                        "copy:{}|color:amber|cleared:|kept:Open|bea:Bea|focus:{},{}",
                        escape_text("Name\tStatus\nAda"),
                        focus.row,
                        focus.col
                    ))
                })() {
                    Ok(value) => value,
                    Err(err) => format!("error:{err}"),
                }
            };
            if let Some(window) = weak.upgrade() {
                window
                    .global::<central_shell::Sprint26Bridge>()
                    .set_cvs_blk_230_208(value.into());
            }
        });
        click_label(&window, "Sprint 26 move cell").await?;
        let shown = accessible_value(&window, "CVS.BLK.230.208.DSK")?;
        if shown != "copy:Name\\tStatus\\nAda|color:amber|cleared:|kept:Open|bea:Bea|focus:1,1" {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.230.209.DSK`
pub fn cvs_blk_230_209() {
    drive(|window| async move {
        let mut editor = BlockTreeStateMachine::new();
        push(
            &mut editor,
            "card",
            BlockKind::LinkCard {
                target_object_id: "obj-page".into(),
                title: "Spec".into(),
                style: LinkCardStyle::Card,
            },
        );
        let preview = "a".repeat(90);
        let facts = LinkTargetFacts {
            description: "A specification for the page".into(),
            type_name: "Page".into(),
            preview: preview.clone(),
        };
        let description = editor
            .show_link_card("card", LinkCardFace::Description, &facts)
            .map_err(|err| err.to_string())?;
        let type_name = editor
            .show_link_card("card", LinkCardFace::Type, &facts)
            .map_err(|err| err.to_string())?;
        let short = editor
            .show_link_card("card", LinkCardFace::Preview, &facts)
            .map_err(|err| err.to_string())?;
        let expected_preview = format!("{}…", "a".repeat(80));
        if description != "A specification for the page"
            || type_name != "Page"
            || short != expected_preview
        {
            return Err(format!(
                "description {description} type {type_name} preview {short}"
            ));
        }
        let value = format!("description:{description}|type:{type_name}|preview:{short}");
        bridge(&window).set_cvs_blk_230_209(value.into());
        let shown = accessible_value(&window, "CVS.BLK.230.209.DSK")?;
        if shown
            != format!(
                "description:A specification for the page|type:Page|preview:{expected_preview}"
            )
        {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.230.101.DSK`
pub fn cvs_blk_230_101() {
    drive(|window| async move {
        let mut editor = BlockTreeStateMachine::new();
        push(
            &mut editor,
            "energy",
            BlockKind::Heading {
                level: 1,
                text: "Energy $E=mc^2$".into(),
            },
        );
        push(
            &mut editor,
            "callout",
            BlockKind::Callout {
                text: "Math".into(),
                tone: "note".into(),
            },
        );
        editor
            .nest_blocks(
                "callout",
                vec![BlockNode::with_id(
                    "force",
                    BlockKind::Heading {
                        level: 2,
                        text: "Force $a^2$".into(),
                    },
                )],
            )
            .map_err(|err| err.to_string())?;
        editor
            .set_block_collapsed("callout", true)
            .map_err(|err| err.to_string())?;
        push(
            &mut editor,
            "link",
            BlockKind::LinkCard {
                target_object_id: "obj-energy".into(),
                title: "See $E=mc^2$".into(),
                style: LinkCardStyle::Text,
            },
        );
        let rail = editor
            .table_of_contents_rail()
            .map_err(|err| err.to_string())?;
        let energy = rail
            .iter()
            .find(|entry| entry.block_id == "energy")
            .ok_or("missing energy heading")?;
        let force = rail
            .iter()
            .find(|entry| entry.block_id == "force")
            .ok_or("missing nested heading")?;
        let link = editor
            .link_title_math("link")
            .map_err(|err| err.to_string())?;
        if energy.title != "Energy E=mc²"
            || energy.inside_collapsed
            || force.title != "Force a²"
            || !force.inside_collapsed
            || link != "See E=mc²"
        {
            return Err(format!(
                "energy {} nested {} collapsed {} link {link}",
                energy.title, force.title, force.inside_collapsed
            ));
        }
        let value = format!(
            "toc:{}|nested:{}:collapsed|link:{link}",
            energy.title, force.title
        );
        bridge(&window).set_cvs_blk_230_101(value.into());
        let shown = accessible_value(&window, "CVS.BLK.230.101.DSK")?;
        if shown != "toc:Energy E=mc²|nested:Force a²:collapsed|link:See E=mc²" {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.230.401.DSK`
pub fn cvs_blk_230_401() {
    drive(|window| async move {
        let matrix = format!(
            "safe:{}|javascript:{}|http:{}|credentials:{}|ip:{}|puny:{}",
            address_token("https://docs.example.com/guide"),
            address_token("javascript:alert(1)"),
            address_token("http://docs.example.com/a"),
            address_token("https://ada:secret@docs.example.com/a"),
            address_token("https://203.0.113.10/path"),
            address_token("https://xn--pple-43d.com/login")
        );
        if matrix
            != "safe:open|javascript:scheme:closed|http:unencrypted:closed|credentials:credentials:closed|ip:address:closed|puny:punycode:closed"
        {
            return Err(format!("matrix {matrix}"));
        }
        let weak = window.as_weak();
        bridge(&window).on_open_address(move || {
            let open = open_web_address("javascript:alert(1)");
            let value = format!(
                "safe:open|javascript:scheme:closed|http:unencrypted:closed|credentials:credentials:closed|ip:address:closed|puny:punycode:closed|click:{}:{}",
                open.warning,
                if open.opened { "opened" } else { "closed" }
            );
            if let Some(window) = weak.upgrade() {
                window
                    .global::<central_shell::Sprint26Bridge>()
                    .set_cvs_blk_230_401(value.into());
            }
        });
        let weak = window.as_weak();
        bridge(&window).on_confirm_address(move || {
            let open = confirm_unsafe_address("javascript:alert(1)");
            let value = format!(
                "safe:open|javascript:scheme:closed|http:unencrypted:closed|credentials:credentials:closed|ip:address:closed|puny:punycode:closed|click:{}:{}",
                open.warning,
                if open.opened { "opened" } else { "closed" }
            );
            if let Some(window) = weak.upgrade() {
                window
                    .global::<central_shell::Sprint26Bridge>()
                    .set_cvs_blk_230_401(value.into());
            }
        });
        bridge(&window).set_cvs_blk_230_401(matrix.into());
        click_label(&window, "Sprint 26 open address").await?;
        let warned = accessible_value(&window, "CVS.BLK.230.401.DSK")?;
        if !warned.ends_with("|click:scheme:closed") {
            return Err(format!("open did not warn: {warned}"));
        }
        click_label(&window, "Sprint 26 confirm address").await?;
        let shown = accessible_value(&window, "CVS.BLK.230.401.DSK")?;
        if shown != "safe:open|javascript:scheme:closed|http:unencrypted:closed|credentials:credentials:closed|ip:address:closed|puny:punycode:closed|click:scheme:opened"
        {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}

fn address_token(address: &str) -> String {
    let open = open_web_address(address);
    if open.opened {
        "open".to_string()
    } else {
        format!("{}:closed", open.warning)
    }
}

/// Dewey: `CVS.BLK.010.101.DSK`
pub fn cvs_blk_010_101() {
    drive(|window| async move {
        let mut editor = BlockTreeStateMachine::new();
        push(
            &mut editor,
            "visible",
            BlockKind::Heading {
                level: 1,
                text: "Visible".into(),
            },
        );
        push(
            &mut editor,
            "box",
            BlockKind::Toggle {
                summary: "Box".into(),
                body: String::new(),
                open: false,
            },
        );
        editor
            .nest_blocks(
                "box",
                vec![BlockNode::with_id(
                    "buried",
                    BlockKind::Heading {
                        level: 2,
                        text: "Buried".into(),
                    },
                )],
            )
            .map_err(|err| err.to_string())?;
        editor
            .set_block_collapsed("box", true)
            .map_err(|err| err.to_string())?;
        let rail = editor
            .table_of_contents_rail()
            .map_err(|err| err.to_string())?;
        let visible = rail.iter().find(|entry| entry.block_id == "visible");
        let buried = rail.iter().find(|entry| entry.block_id == "buried");
        match (visible, buried) {
            (Some(visible), Some(buried))
                if visible.title == "Visible"
                    && !visible.inside_collapsed
                    && buried.title == "Buried"
                    && buried.inside_collapsed => {}
            _ => return Err(format!("rail {rail:?}")),
        }
        let editor = Rc::new(RefCell::new(editor));
        let editor_cb = editor.clone();
        let weak = window.as_weak();
        bridge(&window).on_jump_toc(move || {
            let value = {
                let mut editor = editor_cb.borrow_mut();
                match editor.jump_toc_rail("buried") {
                    Ok(entry) => {
                        let open = toggle_open(&editor, "box");
                        let collapsed = editor.block_is_collapsed("box").unwrap_or(true);
                        format!(
                            "visible:Visible:open|buried:Buried:collapsed|jump:{}:{}:{}",
                            entry.block_id,
                            if entry.inside_collapsed {
                                "collapsed"
                            } else {
                                "open"
                            },
                            if open && !collapsed {
                                "opened"
                            } else {
                                "stuck"
                            }
                        )
                    }
                    Err(err) => format!("error:{err}"),
                }
            };
            if let Some(window) = weak.upgrade() {
                window
                    .global::<central_shell::Sprint26Bridge>()
                    .set_cvs_blk_010_101(value.into());
            }
        });
        click_label(&window, "Sprint 26 jump").await?;
        let shown = accessible_value(&window, "CVS.BLK.010.101.DSK")?;
        if shown != "visible:Visible:open|buried:Buried:collapsed|jump:buried:open:opened" {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}

/// Surface retained from sprint 26; Dewey `CVS.BLK.220.203.DSK` is owned by
/// `cvs_blk_220_203_inline_view_local_copy` (sprint 52).
pub fn sprint26_inline_query_local_views_surface() {
    drive(|window| async move {
        let dir = tempfile::tempdir().map_err(|err| err.to_string())?;
        let vault = VaultManager::init_or_load(dir.path()).map_err(|err| err.to_string())?;
        let space = "space-personal-vault";
        let capability = QueryCapability::Owner;
        let page = vault
            .create_object(space, ObjectType::Page, "Host", None)
            .map_err(|err| err.to_string())?;
        let query = vault
            .create_object(space, ObjectType::Query, "Open tasks", None)
            .map_err(|err| err.to_string())?;
        vault
            .set_query_rules(&query.id, &[rule("status", "open")])
            .map_err(|err| err.to_string())?;
        let view = vault
            .save_shared_view(
                space,
                None,
                "Board",
                &[],
                &[],
                &["title".into(), "status".into()],
            )
            .map_err(|err| err.to_string())?;
        vault
            .set_typed_property(
                &view.view_id,
                "layout",
                PropertyValue::Text("board".into()),
                true,
            )
            .map_err(|err| err.to_string())?;
        vault
            .attach_query_view(&query.id, &view.view_id)
            .map_err(|err| err.to_string())?;
        let placed = vault
            .place_inline_query(&page.id, &query.id, &capability)
            .map_err(|err| err.to_string())?;
        if placed.source_name != "Open tasks"
            || placed.views.len() != 1
            || placed.views[0].columns != ["title", "status"]
            || placed.views[0].layout != "board"
            || placed.views[0].local_id == view.view_id
        {
            return Err(format!("place failed {:?}", placed.views));
        }
        vault
            .update_object_title(&query.id, "All tasks")
            .map_err(|err| err.to_string())?;
        vault
            .set_query_rules(&query.id, &[rule("status", "done")])
            .map_err(|err| err.to_string())?;
        let synced = vault
            .read_inline_query(&page.id, &capability)
            .map_err(|err| err.to_string())?;
        if synced.source_name != "All tasks" || rule_text(&synced.rules) != "status=eq:done" {
            return Err(format!(
                "name {} rules {}",
                synced.source_name,
                rule_text(&synced.rules)
            ));
        }
        let local_id = synced.views[0].local_id.clone();
        vault
            .update_local_inline_view(&page.id, &local_id, "list", &["title".into()], &capability)
            .map_err(|err| err.to_string())?;
        let source_view = vault
            .read_shared_view(&view.view_id)
            .map_err(|err| err.to_string())?;
        if source_view.columns != ["title", "status"] {
            return Err(format!("source view changed {:?}", source_view.columns));
        }
        vault
            .save_shared_view(
                space,
                Some(&view.view_id),
                "Board",
                &[],
                &[],
                &["title".into(), "status".into(), "owner".into()],
            )
            .map_err(|err| err.to_string())?;
        let snap = vault
            .sync_inline_query_source(
                &page.id,
                "Inbox",
                &[rule("status", "later-rule")],
                &capability,
            )
            .map_err(|err| err.to_string())?;
        let queries = vault
            .query_objects(space, Some(&ObjectType::Query), &[], Some(&capability))
            .map_err(|err| err.to_string())?;
        let source = queries
            .iter()
            .find(|doc| doc.id == query.id)
            .ok_or("source query missing from query_objects")?;
        let page_doc = vault
            .get_object(&page.id)
            .map_err(|err| err.to_string())?
            .ok_or("page missing")?;
        let raw = page_doc
            .public_properties
            .get(INLINE_QUERY_VIEWS_KEY)
            .and_then(PropertyValue::as_text)
            .unwrap_or("")
            .to_string();
        let source_layout = vault
            .get_object(&view.view_id)
            .map_err(|err| err.to_string())?
            .ok_or("view missing")?
            .public_properties
            .get("layout")
            .and_then(PropertyValue::as_text)
            .unwrap_or("")
            .to_string();
        let source_columns = vault
            .read_shared_view(&view.view_id)
            .map_err(|err| err.to_string())?
            .columns
            .join(",");
        if source.title() != "Inbox"
            || snap.source_name != "Inbox"
            || rule_text(&snap.rules) != "status=eq:later-rule"
            || snap.views[0].layout != "list"
            || snap.views[0].columns != ["title"]
            || snap.views[0].name != "Board"
            || source_layout != "board"
            || source_columns != "title,status,owner"
            || raw.contains("later-rule")
            || raw.contains("Inbox")
            || page_doc.public_properties.contains_key("query_rules")
        {
            return Err(format!(
                "name {} rules {} local {:?} source {source_layout}/{source_columns} raw {raw}",
                snap.source_name,
                rule_text(&snap.rules),
                snap.views
            ));
        }
        let value = format!(
            "name:{}|rules:{}|local:{}:{}:{}:{}|source-layout:{source_layout}|source-columns:{source_columns}",
            snap.source_name,
            rule_text(&snap.rules),
            snap.views[0].local_id,
            snap.views[0].layout,
            snap.views[0].columns.join(","),
            snap.views[0].name
        );
        bridge(&window).set_cvs_blk_220_203(value.clone().into());
        let shown = accessible_value(&window, "CVS.BLK.220.203.DSK")?;
        let expected = format!(
            "name:Inbox|rules:status=eq:later-rule|local:{}:list:title:Board|source-layout:board|source-columns:title,status,owner",
            snap.views[0].local_id
        );
        if shown != expected || snap.views[0].local_id != format!("local:{}", view.view_id) {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}

fn rule(key: &str, value: &str) -> FilterPredicate {
    FilterPredicate {
        property_key: key.to_string(),
        operator: FilterOperator::Eq,
        value: PropertyValue::Text(value.to_string()),
    }
}

fn rule_text(rules: &[FilterPredicate]) -> String {
    rules
        .iter()
        .map(|rule| {
            let operator = match rule.operator {
                FilterOperator::Eq => "eq",
                FilterOperator::NotEq => "neq",
                FilterOperator::Contains => "contains",
                FilterOperator::Gt => "gt",
                FilterOperator::Lt => "lt",
                FilterOperator::Gte => "gte",
                FilterOperator::Lte => "lte",
            };
            let value = rule.value.as_text().unwrap_or("");
            format!("{}={operator}:{value}", rule.property_key)
        })
        .collect::<Vec<_>>()
        .join("&")
}

/// Dewey: `CVS.SCM.220.205.DSK`
pub fn cvs_scm_220_205() {
    drive(|window| async move {
        let dir = tempfile::tempdir().map_err(|err| err.to_string())?;
        let vault = VaultManager::init_or_load(dir.path()).map_err(|err| err.to_string())?;
        let space = "space-personal-vault";
        let template = vault
            .create_type_template(space, "note", "storage-name", BTreeMap::new(), false)
            .map_err(|err| err.to_string())?;
        vault
            .set_typed_property(
                &template.id,
                "notes",
                PropertyValue::Text("bring-me".into()),
                true,
            )
            .map_err(|err| err.to_string())?;
        vault
            .set_template_label(&template.id, "Weekly review", "")
            .map_err(|err| err.to_string())?;
        let blank = vault
            .create_object_from_labeled_template(space, &template.id)
            .map_err(|err| err.to_string())?;
        vault
            .set_template_label(&template.id, "Weekly review", "Daily note")
            .map_err(|err| err.to_string())?;
        let named = vault
            .create_object_from_labeled_template(space, &template.id)
            .map_err(|err| err.to_string())?;
        let stored = vault
            .get_object(&template.id)
            .map_err(|err| err.to_string())?
            .ok_or("template missing")?;
        let picker = vault
            .template_picker(space, "note", &QueryCapability::Owner)
            .map_err(|err| err.to_string())?;
        let row = picker
            .iter()
            .find(|row| row.id == template.id)
            .ok_or("picker missed the template")?;
        let blank_notes = blank
            .public_properties
            .get("notes")
            .and_then(PropertyValue::as_text)
            .unwrap_or("");
        if stored.title() != "storage-name"
            || row.label != "Weekly review"
            || row.inherited_name != "Daily note"
            || blank.title() != ""
            || named.title() != "Daily note"
            || blank.title() == row.label
            || named.title() == stored.title()
            || blank_notes != "bring-me"
            || blank.public_properties.contains_key(TEMPLATE_LABEL_KEY)
            || blank
                .public_properties
                .get(SOURCE_TEMPLATE_ID_KEY)
                .and_then(PropertyValue::as_text)
                != Some(template.id.as_str())
        {
            return Err(format!(
                "stored {} label {} blank '{}' named '{}' notes {blank_notes}",
                stored.title(),
                row.label,
                blank.title(),
                named.title()
            ));
        }
        let value = format!(
            "label:{}|stored:{}|blank-title:{}|named-title:{}|copied:{blank_notes}",
            row.label,
            stored.title(),
            blank.title(),
            named.title()
        );
        bridge(&window).set_cvs_scm_220_205(value.into());
        let shown = accessible_value(&window, "CVS.SCM.220.205.DSK")?;
        if shown != "label:Weekly review|stored:storage-name|blank-title:|named-title:Daily note|copied:bring-me"
        {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.SCM.400.102.DSK`
pub fn cvs_scm_400_102() {
    drive(|window| async move {
        let dir = tempfile::tempdir().map_err(|err| err.to_string())?;
        let vault = Arc::new(Mutex::new(
            VaultManager::init_or_load(dir.path()).map_err(|err| err.to_string())?,
        ));
        {
            let vault = vault.lock().map_err(|err| err.to_string())?;
            vault
                .create_type_template(
                    "space-personal-vault",
                    "note",
                    "Weekly",
                    BTreeMap::new(),
                    false,
                )
                .map_err(|err| err.to_string())?;
        }
        let vault_cb = vault.clone();
        let weak = window.as_weak();
        bridge(&window).on_use_blank(move || {
            let value = (|| {
                let vault = vault_cb.lock().map_err(|err| err.to_string())?;
                let edit = vault
                    .set_template_label(BLANK_TEMPLATE_START, "Nope", "")
                    .err()
                    .map(|err| err.to_string())
                    .unwrap_or_default();
                let created = vault
                    .create_from_picker_row("space-personal-vault", "note", BLANK_TEMPLATE_START)
                    .map_err(|err| err.to_string())?;
                let picker = vault
                    .template_picker("space-personal-vault", "note", &QueryCapability::Owner)
                    .map_err(|err| err.to_string())?;
                let templates = vault
                    .list_type_templates("space-personal-vault", "note", &QueryCapability::Owner)
                    .map_err(|err| err.to_string())?;
                let ghost = vault
                    .get_object(BLANK_TEMPLATE_START)
                    .map_err(|err| err.to_string())?;
                let first = picker.first().ok_or("picker was empty")?;
                let stamp = created
                    .public_properties
                    .get(SOURCE_TEMPLATE_ID_KEY)
                    .and_then(PropertyValue::as_text)
                    .unwrap_or("none");
                if !edit.contains("not an editable template")
                    || first.id != BLANK_TEMPLATE_START
                    || first.label != "Blank"
                    || first.editable
                    || created.title() != ""
                    || stamp != "none"
                    || templates.len() != 1
                    || ghost.is_some()
                    || picker.len() != 2
                {
                    return Err(format!(
                        "edit {edit} first {}/{} editable {} title '{}' stamp {stamp} templates {} ghost {}",
                        first.id,
                        first.label,
                        first.editable,
                        created.title(),
                        templates.len(),
                        ghost.is_some()
                    ));
                }
                Ok(format!(
                    "first:{}:{}:editable=false|edit:rejected|created:{}|stamp:{stamp}|templates:{}",
                    first.id,
                    first.label,
                    created.title(),
                    templates.len()
                ))
            })();
            if let Some(window) = weak.upgrade() {
                let text = value.unwrap_or_else(|err| format!("error:{err}"));
                window
                    .global::<central_shell::Sprint26Bridge>()
                    .set_cvs_scm_400_102(text.into());
            }
        });
        click_label(&window, "Sprint 26 blank start").await?;
        let shown = accessible_value(&window, "CVS.SCM.400.102.DSK")?;
        if shown != "first:blank:Blank:editable=false|edit:rejected|created:|stamp:none|templates:1"
        {
            return Err(format!("label was {shown}"));
        }
        Ok(())
    });
}
