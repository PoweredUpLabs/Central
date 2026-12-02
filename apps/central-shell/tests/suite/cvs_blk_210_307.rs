//! Dewey: `CVS.BLK.210.307.DSK` — drag blocks onto another object (sidebar DropBlocks).

use db_core::{ObjectType, VaultManager};
use editor_block::{BlockKind, BlockNode, BlockTreeStateMachine};
use ui_bridge::{SidebarIntent, UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

pub fn cvs_blk_210_307_drag_blocks_onto_another_object() {
    let dir = tempfile::tempdir().expect("vault");
    let mut vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let source = vault
        .create_object(SPACE, ObjectType::Note, "Source", None)
        .expect("source");
    let target = vault
        .create_object(SPACE, ObjectType::Note, "Target", None)
        .expect("target");

    let mut source_sm = BlockTreeStateMachine::new();
    let block = BlockNode::new(BlockKind::Paragraph {
        text: "move me".into(),
    });
    let block_id = block.id.clone();
    source_sm.insert_block(0, block).expect("insert");
    vault
        .save_object_automerge_bytes(&source.id, source_sm.to_automerge_bytes())
        .expect("save source");

    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::OpenObject {
            object_id: source.id.clone(),
        },
    );
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Sidebar(SidebarIntent::DropBlocks {
            target_object_id: target.id.clone(),
            block_ids: vec![block_id.clone()],
        }),
    );

    assert!(
        snapshot
            .sidebar_session
            .drop_digest
            .contains(&format!("dropped:{}->{}", source.id, target.id)),
        "digest={}",
        snapshot.sidebar_session.drop_digest
    );
    assert!(
        snapshot.sidebar_session.drop_digest.contains(&block_id),
        "digest={}",
        snapshot.sidebar_session.drop_digest
    );

    let target_doc = vault.get_object(&target.id).expect("load").expect("target");
    let target_sm =
        BlockTreeStateMachine::from_automerge_bytes(&target_doc.automerge_bytes).expect("sm");
    let texts: Vec<_> = target_sm
        .blocks()
        .expect("blocks")
        .iter()
        .filter_map(|b| match &b.kind {
            BlockKind::Paragraph { text } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(
        texts.iter().any(|t| t == "move me"),
        "target blocks={texts:?}"
    );
}
