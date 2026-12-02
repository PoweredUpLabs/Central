//! Sprint 52 acceptance: media, bookmarks, inline views on real BlockDoc + sealed CAS.

use std::fs;

use db_core::{
    FileObjectMeta, ObjectType, PropertyValue, QueryCapability, VaultManager, ViewColumn, ViewDef,
    ViewLayout, INLINE_QUERY_VIEWS_KEY,
};
use editor_block::{
    clear_bookmark_mocks, mock_bookmark_fail_times, BlockId, BlockKindV2, BlockTreeStateMachine,
    CENTRAL_BOOKMARK_FIXTURE_URL,
};
use ui_bridge::{EditorIntent, InlineKind, UiIntent, UiViewportSnapshot};

fn open_page(vault: &mut VaultManager) -> (UiViewportSnapshot, String) {
    let mut snapshot = UiViewportSnapshot::from_vault(vault, "space-personal-vault");
    snapshot.apply_intent_with_vault(
        vault,
        &UiIntent::CreateObject {
            type_key: "note".to_string(),
            title: "Media page".to_string(),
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

fn first_block_id(snapshot: &UiViewportSnapshot) -> String {
    snapshot
        .active_object_blocks
        .first()
        .map(|b| b.id.clone())
        .expect("at least one block")
}

fn outline(vault: &VaultManager, object_id: &str) -> Vec<editor_block::BlockView> {
    let doc = vault.get_object(object_id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    sm.block_doc().outline().unwrap()
}

fn prop_str(view: &editor_block::BlockView, key: &str) -> String {
    view.props
        .get(key)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

/// Dewey: `CVS.BLK.240.301.DSK`
pub fn cvs_blk_240_301_insert_file_creates_object_and_block() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let after = first_block_id(&snapshot);

    let file_path = dir.path().join("cover.png");
    fs::write(&file_path, b"\x89PNG-central-bytes").unwrap();

    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertMedia {
            after,
            path: file_path,
            as_link: false,
        },
    );

    let blocks = outline(&vault, &object_id);
    let media = blocks
        .iter()
        .find(|b| b.kind == BlockKindV2::Media)
        .expect("media block");
    let file_id = prop_str(media, "file_object_id");
    let cid = prop_str(media, "cid");
    assert!(!file_id.is_empty(), "file object id missing");
    assert!(!cid.is_empty(), "cid missing");
    assert_eq!(prop_str(media, "presentation"), "embed");
    assert_eq!(prop_str(media, "media_kind"), "image");

    let file_doc = vault.get_object(&file_id).unwrap().unwrap();
    let meta = FileObjectMeta::from_doc(&file_doc).expect("file meta");
    assert_eq!(meta.cid, cid);
    assert_eq!(file_doc.object_type, ObjectType::Image);
}

/// Dewey: `CVS.BLK.240.302.DSK`
pub fn cvs_blk_240_302_reuse_existing_file_object() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    let existing = vault
        .create_file_object_from_bytes(
            space,
            "shared.bin",
            "application/octet-stream",
            b"same-bytes",
        )
        .unwrap();
    let meta = FileObjectMeta::from_doc(&existing).unwrap();

    let (mut snapshot, object_id) = open_page(&mut vault);
    let after = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertExistingFile {
            after: after.clone(),
            file_object_id: existing.id.clone(),
            as_link: true,
        },
    );
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertExistingFile {
            after,
            file_object_id: existing.id.clone(),
            as_link: false,
        },
    );

    let blocks = outline(&vault, &object_id);
    let media_blocks: Vec<_> = blocks
        .iter()
        .filter(|b| b.kind == BlockKindV2::Media)
        .collect();
    assert_eq!(media_blocks.len(), 2);
    for block in &media_blocks {
        assert_eq!(prop_str(block, "file_object_id"), existing.id);
        assert_eq!(prop_str(block, "cid"), meta.cid);
    }
    // Bytes were not duplicated — still one file object with that CID.
    let files = vault
        .query_objects(
            space,
            Some(&ObjectType::File),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    let matching: Vec<_> = files
        .iter()
        .filter(|d| {
            FileObjectMeta::from_doc(d)
                .map(|m| m.cid == meta.cid)
                .unwrap_or(false)
        })
        .collect();
    assert_eq!(
        matching.len(),
        1,
        "expected a single CAS-backed file object"
    );
}

/// Dewey: `CVS.BLK.240.303.DSK`
pub fn cvs_blk_240_303_bookmark_preview_before_save() {
    clear_bookmark_mocks();
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let after = first_block_id(&snapshot);

    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertBookmark {
            after,
            url: CENTRAL_BOOKMARK_FIXTURE_URL.into(),
        },
    );

    let blocks = outline(&vault, &object_id);
    let bookmark = blocks
        .iter()
        .find(|b| b.kind == BlockKindV2::Bookmark)
        .expect("bookmark block");
    assert_eq!(prop_str(bookmark, "preview_state"), "ready");
    assert_eq!(prop_str(bookmark, "title"), "Central Field Notes");
    assert!(
        !bookmark
            .props
            .get("kept")
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        "preview must not be kept yet"
    );
    let block_id = bookmark.id.0.clone();

    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::ResolveBookmark {
            block_id: block_id.clone(),
            keep_image: true,
        },
    );

    let blocks = outline(&vault, &object_id);
    let bookmark = blocks
        .iter()
        .find(|b| b.id.0 == block_id)
        .expect("bookmark remains");
    assert!(bookmark
        .props
        .get("kept")
        .and_then(|v| v.as_bool())
        .unwrap_or(false));
    let image_file = prop_str(bookmark, "image_file_object_id");
    assert!(
        !image_file.is_empty(),
        "kept image should create a file object"
    );
    let image_cid = prop_str(bookmark, "image_cid");
    assert!(!image_cid.is_empty());
    let file_doc = vault.get_object(&image_file).unwrap().unwrap();
    assert_eq!(FileObjectMeta::from_doc(&file_doc).unwrap().cid, image_cid);
}

