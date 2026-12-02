//! Dewey: `CVS.BLK.150.201.DSK` — link without inserting a block (sprint 48 rewrite).

use db_core::{ObjectType, VaultManager};
use editor_block::{BlockId, BlockKindV2, BlockTreeStateMachine};
use ui_bridge::{EditorIntent, UiIntent, UiViewportSnapshot};

/// Dewey: `CVS.BLK.150.201.DSK`
pub fn cvs_blk_150_201_link_without_block() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::CreateObject {
            type_key: "note".into(),
            title: "Source".into(),
            initial_status: None,
        },
    );
    let source_id = snapshot.active_object_card.as_ref().unwrap().id.clone();
    if let Ok(Some(doc)) = vault.get_object(&source_id) {
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
            .unwrap_or_else(|_| BlockTreeStateMachine::new());
        {
            let mut body = sm.block_doc();
            let _ = body.ensure_body();
            if body.outline().map(|o| o.is_empty()).unwrap_or(true) {
                let _ = body.insert_child(&BlockId::root(), 0, BlockKindV2::Paragraph);
            }
        }
        let _ = vault.save_object_automerge_bytes(&source_id, sm.to_automerge_bytes());
    }
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::OpenObject {
            object_id: source_id.clone(),
        },
    );
    let before = {
        let doc = vault.get_object(&source_id).unwrap().unwrap();
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
        sm.block_doc().outline().unwrap().len()
    };
    let target = vault
        .create_object("space-personal-vault", ObjectType::Note, "Target", None)
        .unwrap();
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: source_id.clone(),
            op: EditorIntent::LinkWithoutBlock {
                source_id: source_id.clone(),
                target_id: target.id.clone(),
            },
        },
    );
    let links = vault.links_of(&source_id).unwrap();
    assert!(links.contains(&target.id), "links={links:?}");
    let after = {
        let doc = vault.get_object(&source_id).unwrap().unwrap();
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
        sm.block_doc().outline().unwrap().len()
    };
    assert_eq!(before, after, "no new block may be added");
}
