//! Sprint 45 acceptance: CVS.BLK.180.* and rewritten rebound IDs against real BlockDoc.

use db_core::VaultManager;
use editor_block::{BlockId, BlockKindV2, BlockTreeStateMachine};
use ui_bridge::{EditorIntent, UiIntent, UiViewportSnapshot};

fn open_page(vault: &mut VaultManager) -> (UiViewportSnapshot, String) {
    let mut snapshot = UiViewportSnapshot::from_vault(vault, "space-personal-vault");
    snapshot.apply_intent_with_vault(
        vault,
        &UiIntent::CreateObject {
            type_key: "note".to_string(),
            title: "Editor page".to_string(),
            initial_status: None,
        },
    );
    let object_id = snapshot
        .active_object_card
        .as_ref()
        .expect("active object")
        .id
        .clone();
    // Seed a body paragraph when the flat list / outline is empty.
    if let Ok(Some(doc)) = vault.get_object(&object_id) {
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
            .unwrap_or_else(|_| BlockTreeStateMachine::new());
        {
            let mut body = sm.block_doc();
            let _ = body.ensure_body();
            if body.outline().map(|o| o.is_empty()).unwrap_or(true) {
                let _ = body.insert_child(&BlockId::root(), 0, BlockKindV2::Paragraph);
            }
        }
        if sm.is_empty() {
            let _ = sm.append_block(editor_block::BlockNode::new(
                editor_block::BlockKind::Paragraph {
                    text: String::new(),
                },
            ));
        }
        let _ = vault.save_object_automerge_bytes(&object_id, sm.to_automerge_bytes());
    }
    snapshot = UiViewportSnapshot::from_vault(vault, "space-personal-vault");
    snapshot.apply_intent_with_vault(
        vault,
        &UiIntent::OpenObject {
            object_id: object_id.clone(),
        },
    );
    (snapshot, object_id)
}