/// Dewey: `CVS.BLK.220.203.DSK`
pub fn cvs_blk_220_203_inline_view_local_copy() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    let capability = QueryCapability::owner();

    let query = vault
        .create_object(space, ObjectType::Query, "Open tasks", None)
        .unwrap();
    vault
        .set_query_rules(
            &query.id,
            &[db_core::FilterPredicate {
                property_key: "status".into(),
                operator: db_core::FilterOperator::Eq,
                value: PropertyValue::Text("open".into()),
            }],
        )
        .unwrap();
    let view = vault
        .save_shared_view(
            space,
            None,
            "Board",
            &[],
            &[],
            &["title".into(), "status".into()],
        )
        .unwrap();
    vault
        .set_typed_property(
            &view.view_id,
            "layout",
            PropertyValue::Text("board".into()),
            true,
        )
        .unwrap();
    vault.attach_query_view(&query.id, &view.view_id).unwrap();

    // Inline query API is page-scoped; create a Page host for place_inline_query.
    let page = vault
        .create_object(space, ObjectType::Page, "Host page", None)
        .unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, space);
    if let Ok(Some(doc)) = vault.get_object(&page.id) {
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
            .unwrap_or_else(|_| BlockTreeStateMachine::new());
        {
            let mut body = sm.block_doc();
            let _ = body.ensure_body();
            if body.outline().map(|o| o.is_empty()).unwrap_or(true) {
                let _ = body.insert_child(&BlockId::root(), 0, BlockKindV2::Paragraph);
            }
        }
        let _ = vault.save_object_automerge_bytes(&page.id, sm.to_automerge_bytes());
    }
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::OpenObject {
            object_id: page.id.clone(),
        },
    );
    let object_id = page.id.clone();
    let after = first_block_id(&snapshot);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::PlaceInlineView {
            after,
            owner_id: query.id.clone(),
            kind: InlineKind::Query,
        },
    );

    let blocks = outline(&vault, &object_id);
    let inline = blocks
        .iter()
        .find(|b| b.kind == BlockKindV2::InlineView)
        .expect("inline view block");
    let local_view: ViewDef = serde_json::from_value(
        inline
            .props
            .get("local_view")
            .cloned()
            .unwrap_or(serde_json::Value::Null),
    )
    .expect("local view json");
    let original_columns: Vec<_> = local_view
        .columns
        .iter()
        .map(|c| c.property_key.clone())
        .collect();
    assert_eq!(original_columns, vec!["title", "status"]);

    // Change source query filter — source follows; local columns stay.
    vault
        .set_query_rules(
            &query.id,
            &[db_core::FilterPredicate {
                property_key: "status".into(),
                operator: db_core::FilterOperator::Eq,
                value: PropertyValue::Text("done".into()),
            }],
        )
        .unwrap();
    let synced = vault.read_inline_query(&object_id, &capability).unwrap();
    let rule = &synced.rules[0];
    assert_eq!(rule.property_key, "status");
    assert_eq!(
        rule.value.as_text().unwrap_or(""),
        "done",
        "inline source filter must follow the query"
    );

    let mut updated = local_view.clone();
    updated.layout = ViewLayout::List;
    updated.columns = vec![ViewColumn {
        property_key: "title".into(),
        visible: true,
        width: 120,
        summary: db_core::Summary::None,
    }];
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::UpdateInlineViewLocal {
            block_id: inline.id.0.clone(),
            view: updated,
        },
    );

    let blocks = outline(&vault, &object_id);
    let inline = blocks
        .iter()
        .find(|b| b.kind == BlockKindV2::InlineView)
        .unwrap();
    let local_after: ViewDef =
        serde_json::from_value(inline.props.get("local_view").cloned().unwrap()).unwrap();
    assert_eq!(local_after.columns.len(), 1);
    assert_eq!(local_after.columns[0].property_key, "title");

    let source_view = vault.read_shared_view(&view.view_id).unwrap();
    assert_eq!(
        source_view.columns,
        vec!["title".to_string(), "status".to_string()],
        "source view columns must stay untouched"
    );

    // Page-level local views property remains the vault copy.
    let page = vault.get_object(&object_id).unwrap().unwrap();
    assert!(page.public_properties.contains_key(INLINE_QUERY_VIEWS_KEY));
}

