//! Sprint 48 acceptance: tables, columns, TOC, links, mentions, paste menu.

use db_core::{CalendarDay, ObjectType, VaultManager};
use editor_block::{BlockId, BlockKindV2, BlockTreeStateMachine};
use ui_bridge::{EditorIntent, LinkStyle, PasteLinkChoice, UiIntent, UiViewportSnapshot};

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

/// Dewey: `CVS.BLK.220.301.DSK`
pub fn cvs_blk_220_301_toc_jumps_into_collapsed() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let first = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::TurnInto {
            block_ids: vec![first.clone()],
            kind: BlockKindV2::Heading1,
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Splice {
            block_id: first.clone(),
            at: 0,
            delete: 0,
            insert: "Intro".into(),
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertAfter {
            block_id: first.clone(),
            kind: BlockKindV2::Paragraph,
        },
    );
    let child_id = snapshot
        .active_object_blocks
        .iter()
        .find(|b| b.id != first)
        .map(|b| b.id.clone())
        .expect("child");
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Move {
            block_ids: vec![child_id.clone()],
            new_parent: first.clone(),
            index: 0,
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::SetProp {
            block_id: first.clone(),
            key: "collapsed".into(),
            value: serde_json::json!(true),
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::TocJump {
            heading_id: first.clone(),
        },
    );
    assert_eq!(snapshot.toc_focus_id, first);
    let doc = vault.get_object(&object_id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    let view = sm
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .find(|v| v.id.0 == first)
        .unwrap();
    let collapsed = view
        .props
        .get("collapsed")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    assert!(!collapsed, "TOC jump must expand collapsed ancestors");
}

/// Dewey: `CVS.BLK.230.205.DSK`
pub fn cvs_blk_230_205_columns_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let left = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Splice {
            block_id: left.clone(),
            at: 0,
            delete: 0,
            insert: "Left child".into(),
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertAfter {
            block_id: left.clone(),
            kind: BlockKindV2::Paragraph,
        },
    );
    let right = snapshot
        .active_object_blocks
        .iter()
        .find(|b| b.id != left)
        .map(|b| b.id.clone())
        .expect("right");
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::Splice {
            block_id: right.clone(),
            at: 0,
            delete: 0,
            insert: "Right child".into(),
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::WrapColumns {
            left: left.clone(),
            right: right.clone(),
        },
    );
    let kinds = outline_kinds(&vault, &object_id);
    assert!(
        kinds.iter().any(|k| k == "columns"),
        "expected columns after wrap: {kinds:?}"
    );
    let columns_id = snapshot
        .active_object_blocks
        .iter()
        .find(|b| b.block_type == "columns" || b.meta.contains("kind:columns"))
        .map(|b| b.id.clone())
        .or_else(|| {
            let doc = vault.get_object(&object_id).unwrap().unwrap();
            let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
            sm.block_doc()
                .outline()
                .unwrap()
                .into_iter()
                .find(|v| v.kind == BlockKindV2::Columns)
                .map(|v| v.id.0)
        })
        .expect("columns id");
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::UnwrapColumns {
            block_id: columns_id,
        },
    );
    let after = outline_kinds(&vault, &object_id);
    assert!(
        !after.iter().any(|k| k == "columns"),
        "columns should unwrap: {after:?}"
    );
    let texts: Vec<_> = {
        let doc = vault.get_object(&object_id).unwrap().unwrap();
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
        sm.block_doc()
            .outline()
            .unwrap()
            .into_iter()
            .map(|v| v.text)
            .collect()
    };
    assert!(
        texts.iter().any(|t| t == "Left child") && texts.iter().any(|t| t == "Right child"),
        "unwrap must keep children: {texts:?}"
    );
}

/// Dewey: `CVS.BLK.230.206.DSK`
pub fn cvs_blk_230_206_paste_link_menu_remembers_choice() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let after = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::PasteLink {
            after: after.clone(),
            url: "https://example.com/a".into(),
            choice: PasteLinkChoice::PlainUrl,
        },
    );
    assert_eq!(snapshot.paste_link_choice, "url");
    let remembered =
        PasteLinkChoice::parse(&snapshot.paste_link_choice).unwrap_or(PasteLinkChoice::Mention);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::PasteLink {
            after,
            url: "https://example.com/b".into(),
            choice: remembered,
        },
    );
    assert_eq!(snapshot.paste_link_choice, "url");
    let kinds = outline_kinds(&vault, &object_id);
    assert!(
        kinds.iter().filter(|k| *k == "paragraph").count() >= 2,
        "paste should insert paragraphs: {kinds:?}"
    );
}

