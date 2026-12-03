//! Dewey: `CVS.BLK.220.201.DSK` — inline query/collection with local view props on the block.

use db_core::{
    ObjectType, PropertyValue, QueryCapability, VaultManager, ViewColumn, ViewDef, ViewLayout,
};
use editor_block::{BlockId, BlockKindV2, BlockTreeStateMachine};
use ui_bridge::{EditorIntent, InlineKind, UiIntent, UiViewportSnapshot};

/// Dewey: `CVS.BLK.220.201.DSK`
pub fn cvs_blk_220_201_inline_query_or_collection_block() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    let capability = QueryCapability::owner();

    let query = vault
        .create_object(space, ObjectType::Query, "Inbox", None)
        .unwrap();
    let view = vault
        .save_shared_view(space, None, "Table", &[], &[], &["title".into()])
        .unwrap();
    vault.attach_query_view(&query.id, &view.view_id).unwrap();

    let page = vault
        .create_object(space, ObjectType::Page, "Page", None)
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
    let after = snapshot.active_object_blocks[0].id.clone();
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: page.id.clone(),
            op: EditorIntent::PlaceInlineView {
                after,
                owner_id: query.id.clone(),
                kind: InlineKind::Query,
            },
        },
    );

    let doc = vault.get_object(&page.id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    let inline = sm
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .find(|b| b.kind == BlockKindV2::InlineView)
        .expect("inline_view block");
    assert_eq!(
        inline
            .props
            .get("kind")
            .and_then(|v| v.as_str())
            .unwrap_or(""),
        "query"
    );
    assert_eq!(
        inline
            .props
            .get("owner_id")
            .and_then(|v| v.as_str())
            .unwrap_or(""),
        query.id
    );
    let local: ViewDef =
        serde_json::from_value(inline.props.get("local_view").cloned().unwrap()).unwrap();
    assert!(!local.columns.is_empty());

    let mut next = local.clone();
    next.layout = ViewLayout::List;
    next.columns = vec![ViewColumn {
        property_key: "title".into(),
        visible: true,
        width: 100,
        summary: db_core::Summary::None,
    }];
    let page_doc = vault.get_object(&page.id).unwrap().unwrap();
    let source = page_doc
        .public_properties
        .get("inline_query_source")
        .and_then(PropertyValue::as_text)
        .unwrap_or("");
    assert_eq!(source, query.id, "page should keep the inline source id");

    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: page.id.clone(),
            op: EditorIntent::UpdateInlineViewLocal {
                block_id: inline.id.0.clone(),
                view: next.clone(),
            },
        },
    );
    let doc = vault.get_object(&page.id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    let inline = sm
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .find(|b| b.kind == BlockKindV2::InlineView)
        .expect("inline_view remains");
    let updated: ViewDef =
        serde_json::from_value(inline.props.get("local_view").cloned().unwrap()).unwrap();
    assert_eq!(updated.layout, ViewLayout::List);
    assert_eq!(updated.columns.len(), 1);
    let _ = capability;
}