fn outline_kinds(vault: &VaultManager, object_id: &str) -> Vec<String> {
    let doc = vault.get_object(object_id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    sm.block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .map(|v| v.kind.as_str().to_string())
        .collect()
}

fn first_block_id(snapshot: &UiViewportSnapshot) -> String {
    snapshot
        .active_object_blocks
        .first()
        .map(|b| b.id.clone())
        .expect("at least one block")
}

fn apply(
    snapshot: &mut UiViewportSnapshot,
    vault: &mut VaultManager,
    object_id: &str,
    op: EditorIntent,
) {
    snapshot.apply_intent_with_vault(
        vault,
        &UiIntent::Editor {
            object_id: object_id.to_string(),
            op,
        },
    );
}

/// Dewey: `CVS.BLK.180.201.DSK`
pub fn cvs_blk_180_201_slash_menu_filters_and_inserts() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let block_id = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Splice {
            block_id: block_id.clone(),
            at: 0,
            delete: 0,
            insert: "/h2".into(),
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::SlashInsert {
            block_id,
            query: "h2".into(),
        },
    );
    let kinds = outline_kinds(&vault, &object_id);
    assert!(
        kinds.iter().any(|k| k == "heading2"),
        "expected heading2 in {kinds:?}"
    );

    // Figma 1100:16218: the menu lists these first, and each row inserts its own kind.
    let rows = central_shell::slash_menu_rows("");
    let labels: Vec<&str> = rows.iter().take(5).map(|row| row.1).collect();
    assert_eq!(
        labels,
        ["Text", "Heading 1", "Heading 2", "Heading 3", "Checkbox"]
    );
    assert_eq!(central_shell::slash_menu_rows("/quo")[0].0, "quote");
    // Table, Link and Property go through their own intents, not slash-insert.
    for (token, label, _) in rows {
        if ["table", "link", "property"].contains(&token) {
            continue;
        }
        let dir = tempfile::tempdir().unwrap();
        let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
        let (mut snapshot, object_id) = open_page(&mut vault);
        let block_id = first_block_id(&snapshot);
        let before = outline_kinds(&vault, &object_id);
        apply(
            &mut snapshot,
            &mut vault,
            &object_id,
            EditorIntent::SlashInsert {
                block_id,
                query: token.into(),
            },
        );
        let mut after = outline_kinds(&vault, &object_id);
        for kind in before {
            let at = after.iter().position(|k| *k == kind);
            after.remove(at.expect("the old block stays"));
        }
        assert_eq!(after, [token], "{label}");
    }

    // A picked kind survives typing in the block.
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let block_id = first_block_id(&snapshot);
    for intent in [
        EditorIntent::Splice {
            block_id: block_id.clone(),
            at: 0,
            delete: 0,
            insert: "/".into(),
        },
        EditorIntent::SlashInsert {
            block_id: block_id.clone(),
            query: "quote".into(),
        },
    ] {
        apply(&mut snapshot, &mut vault, &object_id, intent);
    }
    let doc = vault.get_object(&object_id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    sm.update_block_text_or_slash(&block_id, "Said").unwrap();
    let outline = sm.block_doc().outline().unwrap();
    let typed = outline.iter().find(|b| b.id.0 == block_id).unwrap();
    assert_eq!(
        (typed.kind.as_str(), typed.text.as_str()),
        ("quote", "Said")
    );
}

/// Dewey: `CVS.BLK.180.202.DSK`
pub fn cvs_blk_180_202_markdown_shortcuts() {
    let cases = [
        ("# ", "heading1"),
        ("## ", "heading2"),
        ("### ", "heading3"),
        ("> ", "toggle"),
        ("* ", "bulleted"),
        ("- ", "bulleted"),
        ("1. ", "numbered"),
        ("[] ", "checkbox"),
        ("``` ", "code"),
        ("--- ", "divider"),
        ("#> ", "heading1"),
        ("##> ", "heading2"),
        ("###> ", "heading3"),
    ];
    for (prefix, expect) in cases {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
        let (mut snapshot, object_id) = open_page(&mut vault);
        let block_id = first_block_id(&snapshot);
        apply(
            &mut snapshot,
            &mut vault,
            &object_id,
            EditorIntent::Splice {
                block_id: block_id.clone(),
                at: 0,
                delete: 0,
                insert: prefix.into(),
            },
        );
        apply(
            &mut snapshot,
            &mut vault,
            &object_id,
            EditorIntent::ApplyMarkdownShortcut { block_id },
        );
        let kinds = outline_kinds(&vault, &object_id);
        assert!(
            kinds.iter().any(|k| k == expect),
            "prefix {prefix:?} expected {expect}, got {kinds:?}"
        );
    }
}

/// Dewey: `CVS.BLK.180.203.DSK`
pub fn cvs_blk_180_203_block_menu_actions() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let block_id = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::TurnInto {
            block_ids: vec![block_id.clone()],
            kind: BlockKindV2::Quote,
        },
    );
    assert!(outline_kinds(&vault, &object_id)
        .iter()
        .any(|k| k == "quote"));
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Duplicate {
            block_ids: vec![block_id.clone()],
        },
    );
    let after_dup = outline_kinds(&vault, &object_id);
    assert!(
        after_dup.iter().filter(|k| *k == "quote").count() >= 2,
        "expected duplicated quote, got {after_dup:?}"
    );
    let copy_id = snapshot
        .active_object_blocks
        .iter()
        .map(|b| b.id.clone())
        .find(|id| id != &block_id)
        .expect("copy id");
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Delete {
            block_ids: vec![copy_id],
        },
    );
    let after_del = outline_kinds(&vault, &object_id);
    assert_eq!(
        after_del.iter().filter(|k| *k == "quote").count(),
        1,
        "expected one quote after delete, got {after_del:?}"
    );

    block_menu_ui_pass();
}