/// Dewey: `CVS.BLK.240.304.DSK`
pub fn cvs_blk_240_304_retry_failed_preview() {
    clear_bookmark_mocks();
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let after = first_block_id(&snapshot);

    mock_bookmark_fail_times(CENTRAL_BOOKMARK_FIXTURE_URL, 1);
    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::InsertBookmark {
            after,
            url: CENTRAL_BOOKMARK_FIXTURE_URL.into(),
        },
    );

    let blocks = outline(&vault, &object_id);
    let bookmark = blocks
        .iter()
        .find(|b| b.kind == BlockKindV2::Bookmark)
        .expect("bookmark block kept on failure");
    assert_eq!(prop_str(bookmark, "preview_state"), "failed");
    let block_id = bookmark.id.0.clone();

    apply(
        &mut snapshot,
        &mut vault,
        &object_id,
        EditorIntent::RetryBookmark {
            block_id: block_id.clone(),
        },
    );

    let blocks = outline(&vault, &object_id);
    let bookmark = blocks
        .iter()
        .find(|b| b.id.0 == block_id)
        .expect("same block after retry");
    assert_eq!(prop_str(bookmark, "preview_state"), "ready");
    assert_eq!(prop_str(bookmark, "title"), "Central Field Notes");
    let retries = bookmark
        .props
        .get("retry_count")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    assert!(retries >= 1, "retry count should bump");
}
