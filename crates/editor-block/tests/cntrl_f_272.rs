//! CNTRL-F-272: the editor can read the starter pages db-core writes.

use db_core::{StarterTemplate, VaultManager};
use editor_block::{BlockKind, BlockTreeStateMachine};

#[test]
fn cntrl_f_272_starter_pages_open_in_the_editor() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = vault.create_space("Starter", false).unwrap().space_id;
    for template in [
        StarterTemplate::Projects,
        StarterTemplate::Wiki,
        StarterTemplate::Journal,
    ] {
        let ids = vault.apply_starter_template(&space, template).unwrap();
        let mut links = 0;
        for id in &ids {
            let doc = vault.get_object(id).unwrap().unwrap();
            let mut editor =
                BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
            let blocks = editor.blocks().unwrap();
            assert_eq!(editor.block_doc().outline().unwrap().len(), blocks.len());
            for block in blocks {
                match block.kind {
                    // An unreadable block falls back to an empty paragraph.
                    BlockKind::Paragraph { text } => assert!(!text.is_empty(), "{id}"),
                    BlockKind::LinkCard {
                        target_object_id, ..
                    } => {
                        assert!(ids.contains(&target_object_id));
                        links += 1;
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(links, ids.len() - 1, "home links to every other page");
    }
}
