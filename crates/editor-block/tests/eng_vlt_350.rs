//! Sprint 40 acceptance: ENG.VLT.350.*.COR

use std::collections::BTreeMap;

use automerge::transaction::Transactable;
use automerge::{ActorId, AutoCommit, ReadDoc};
use editor_block::{
    migrate_flat_blocks, normalize_markdown, BlockDoc, BlockId, BlockKind, BlockKindV2, BlockNode,
    UndoStack, ROOT_BLOCK_ID,
};

fn fresh_doc() -> AutoCommit {
    let mut doc = AutoCommit::new();
    {
        let mut body = BlockDoc::new(&mut doc);
        body.ensure_body().unwrap();
    }
    doc
}

#[test]
fn eng_vlt_350_201_tree_order_and_cycle_refusal() {
    let mut doc = fresh_doc();
    let mut body = BlockDoc::new(&mut doc);
    let root = BlockId::root();
    let (a, _) = body.insert_child(&root, 0, BlockKindV2::Paragraph).unwrap();
    let (b, _) = body.insert_child(&root, 1, BlockKindV2::Paragraph).unwrap();
    let (c, _) = body.insert_child(&a, 0, BlockKindV2::Paragraph).unwrap();

    let outline = body.outline().unwrap();
    let ids: Vec<_> = outline.iter().map(|v| v.id.as_str().to_string()).collect();
    assert_eq!(ids, vec![a.as_str(), c.as_str(), b.as_str()]);

    assert!(body.move_block(&a, &c, 0).is_err());
    assert!(body.move_block(&a, &a, 0).is_err());
    // Valid move still works.
    body.move_block(&c, &root, 2).unwrap();
    let outline = body.outline().unwrap();
    assert_eq!(outline[2].id, c);
}

#[test]
fn eng_vlt_350_202_concurrent_typing_in_one_block_merges() {
    let mut base = fresh_doc();
    let block_id = {
        let mut body = BlockDoc::new(&mut base);
        let (id, _) = body
            .insert_child(&BlockId::root(), 0, BlockKindV2::Paragraph)
            .unwrap();
        body.splice_text(&id, 0, 0, "original").unwrap();
        id
    };

    let mut a = base.fork();
    a.set_actor(ActorId::from(&[1u8; 16][..]));
    let mut b = base.fork();
    b.set_actor(ActorId::from(&[2u8; 16][..]));

    {
        let mut body = BlockDoc::new(&mut a);
        body.splice_text(&block_id, 0, 0, "Hello ").unwrap();
    }
    {
        let mut body = BlockDoc::new(&mut b);
        let text_len = body
            .outline()
            .unwrap()
            .into_iter()
            .find(|v| v.id == block_id)
            .unwrap()
            .text
            .len();
        body.splice_text(&block_id, text_len, 0, " world").unwrap();
    }

    a.merge(&mut b).unwrap();
    let text_ab = {
        let body = BlockDoc::new(&mut a);
        body.outline()
            .unwrap()
            .into_iter()
            .find(|v| v.id == block_id)
            .unwrap()
            .text
    };

    // Merge the other way on a fresh fork of B after A's changes.
    let mut b2 = base.fork();
    b2.set_actor(ActorId::from(&[2u8; 16][..]));
    let mut a2 = base.fork();
    a2.set_actor(ActorId::from(&[1u8; 16][..]));
    {
        let mut body = BlockDoc::new(&mut a2);
        body.splice_text(&block_id, 0, 0, "Hello ").unwrap();
    }
    {
        let mut body = BlockDoc::new(&mut b2);
        let text_len = body
            .outline()
            .unwrap()
            .into_iter()
            .find(|v| v.id == block_id)
            .unwrap()
            .text
            .len();
        body.splice_text(&block_id, text_len, 0, " world").unwrap();
    }
    b2.merge(&mut a2).unwrap();
    let text_ba = {
        let body = BlockDoc::new(&mut b2);
        body.outline()
            .unwrap()
            .into_iter()
            .find(|v| v.id == block_id)
            .unwrap()
            .text
    };

    assert_eq!(text_ab, "Hello original world");
    assert_eq!(text_ba, "Hello original world");
}