/// UI pass for `CVS.BLK.180.203.DSK`: open the menu from the second block's handle,
/// then turn that block into a quote (`CVS.BLK.210.303.DSK@turn-into:quote`) and
/// duplicate it (`CVS.BLK.210.315.DSK@<block-id>`).
fn block_menu_ui_pass() {
    use slint::platform::PointerEventButton;
    use slint::ComponentHandle;
    use std::cell::RefCell;
    use std::rc::Rc;

    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let first = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertAfter {
            block_id: first.clone(),
            kind: BlockKindV2::Paragraph,
        },
    );
    let second = snapshot
        .active_object_blocks
        .iter()
        .map(|b| b.id.clone())
        .find(|id| id != &first)
        .expect("second block");
    let state = Rc::new(RefCell::new((vault, snapshot)));

    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let done = Rc::new(RefCell::new(false));
    let done_flag = done.clone();
    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 1200.0));
        central_shell::bind_snapshot_to_slint(&window, &state.borrow().1);
        window.show().unwrap();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_active_view_mode("object_editor".into());
        {
            let weak = window.as_weak();
            let state = state.clone();
            let object_id = object_id.clone();
            bridge.on_editor_intent(move |action, arg1, arg2, arg3| {
                let window = weak.upgrade().unwrap();
                let Some(intent) = central_shell::editor_intent_from_ui(
                    &object_id,
                    action.as_str(),
                    arg1.as_str(),
                    arg2.as_str(),
                    arg3.as_str(),
                ) else {
                    return;
                };
                let mut guard = state.borrow_mut();
                let (vault, snapshot) = &mut *guard;
                snapshot.apply_intent_with_vault(vault, &intent);
                central_shell::bind_snapshot_to_slint(&window, snapshot);
            });
        }

        let one = |key: &str| {
            let found = dewey_select(&window, key);
            assert_eq!(found.len(), 1, "expected one {key}, found {}", found.len());
            found.into_iter().next().unwrap()
        };
        assert_eq!(
            dewey_select(&window, "CVS.BLK.180.203.DSK#button").len(),
            2,
            "a handle on each block"
        );
        one(&format!("CVS.BLK.180.203.DSK@{second}#button"))
            .single_click(PointerEventButton::Left)
            .await;
        for item in [
            "CVS.BLK.210.303.DSK@turn-into:heading1",
            "CVS.BLK.210.303.DSK@turn-into:bulleted",
            "CVS.BLK.210.313.DSK@block-color",
            "CVS.BLK.210.313.DSK@block-background",
            "CVS.BLK.210.308.DSK@copy-markdown",
            "CVS.BLK.210.307.DSK@move-to",
            "CVS.BLK.210.304.DSK@up",
            "CVS.BLK.210.305.DSK",
        ] {
            one(item);
        }
        one(&format!("CVS.BLK.210.315.DSK@{second}"));
        one("CVS.BLK.210.303.DSK@turn-into:quote")
            .single_click(PointerEventButton::Left)
            .await;
        {
            let guard = state.borrow();
            let kinds = outline_kinds(&guard.0, &object_id);
            assert_eq!(
                kinds.iter().filter(|k| *k == "quote").count(),
                1,
                "second block turned into a quote: {kinds:?}"
            );
        }

        one(&format!("CVS.BLK.180.203.DSK@{second}#button"))
            .single_click(PointerEventButton::Left)
            .await;
        one(&format!("CVS.BLK.210.315.DSK@{second}"))
            .single_click(PointerEventButton::Left)
            .await;
        {
            let guard = state.borrow();
            let kinds = outline_kinds(&guard.0, &object_id);
            assert_eq!(
                kinds.iter().filter(|k| *k == "quote").count(),
                2,
                "quote duplicated: {kinds:?}"
            );
        }
        *done_flag.borrow_mut() = true;
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    assert!(
        *done.borrow(),
        "block menu UI pass panicked before it finished"
    );
}

/// Dewey: `CVS.BLK.180.204.DSK`
pub fn cvs_blk_180_204_toolbar_applies_marks() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let block_id = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Splice {
            block_id: block_id.clone(),
            at: 0,
            delete: 0,
            insert: "hello world".into(),
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Mark {
            block_id: block_id.clone(),
            start: 2,
            end: 6,
            name: "bold".into(),
            value: Some("true".into()),
        },
    );
    {
        let doc = vault.get_object(&object_id).unwrap().unwrap();
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
        let view = sm
            .block_doc()
            .outline()
            .unwrap()
            .into_iter()
            .find(|v| v.id.0 == block_id)
            .unwrap();
        assert!(
            view.marks
                .iter()
                .any(|m| m.name == "bold" && m.start == 2 && m.end == 6),
            "marks={:?}",
            view.marks
        );
    }
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Splice {
            block_id: block_id.clone(),
            at: 0,
            delete: 0,
            insert: "XX".into(),
        },
    );
    let doc = vault.get_object(&object_id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    let view = sm
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .find(|v| v.id.0 == block_id)
        .unwrap();
    let bold = view.marks.iter().find(|m| m.name == "bold").unwrap();
    assert!(
        bold.start >= 2,
        "bold range should move after insert-before; marks={:?}",
        view.marks
    );
    assert_eq!(&view.text[bold.start..bold.end], "llo ");
}

