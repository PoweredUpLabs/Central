//! Dewey: `CVS.BLK.150.101.DSK` — links and backlinks panel (sprint 48 rewrite).

use db_core::{ObjectType, VaultManager};
use editor_block::{BlockId, BlockKindV2, BlockTreeStateMachine};
use ui_bridge::{EditorIntent, UiIntent, UiViewportSnapshot};

fn open_page(vault: &mut VaultManager) -> (UiViewportSnapshot, String) {
    let mut snapshot = UiViewportSnapshot::from_vault(vault, "space-personal-vault");
    snapshot.apply_intent_with_vault(
        vault,
        &UiIntent::CreateObject {
            type_key: "note".into(),
            title: "Atlas".into(),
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
    snapshot = UiViewportSnapshot::from_vault(vault, "space-personal-vault");
    snapshot.apply_intent_with_vault(
        vault,
        &UiIntent::OpenObject {
            object_id: object_id.clone(),
        },
    );
    (snapshot, object_id)
}

/// Dewey: `CVS.BLK.150.101.DSK`
pub fn cvs_blk_150_101_links_and_backlinks_panel() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let beacon = vault
        .create_object("space-personal-vault", ObjectType::Note, "Beacon", None)
        .unwrap();
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: object_id.clone(),
            op: EditorIntent::LinkWithoutBlock {
                source_id: object_id.clone(),
                target_id: beacon.id.clone(),
            },
        },
    );
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Editor {
            object_id: object_id.clone(),
            op: EditorIntent::OpenLinksPanel,
        },
    );
    assert!(snapshot.links_panel_open);
    let links = vault.links_of(&object_id).unwrap();
    assert!(links.contains(&beacon.id), "links={links:?}");
    let panel = vault
        .object_link_panel(&object_id, Some(&db_core::QueryCapability::owner()))
        .unwrap();
    assert_eq!(
        panel.links.iter().map(|d| d.title()).collect::<Vec<_>>(),
        vec!["Beacon"]
    );
}