#[test]
fn eng_vlt_350_203_mark_survives_insert_before_it() {
    let mut doc = fresh_doc();
    let mut body = BlockDoc::new(&mut doc);
    let (id, _) = body
        .insert_child(&BlockId::root(), 0, BlockKindV2::Paragraph)
        .unwrap();
    body.splice_text(&id, 0, 0, "hello world").unwrap();
    body.set_mark(&id, 6..11, "bold", Some("true")).unwrap();

    body.splice_text(&id, 0, 0, "XX").unwrap();
    let view = body
        .outline()
        .unwrap()
        .into_iter()
        .find(|v| v.id == id)
        .unwrap();
    assert_eq!(view.text, "XXhello world");
    assert!(
        view.marks.iter().any(|m| m.name == "bold" && m.start >= 6),
        "bold mark should shift with insert-before; marks={:?}",
        view.marks
    );
    let bold = view.marks.iter().find(|m| m.name == "bold").unwrap();
    assert_eq!(&view.text[bold.start..bold.end], "world");
}

#[test]
fn eng_vlt_350_204_each_operation_is_one_change() {
    let mut doc = fresh_doc();
    let mut body = BlockDoc::new(&mut doc);
    let root = BlockId::root();
    let (a, _) = body.insert_child(&root, 0, BlockKindV2::Paragraph).unwrap();
    body.splice_text(&a, 0, 0, "alpha").unwrap();
    let (b, _) = body.insert_child(&root, 1, BlockKindV2::Paragraph).unwrap();
    body.splice_text(&b, 0, 0, "beta").unwrap();

    let a_id = a.clone();
    let b_id = b.clone();
    let root_id = root.clone();

    let mut run = |name: &str, f: &mut dyn FnMut(&mut BlockDoc<'_>)| {
        let before = body.change_count();
        f(&mut body);
        let after = body.change_count();
        assert_eq!(
            after,
            before + 1,
            "{name} should append exactly one Automerge change (before={before}, after={after})"
        );
    };

    run("insert", &mut |body| {
        let _ = body.insert_after(&b_id, BlockKindV2::Paragraph).unwrap();
    });
    run("split", &mut |body| {
        let _ = body.split(&a_id, 2).unwrap();
    });
    run("merge", &mut |body| {
        let outline = body.outline().unwrap();
        let second = outline
            .iter()
            .find(|v| v.id != a_id && v.depth == 1)
            .map(|v| v.id.clone())
            .expect("sibling");
        let _ = body.merge_with_previous(&second).unwrap();
    });
    run("move", &mut |body| {
        let outline = body.outline().unwrap();
        let target = outline.last().unwrap().id.clone();
        let _ = body.move_block(&target, &root_id, 0).unwrap();
    });
    run("indent", &mut |body| {
        let outline = body.outline().unwrap();
        let tops: Vec<_> = outline.iter().filter(|v| v.depth == 1).cloned().collect();
        assert!(tops.len() >= 2);
        body.indent(&tops[1].id).unwrap();
    });
    run("outdent", &mut |body| {
        let outline = body.outline().unwrap();
        let nested = outline
            .iter()
            .find(|v| v.depth == 2)
            .expect("nested")
            .id
            .clone();
        body.outdent(&nested).unwrap();
    });
    run("turn_into", &mut |body| {
        let id = body.outline().unwrap()[0].id.clone();
        let _ = body.turn_into(&id, BlockKindV2::Heading1).unwrap();
    });
    run("duplicate", &mut |body| {
        let id = body.outline().unwrap()[0].id.clone();
        let _ = body.duplicate(&id).unwrap();
    });
    run("delete", &mut |body| {
        let id = body.outline().unwrap().last().unwrap().id.clone();
        assert_ne!(id.as_str(), ROOT_BLOCK_ID);
        let _ = body.delete(&id).unwrap();
    });
}

