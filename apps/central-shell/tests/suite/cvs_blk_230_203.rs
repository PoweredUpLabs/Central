//! Dewey: `CVS.BLK.230.203.DSK` — TOC and columns (sprint 48 rewrite via BlockDoc).

use db_core::VaultManager;
use editor_block::{BlockId, BlockKindV2, BlockTreeStateMachine};
use ui_bridge::{EditorIntent, UiIntent, UiViewportSnapshot};

/// Dewey: `CVS.BLK.230.203.DSK`
pub fn cvs_blk_230_203() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::CreateObject {
            type_key: "note".into(),
            title: "Structure".into(),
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
    let first = snapshot.active_object_blocks[0].id.clone();
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: object_id.clone(),
            op: EditorIntent::TurnInto {
                block_ids: vec![first.clone()],
                kind: BlockKindV2::Heading1,
            },
        },
    );
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: object_id.clone(),
            op: EditorIntent::Splice {
                block_id: first.clone(),
                at: 0,
                delete: 0,
                insert: "Intro".into(),
            },
        },
    );
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: object_id.clone(),
            op: EditorIntent::InsertAfter {
                block_id: first.clone(),
                kind: BlockKindV2::Toc,
            },
        },
    );
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: object_id.clone(),
            op: EditorIntent::InsertAfter {
                block_id: first.clone(),
                kind: BlockKindV2::Paragraph,
            },
        },
    );
    let second = {
        let doc = vault.get_object(&object_id).unwrap().unwrap();
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
        sm.block_doc()
            .outline()
            .unwrap()
            .into_iter()
            .find(|v| v.kind == BlockKindV2::Paragraph)
            .unwrap()
            .id
            .0
    };
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: object_id.clone(),
            op: EditorIntent::WrapColumns {
                left: first.clone(),
                right: second,
            },
        },
    );
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: object_id.clone(),
            op: EditorIntent::TocJump {
                heading_id: first.clone(),
            },
        },
    );
    assert_eq!(snapshot.toc_focus_id, first);
    let doc = vault.get_object(&object_id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    let kinds: Vec<_> = sm
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .map(|v| v.kind.as_str().to_string())
        .collect();
    assert!(kinds.iter().any(|k| k == "toc"));
    assert!(kinds.iter().any(|k| k == "columns"));
}