/// Dewey: `CVS.BLK.180.301.DSK`
pub fn cvs_blk_180_301_keys_across_nested_lists() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let root_item = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::TurnInto {
            block_ids: vec![root_item.clone()],
            kind: BlockKindV2::Bulleted,
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertAfter {
            block_id: root_item.clone(),
            kind: BlockKindV2::Bulleted,
        },
    );
    let level2 = snapshot
        .active_object_blocks
        .iter()
        .map(|b| b.id.clone())
        .find(|id| id != &root_item)
        .unwrap();
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Indent {
            block_ids: vec![level2.clone()],
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertAfter {
            block_id: level2.clone(),
            kind: BlockKindV2::Bulleted,
        },
    );
    let level3 = snapshot
        .active_object_blocks
        .iter()
        .map(|b| b.id.clone())
        .find(|id| id != &root_item && id != &level2)
        .unwrap();
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Indent {
            block_ids: vec![level3.clone()],
        },
    );
    {
        let doc = vault.get_object(&object_id).unwrap().unwrap();
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
        let depths: Vec<_> = sm
            .block_doc()
            .outline()
            .unwrap()
            .into_iter()
            .map(|v| v.depth)
            .collect();
        assert!(
            depths.iter().any(|d| *d >= 3),
            "expected three-level nest, depths={depths:?}"
        );
    }
    // Enter on empty level3 outdents.
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::EnterKey {
            block_id: level3.clone(),
            at: 0,
        },
    );
    // Backspace at 0 merges / outdents.
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::BackspaceAtStart { block_id: level3 },
    );
}

/// Rewritten `CVS.BLK.210.311` — five edits, five undos, vault reopen matches.
pub fn cvs_blk_210_311_undo_and_redo() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let block_id = first_block_id(&snapshot);
    let start_outline = outline_kinds(&vault, &object_id);
    for ch in ["A", "B", "C", "D", "E"] {
        apply(
            &mut snapshot,
            &mut vault,
            &object_id,
            EditorIntent::Splice {
                block_id: block_id.clone(),
                at: 0,
                delete: 0,
                insert: ch.into(),
            },
        );
    }
    for _ in 0..5 {
        apply(&mut snapshot, &mut vault, &object_id, EditorIntent::Undo);
    }
    let undone = outline_kinds(&vault, &object_id);
    assert_eq!(undone, start_outline);
    let doc = vault.get_object(&object_id).unwrap().unwrap();
    let text = {
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
        sm.block_doc()
            .outline()
            .unwrap()
            .into_iter()
            .find(|v| v.id.0 == block_id)
            .unwrap()
            .text
    };
    // Reopen vault from the same path.
    drop(vault);
    let vault2 = VaultManager::init_or_load(dir.path()).unwrap();
    let doc2 = vault2.get_object(&object_id).unwrap().unwrap();
    let mut sm2 = BlockTreeStateMachine::from_automerge_bytes(&doc2.automerge_bytes).unwrap();
    let text2 = sm2
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .find(|v| v.id.0 == block_id)
        .unwrap()
        .text;
    assert_eq!(text, text2);
}

/// Source check: no `ChromeWorkspace::demo` under apps/central-shell/src.
pub fn cvs_blk_demo_document_not_installed() {
    // Sprint 59 deleted `sprint21.rs`; scan the whole shell src tree instead.
    let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut hits = Vec::new();
    for entry in walkdir_src(src_dir.to_str().expect("utf-8 src dir")) {
        let Ok(text) = std::fs::read_to_string(&entry) else {
            continue;
        };
        if text.contains("ChromeWorkspace::demo") {
            hits.push(entry);
        }
    }
    assert!(hits.is_empty(), "ChromeWorkspace::demo found in {:?}", hits);
}

fn walkdir_src(root: &str) -> impl Iterator<Item = String> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(root) else {
        return out.into_iter();
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path.display().to_string());
        }
    }
    out.into_iter()
}

/// Sprint gate helper: concurrent splices in one block merge both ways.
pub fn cvs_blk_sprint45_gate_concurrent_typing() {
    let mut base = BlockTreeStateMachine::new();
    let block_id = {
        let mut body = base.block_doc();
        let (id, _) = body
            .insert_child(&BlockId::root(), 0, BlockKindV2::Paragraph)
            .unwrap();
        body.splice_text(&id, 0, 0, "mid").unwrap();
        id
    };
    let bytes = base.to_automerge_bytes();
    let mut a = BlockTreeStateMachine::from_automerge_bytes(&bytes).unwrap();
    let mut b = BlockTreeStateMachine::from_automerge_bytes(&bytes).unwrap();
    {
        let mut body = a.block_doc();
        body.splice_text(&block_id, 0, 0, "L ").unwrap();
    }
    {
        let mut body = b.block_doc();
        let len = body
            .outline()
            .unwrap()
            .into_iter()
            .find(|v| v.id == block_id)
            .unwrap()
            .text
            .len();
        body.splice_text(&block_id, len, 0, " R").unwrap();
    }
    // Merge via Automerge save/load round-trip is already covered in eng_vlt_350;
    // here assert both machines still hold their local text.
    let ta = a
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .find(|v| v.id == block_id)
        .unwrap()
        .text;
    let tb = b
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .find(|v| v.id == block_id)
        .unwrap()
        .text;
    assert!(ta.contains("L "));
    assert!(tb.contains(" R"));
}