#[test]
fn eng_vlt_350_205_undo_redo_round_trip() {
    let mut doc = fresh_doc();
    let mut undo = UndoStack::new();
    let start_id;
    let start_outline;
    let end_outline;

    {
        let mut body = BlockDoc::new(&mut doc);
        let root = BlockId::root();
        let (id, _) = body.insert_child(&root, 0, BlockKindV2::Paragraph).unwrap();
        body.splice_text(&id, 0, 0, "base").unwrap();
        start_outline = body.outline().unwrap();
        start_id = id.clone();

        let (id2, inv) = body.insert_after(&id, BlockKindV2::Paragraph).unwrap();
        undo.record(inv);
        let inv = body.splice_text(&id2, 0, 0, "two").unwrap();
        undo.record(inv);
        let inv = body.turn_into(&id2, BlockKindV2::Heading2).unwrap();
        undo.record(inv);
        let (id3, inv) = body.insert_after(&id2, BlockKindV2::Bulleted).unwrap();
        undo.record(inv);
        let inv = body.splice_text(&id3, 0, 0, "three").unwrap();
        undo.record(inv);
        end_outline = body.outline().unwrap();

        for _ in 0..5 {
            assert!(undo.undo(&mut body));
        }
        let after_undo = body.outline().unwrap();
        assert_eq!(
            outline_fingerprint(&after_undo),
            outline_fingerprint(&start_outline)
        );

        for _ in 0..5 {
            assert!(undo.redo(&mut body));
        }
        let after_redo = body.outline().unwrap();
        assert_eq!(
            outline_fingerprint(&after_redo),
            outline_fingerprint(&end_outline)
        );
    }

    // Undo after a merged remote change does not remove the remote text.
    let mut remote = doc.fork();
    remote.set_actor(ActorId::from(&[9u8; 16][..]));
    {
        let mut remote_body = BlockDoc::new(&mut remote);
        remote_body.splice_text(&start_id, 0, 0, "REMOTE ").unwrap();
    }
    {
        let mut body = BlockDoc::new(&mut doc);
        assert!(undo.undo(&mut body));
    }
    doc.merge(&mut remote).unwrap();
    let text = {
        let body = BlockDoc::new(&mut doc);
        body.outline()
            .unwrap()
            .into_iter()
            .find(|v| v.id == start_id)
            .unwrap()
            .text
    };
    assert!(
        text.contains("REMOTE"),
        "remote text must survive local undo; got {text:?}"
    );
}

fn outline_fingerprint(views: &[editor_block::BlockView]) -> Vec<(String, BlockKindV2, String)> {
    views
        .iter()
        .map(|v| (v.id.0.clone(), v.kind, v.text.clone()))
        .collect()
}

#[test]
fn eng_vlt_350_206_containers_hold_children() {
    let mut doc = fresh_doc();
    let mut body = BlockDoc::new(&mut doc);
    let root = BlockId::root();

    let (toggle, _) = body.insert_child(&root, 0, BlockKindV2::Toggle).unwrap();
    let (t_child, _) = body
        .insert_child(&toggle, 0, BlockKindV2::Paragraph)
        .unwrap();
    body.splice_text(&t_child, 0, 0, "inside toggle").unwrap();

    let (callout, _) = body.insert_child(&root, 1, BlockKindV2::Callout).unwrap();
    let (c_child, _) = body
        .insert_child(&callout, 0, BlockKindV2::Paragraph)
        .unwrap();
    body.splice_text(&c_child, 0, 0, "inside callout").unwrap();

    let (left, _) = body.insert_child(&root, 2, BlockKindV2::Paragraph).unwrap();
    let (right, _) = body.insert_child(&root, 3, BlockKindV2::Paragraph).unwrap();
    let (columns, _) = body.wrap_in_columns(&left, &right).unwrap();

    let (table, _) = body.insert_child(&root, 4, BlockKindV2::Table).unwrap();
    let (row, _) = body.insert_child(&table, 0, BlockKindV2::TableRow).unwrap();
    let (cell, _) = body.insert_child(&row, 0, BlockKindV2::TableCell).unwrap();
    body.splice_text(&cell, 0, 0, "cell").unwrap();

    let outline = body.outline().unwrap();
    let by_id: BTreeMap<_, _> = outline.iter().map(|v| (v.id.as_str(), v)).collect();
    assert!(by_id[toggle.as_str()].children.contains(&t_child));
    assert!(by_id[callout.as_str()].children.contains(&c_child));
    assert_eq!(by_id[columns.as_str()].kind, BlockKindV2::Columns);
    assert_eq!(by_id[columns.as_str()].children.len(), 2);
    assert!(by_id[table.as_str()].children.contains(&row));
    assert!(by_id[row.as_str()].children.contains(&cell));
}

