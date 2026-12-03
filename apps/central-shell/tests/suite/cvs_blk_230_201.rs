//! Dewey: `CVS.BLK.230.201.DSK` — table block (sprint 48 rewrite via BlockDoc).

use db_core::VaultManager;
use editor_block::{BlockId, BlockKindV2, BlockTreeStateMachine};
use ui_bridge::{EditorIntent, UiIntent, UiViewportSnapshot};

/// Dewey: `CVS.BLK.230.201.DSK`
pub fn cvs_blk_230_201() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::CreateObject {
            type_key: "note".into(),
            title: "Table page".into(),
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
            op: EditorIntent::InsertTable {
                after,
                rows: 2,
                cols: 2,
            },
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
            .unwrap()
            .id
            .0
    };
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: object_id.clone(),
            op: EditorIntent::SetTableCell {
                block_id: table_id,
                row: 1,
                col: 0,
                text: "Ada".into(),
            },
        },
    );
    let doc = vault.get_object(&object_id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    let outline = sm.block_doc().outline().unwrap();
    assert!(outline.iter().any(|v| v.kind == BlockKindV2::Table));
    assert!(outline.iter().any(|v| v.text == "Ada"));
}