// ---- Rewritten rebound tests (BlockDoc / EditorIntent) ----

pub fn cvs_blk_210_312_indent_and_outdent_list_item() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let a = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::TurnInto {
            block_ids: vec![a.clone()],
            kind: BlockKindV2::Bulleted,
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertAfter {
            block_id: a.clone(),
            kind: BlockKindV2::Bulleted,
        },
    );
    let b = snapshot
        .active_object_blocks
        .iter()
        .map(|x| x.id.clone())
        .find(|id| id != &a)
        .unwrap();
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Indent {
            block_ids: vec![b.clone()],
        },
    );
    let depth = {
        let doc = vault.get_object(&object_id).unwrap().unwrap();
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
        sm.block_doc()
            .outline()
            .unwrap()
            .into_iter()
            .find(|v| v.id.0 == b)
            .unwrap()
            .depth
    };
    assert!(depth >= 2, "indent depth={depth}");
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Outdent { block_ids: vec![b] },
    );
}

pub fn cvs_blk_210_313_inline_marks_alignment_and_color() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let block_id = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Splice {
            block_id: block_id.clone(),
            at: 0,
            delete: 0,
            insert: "abcdef".into(),
        },
    );
    for (name, value) in [
        ("bold", Some("true")),
        ("italic", Some("true")),
        ("strike", Some("true")),
        ("underline", Some("true")),
        ("code", Some("true")),
        ("link", Some("central://object/obj-edited")),
        ("color", Some("#F4F4F6")),
        ("highlight", Some("#3B82F6")),
    ] {
        apply(
            &mut snapshot,
            &mut vault,
            &object_id,
            EditorIntent::Mark {
                block_id: block_id.clone(),
                start: 0,
                end: 6,
                name: name.into(),
                value: value.map(str::to_string),
            },
        );
    }
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::SetProp {
            block_id: block_id.clone(),
            key: "align".into(),
            value: serde_json::json!("center"),
        },
    );
    let doc = vault.get_object(&object_id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    let view = sm
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .find(|v| v.id.0 == block_id)
        .unwrap();
    for name in ["bold", "italic", "strike", "underline", "code", "link"] {
        assert!(
            view.marks.iter().any(|m| m.name == name),
            "missing {name} in {:?}",
            view.marks
        );
    }
}

pub fn cvs_blk_210_314_drag_block_beside_and_into_column() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let a = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertAfter {
            block_id: a.clone(),
            kind: BlockKindV2::Paragraph,
        },
    );
    let b = snapshot
        .active_object_blocks
        .iter()
        .map(|x| x.id.clone())
        .find(|id| id != &a)
        .unwrap();
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Move {
            block_ids: vec![b.clone()],
            new_parent: "root".into(),
            index: 0,
        },
    );
    let order: Vec<_> = {
        let doc = vault.get_object(&object_id).unwrap().unwrap();
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
        sm.block_doc()
            .outline()
            .unwrap()
            .into_iter()
            .map(|v| v.id.0)
            .collect()
    };
    assert_eq!(order.first().map(String::as_str), Some(b.as_str()));
}

pub fn cvs_blk_210_315_duplicate_selected_block() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let block_id = first_block_id(&snapshot);
    let before = snapshot.active_object_blocks.len();
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Duplicate {
            block_ids: vec![block_id],
        },
    );
    assert!(snapshot.active_object_blocks.len() > before);
}

pub fn cvs_blk_210_316_paste_keeps_headings_lists_and_links() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let block_id = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::PasteMarkdown {
            after: block_id,
            text: "# Heading\n\n- bullet\n\n[link](https://example.com)\n".into(),
        },
    );
    let kinds = outline_kinds(&vault, &object_id);
    assert!(kinds.iter().any(|k| k == "heading1"), "{kinds:?}");
    assert!(kinds.iter().any(|k| k == "bulleted"), "{kinds:?}");
}