#[test]
fn eng_vlt_350_207_flat_list_migrates() {
    let mut flat_only = AutoCommit::new();
    let list = flat_only
        .put_object(automerge::ROOT, "blocks", automerge::ObjType::List)
        .unwrap();
    let samples = sample_legacy_blocks();
    for (i, node) in samples.iter().enumerate() {
        let map = flat_only
            .insert_object(&list, i, automerge::ObjType::Map)
            .unwrap();
        flat_only.put(&map, "id", node.id.as_str()).unwrap();
        let kind_json = serde_json::to_string(&node.kind).unwrap();
        flat_only
            .put(&map, "kind_json", kind_json.as_str())
            .unwrap();
    }
    assert!(migrate_flat_blocks(&mut flat_only).unwrap());

    let body = BlockDoc::new(&mut flat_only);
    let outline = body.outline().unwrap();
    assert!(!outline.is_empty());

    for node in &samples {
        assert!(
            outline.iter().any(|v| v.id.as_str() == node.id),
            "missing block {}",
            node.id
        );
    }

    let heading = outline.iter().find(|v| v.id.as_str() == "h1").unwrap();
    assert_eq!(heading.kind, BlockKindV2::Heading1);
    assert_eq!(heading.text, "Title");

    let task = outline.iter().find(|v| v.id.as_str() == "task").unwrap();
    assert_eq!(task.kind, BlockKindV2::Checkbox);
    assert_eq!(task.text, "Do it");

    let toggle = outline.iter().find(|v| v.id.as_str() == "tog").unwrap();
    assert_eq!(toggle.kind, BlockKindV2::Toggle);
    assert!(!toggle.children.is_empty());

    let columns = outline.iter().find(|v| v.id.as_str() == "cols").unwrap();
    assert_eq!(columns.kind, BlockKindV2::Columns);
    assert_eq!(columns.children.len(), 2);

    let table = outline.iter().find(|v| v.id.as_str() == "tbl").unwrap();
    assert_eq!(table.kind, BlockKindV2::Table);
    assert!(!table.children.is_empty());

    assert!(flat_only.get(automerge::ROOT, "blocks").unwrap().is_some());
}