/// Dewey: `CVS.BLK.230.207.DSK`
pub fn cvs_blk_230_207_date_mention_opens_date_object() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let block_id = first_block_id(&snapshot);
    let day = CalendarDay::parse("2026-12-02").unwrap();
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertDateMention {
            block_id: block_id.clone(),
            at: 0,
            day: day.clone(),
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
    assert!(
        view.marks
            .iter()
            .any(|m| { m.name == "mention" && m.value.as_deref() == Some("date/2026-12-02") }),
        "expected date mention mark, got {:?}",
        view.marks
    );
    let date_key = format!("date/{}", day.as_str());
    let date_doc = vault.get_object(&date_key).unwrap();
    assert!(
        date_doc.is_some(),
        "date object {date_key} should exist after mention"
    );
}

/// Dewey: `CVS.BLK.230.208.DSK`
pub fn cvs_blk_230_208_table_multi_cell_actions() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let after = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertTable {
            after,
            rows: 2,
            cols: 2,
        },
    );
    let table_id = {
        let doc = vault.get_object(&object_id).unwrap().unwrap();
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
        sm.block_doc()
            .outline()
            .unwrap()
            .into_iter()
            .find(|v| v.kind == BlockKindV2::Table)
            .map(|v| v.id.0)
            .expect("table")
    };
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::SetTableCell {
            block_id: table_id.clone(),
            row: 1,
            col: 0,
            text: "A".into(),
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::SetTableCell {
            block_id: table_id.clone(),
            row: 1,
            col: 1,
            text: "B".into(),
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::TableRangeCopy {
            block_id: table_id.clone(),
            r0: 1,
            c0: 0,
            r1: 1,
            c1: 1,
        },
    );
    assert_eq!(snapshot.table_clipboard, "A\tB");
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::TableRangeColour {
            block_id: table_id.clone(),
            r0: 1,
            c0: 0,
            r1: 1,
            c1: 1,
            colour: "blue".into(),
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::TableMoveFocus {
            block_id: table_id.clone(),
            row: 1,
            col: 0,
            forward: true,
        },
    );
    assert!(
        snapshot.table_focus.ends_with(":1:1"),
        "tab should move to next cell: {}",
        snapshot.table_focus
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::TableRangeClear {
            block_id: table_id.clone(),
            r0: 1,
            c0: 0,
            r1: 1,
            c1: 1,
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::TableRangeCopy {
            block_id: table_id,
            r0: 1,
            c0: 0,
            r1: 1,
            c1: 1,
        },
    );
    assert_eq!(snapshot.table_clipboard, "\t");
}

/// Sprint gate: table, columns, mention, date mention, property, link card round-trip reopen.
pub fn cvs_blk_sprint48_gate_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let first = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertTable {
            after: first.clone(),
            rows: 2,
            cols: 2,
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertAfter {
            block_id: first.clone(),
            kind: BlockKindV2::Paragraph,
        },
    );
    let second = {
        let doc = vault.get_object(&object_id).unwrap().unwrap();
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
        sm.block_doc()
            .outline()
            .unwrap()
            .into_iter()
            .find(|v| v.kind == BlockKindV2::Paragraph && v.id.0 != first)
            .map(|v| v.id.0)
            .expect("second para")
    };
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::WrapColumns {
            left: first.clone(),
            right: second,
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertMention {
            block_id: first.clone(),
            at: 0,
            target_id: "obj-mention".into(),
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertDateMention {
            block_id: first.clone(),
            at: 0,
            day: CalendarDay::parse("2026-12-02").unwrap(),
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertPropertyBlock {
            after: first.clone(),
            property_key: "status".into(),
        },
    );
    let target = vault
        .create_object("space-personal-vault", ObjectType::Note, "Card", None)
        .unwrap();
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertAfter {
            block_id: first,
            kind: BlockKindV2::Link,
        },
    );
    let link_id = {
        let doc = vault.get_object(&object_id).unwrap().unwrap();
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
        sm.block_doc()
            .outline()
            .unwrap()
            .into_iter()
            .find(|v| v.kind == BlockKindV2::Link)
            .map(|v| v.id.0)
            .expect("link")
    };
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::SetLink {
            block_id: link_id,
            target_id: target.id.clone(),
            style: LinkStyle::Card,
        },
    );

    // Persist bytes, then reopen from a fresh VaultManager (exclusive lock).
    let path = dir.path().to_path_buf();
    let kinds_before = outline_kinds(&vault, &object_id);
    let links_before = vault.links_of(&object_id).unwrap();
    drop(snapshot);
    drop(vault);
    let vault2 = VaultManager::init_or_load(&path).unwrap();
    let kinds = outline_kinds(&vault2, &object_id);
    assert!(
        kinds.iter().any(|k| k == "table"),
        "before={kinds_before:?} after={kinds:?}"
    );
    assert!(kinds.iter().any(|k| k == "columns"), "{kinds:?}");
    assert!(kinds.iter().any(|k| k == "property"), "{kinds:?}");
    assert!(kinds.iter().any(|k| k == "link"), "{kinds:?}");
    assert!(
        vault2.links_of(&object_id).unwrap().contains(&target.id),
        "links before={links_before:?}"
    );
}
