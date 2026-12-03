//! Dewey: `CVS.BLK.230.202.DSK` — link card + inline property (sprint 48 rewrite).

use db_core::{ObjectType, VaultManager};
use editor_block::{BlockId, BlockKindV2, BlockTreeStateMachine};
use ui_bridge::{EditorIntent, LinkStyle, UiIntent, UiViewportSnapshot};

/// Dewey: `CVS.BLK.230.202.DSK`
pub fn cvs_blk_230_202() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::CreateObject {
            type_key: "note".into(),
            title: "Host".into(),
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
    let atlas = vault
        .create_object("space-personal-vault", ObjectType::Note, "Atlas", None)
        .unwrap();
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: object_id.clone(),
            op: EditorIntent::InsertAfter {
                block_id: after.clone(),
                kind: BlockKindV2::Link,
            },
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
            .unwrap()
            .id
            .0
    };
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: object_id.clone(),
            op: EditorIntent::SetLink {
                block_id: link_id,
                target_id: atlas.id.clone(),
                style: LinkStyle::Card,
            },
        },
    );
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: object_id.clone(),
            op: EditorIntent::InsertPropertyBlock {
                after,
                property_key: "status".into(),
            },
        },
    );
    let doc = vault.get_object(&object_id).unwrap().unwrap();
    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
    let kinds: Vec<_> = sm
        .block_doc()
        .outline()
        .unwrap()
        .into_iter()
        .map(|v| v.kind.as_str().to_string())
        .collect();
    assert!(kinds.iter().any(|k| k == "link"));
    assert!(kinds.iter().any(|k| k == "property"));
    assert!(vault.links_of(&object_id).unwrap().contains(&atlas.id));
}
