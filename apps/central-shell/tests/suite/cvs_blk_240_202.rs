//! Dewey: `CVS.BLK.240.202.DSK` — bookmark fetch of title, description, and preview image.

use db_core::VaultManager;
use editor_block::{
    clear_bookmark_mocks, BlockId, BlockKindV2, BlockTreeStateMachine, CENTRAL_BOOKMARK_FIXTURE_URL,
};
use ui_bridge::{EditorIntent, UiIntent, UiViewportSnapshot};

pub fn cvs_blk_240_202_bookmark_fetches_title_description_and_image() {
    clear_bookmark_mocks();
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::CreateObject {
            type_key: "note".into(),
            title: "Bookmark page".into(),
            initial_status: None,
        },
    );
    let object_id = snapshot.active_object_card.as_ref().unwrap().id.clone();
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
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::OpenObject {
            object_id: object_id.clone(),
        },
    );
    let after = snapshot.active_object_blocks[0].id.clone();
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: object_id.clone(),
            op: EditorIntent::InsertBookmark {
                after,
                url: CENTRAL_BOOKMARK_FIXTURE_URL.into(),
            },
        },
    );

    let doc = vault.get_object(&object_id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    let bookmark = sm
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .find(|b| b.kind == BlockKindV2::Bookmark)
        .expect("bookmark block");
    let title = bookmark
        .props
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let description = bookmark
        .props
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let image = bookmark
        .props
        .get("preview_image")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    assert_eq!(title, "Central Field Notes");
    assert_eq!(description, "A portable note about the seed library");
    assert_eq!(image, "https://central.local/previews/field-notes.png");
}