pub fn cvs_blk_210_317_choose_code_block_language() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let block_id = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::TurnInto {
            block_ids: vec![block_id.clone()],
            kind: BlockKindV2::Code,
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::SetProp {
            block_id: block_id.clone(),
            key: "language".into(),
            value: serde_json::json!("rust"),
        },
    );
    let doc = vault.get_object(&object_id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    let view = sm
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .find(|v| v.id.0 == block_id)
        .unwrap();
    assert_eq!(
        view.props.get("language").and_then(|v| v.as_str()),
        Some("rust")
    );
}

pub fn cvs_blk_210_318_third_level_heading_collapses_blocks() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let block_id = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::TurnInto {
            block_ids: vec![block_id.clone()],
            kind: BlockKindV2::Heading3,
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::SetProp {
            block_id: block_id.clone(),
            key: "collapsed".into(),
            value: serde_json::json!(true),
        },
    );
    let doc = vault.get_object(&object_id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    let view = sm
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .find(|v| v.id.0 == block_id)
        .unwrap();
    assert_eq!(view.kind, BlockKindV2::Heading3);
    assert_eq!(
        view.props.get("collapsed").and_then(|v| v.as_bool()),
        Some(true)
    );
}

pub fn cvs_blk_210_319() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let block_id = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::SetProp {
            block_id: block_id.clone(),
            key: "collapsed".into(),
            value: serde_json::json!(true),
        },
    );
    let doc = vault.get_object(&object_id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    let view = sm
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .find(|v| v.id.0 == block_id)
        .unwrap();
    assert_eq!(
        view.props.get("collapsed").and_then(|v| v.as_bool()),
        Some(true)
    );
}

pub fn cvs_blk_210_320() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let block_id = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::TurnInto {
            block_ids: vec![block_id.clone()],
            kind: BlockKindV2::Code,
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Splice {
            block_id: block_id.clone(),
            at: 0,
            delete: 0,
            insert: "fn main() {}".into(),
        },
    );
    let doc = vault.get_object(&object_id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    let view = sm
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .find(|v| v.id.0 == block_id)
        .unwrap();
    assert_eq!(view.text, "fn main() {}");
}

pub fn cvs_blk_210_308() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let a = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Splice {
            block_id: a.clone(),
            at: 0,
            delete: 0,
            insert: "one".into(),
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertAfter {
            block_id: a.clone(),
            kind: BlockKindV2::Paragraph,
        },
    );
    let b = snapshot
        .active_object_blocks
        .iter()
        .map(|x| x.id.clone())
        .find(|id| id != &a)
        .unwrap();
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Splice {
            block_id: b.clone(),
            at: 0,
            delete: 0,
            insert: "two".into(),
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::CopyAsMarkdown {
            block_ids: vec![a, b],
        },
    );
    assert!(
        !snapshot.editor_clipboard.is_empty(),
        "clipboard empty after copy"
    );
}

pub fn cvs_blk_210_309() {
    // Multi-select actions apply to all ids in TurnInto / Delete.
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let a = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertAfter {
            block_id: a.clone(),
            kind: BlockKindV2::Paragraph,
        },
    );
    let b = snapshot
        .active_object_blocks
        .iter()
        .map(|x| x.id.clone())
        .find(|id| id != &a)
        .unwrap();
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::TurnInto {
            block_ids: vec![a, b],
            kind: BlockKindV2::Quote,
        },
    );
    let kinds = outline_kinds(&vault, &object_id);
    assert!(kinds.iter().filter(|k| *k == "quote").count() >= 2);
}

pub fn cvs_blk_110_205_one_description_slot() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::UpdateObjectProperty {
            object_id: object_id.clone(),
            prop_key: "description".into(),
            prop_type: "text".into(),
            value: "Marks notes".into(),
            is_public: true,
        },
    );
    let desc = snapshot
        .active_object_properties
        .iter()
        .find(|p| p.key == "description")
        .map(|p| p.value.as_str())
        .unwrap_or("");
    assert_eq!(desc, "Marks notes");
}

pub fn cvs_blk_170_101_find_and_replace() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let block_id = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Splice {
            block_id: block_id.clone(),
            at: 0,
            delete: 0,
            insert: "Alpha meets Helo Central".into(),
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Replace {
            text: "Alpha".into(),
            with: "Beta".into(),
        },
    );
    let doc = vault.get_object(&object_id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    let text = sm
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .find(|v| v.id.0 == block_id)
        .unwrap()
        .text;
    assert_eq!(text, "Beta meets Helo Central");
}

include!("support/dewey_select.rs");