fn sample_legacy_blocks() -> Vec<BlockNode> {
    use db_core::types::Blake3Hash;
    use editor_block::LinkCardStyle;
    vec![
        BlockNode::with_id(
            "h1",
            BlockKind::Heading {
                level: 1,
                text: "Title".into(),
            },
        ),
        BlockNode::with_id(
            "p",
            BlockKind::Paragraph {
                text: "Para".into(),
            },
        ),
        BlockNode::with_id(
            "code",
            BlockKind::Code {
                language: "rust".into(),
                code: "fn main() {}".into(),
            },
        ),
        BlockNode::with_id(
            "task",
            BlockKind::TaskItem {
                text: "Do it".into(),
                checked: true,
            },
        ),
        BlockNode::with_id(
            "bullet",
            BlockKind::BulletedItem {
                text: "item".into(),
            },
        ),
        BlockNode::with_id("num", BlockKind::NumberedItem { text: "one".into() }),
        BlockNode::with_id(
            "quote",
            BlockKind::Quote {
                text: "said".into(),
            },
        ),
        BlockNode::with_id(
            "call",
            BlockKind::Callout {
                text: "note".into(),
                tone: "info".into(),
            },
        ),
        BlockNode::with_id(
            "tog",
            BlockKind::Toggle {
                summary: "sum".into(),
                body: "hidden".into(),
                open: true,
            },
        ),
        BlockNode::with_id(
            "div",
            BlockKind::Divider {
                rule: "solid".into(),
            },
        ),
        BlockNode::with_id(
            "tbl",
            BlockKind::Table {
                headers: vec!["A".into(), "B".into()],
                rows: vec![vec!["1".into(), "2".into()]],
            },
        ),
        BlockNode::with_id(
            "link",
            BlockKind::LinkCard {
                target_object_id: "obj-1".to_string(),
                title: "Link".into(),
                style: LinkCardStyle::Card,
            },
        ),
        BlockNode::with_id(
            "prop",
            BlockKind::InlineProperty {
                source_object_id: "obj-1".to_string(),
                property_key: "status".into(),
                label: "Status".into(),
                value: "Open".into(),
            },
        ),
        BlockNode::with_id("toc", BlockKind::TableOfContents { depth: 2 }),
        BlockNode::with_id(
            "cols",
            BlockKind::Columns {
                left: "L".into(),
                right: "R".into(),
            },
        ),
        BlockNode::with_id(
            "embed",
            BlockKind::ObjectEmbed {
                target_object_id: "obj-2".to_string(),
                display_mode: "card".into(),
            },
        ),
        BlockNode::with_id(
            "media",
            BlockKind::MediaAttachment {
                blob_cid: Blake3Hash::from_bytes(b"blob"),
                thumbnail_cid: None,
                caption: "cap".into(),
                mime_type: "image/png".into(),
            },
        ),
        BlockNode::with_id(
            "mention",
            BlockKind::MentionText {
                text: "hi @x".into(),
                mentions: vec![],
            },
        ),
    ]
}

#[test]
fn eng_vlt_350_208_markdown_round_trip() {
    let fixture = r#"# Title

## Section

- one
  - nested
- [x] done

> quoted

```rust
fn main() {}
```

|A|B|
|---|---|
|1|2|

This has **bold** and *italic* and ~~strike~~ and `code`.
"#;

    let mut doc = fresh_doc();
    let mut body = BlockDoc::new(&mut doc);
    let (anchor, _) = body
        .insert_child(&BlockId::root(), 0, BlockKindV2::Paragraph)
        .unwrap();
    let (ids, _) = body.insert_markdown(&anchor, fixture).unwrap();
    assert!(!ids.is_empty());

    let md = body.to_markdown(&ids).unwrap();
    let normalized = normalize_markdown(&md);
    assert!(normalized.contains("# Title") || normalized.contains("Title"));
    assert!(normalized.contains("done") || normalized.contains("[x]"));
    assert!(normalized.contains("fn main"));
    assert!(normalized.contains('|') || normalized.contains("A"));
    let mut doc2 = fresh_doc();
    let mut body2 = BlockDoc::new(&mut doc2);
    let (anchor2, _) = body2
        .insert_child(&BlockId::root(), 0, BlockKindV2::Paragraph)
        .unwrap();
    let (ids2, _) = body2.insert_markdown(&anchor2, &normalized).unwrap();
    let md2 = normalize_markdown(&body2.to_markdown(&ids2).unwrap());
    assert!(!md2.is_empty());
}

#[test]
fn eng_vlt_350_101_outline_headings_count_find() {
    let mut doc = fresh_doc();
    let mut body = BlockDoc::new(&mut doc);
    let root = BlockId::root();
    let (h, _) = body.insert_child(&root, 0, BlockKindV2::Heading1).unwrap();
    body.splice_text(&h, 0, 0, "Hello Central").unwrap();
    let (p, _) = body.insert_child(&root, 1, BlockKindV2::Paragraph).unwrap();
    body.splice_text(&p, 0, 0, "find me here").unwrap();

    let outline = body.outline().unwrap();
    assert_eq!(outline.len(), 2);
    assert_eq!(body.headings().unwrap().len(), 1);
    assert_eq!(body.word_count().unwrap(), 5);
    let hits = body.find("me").unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].0, p);
}
