//! Dewey: `CVS.BLK.220.202.DSK` — a page holds several named view groups.

use db_core::sprint22::NamedViewGroup;
use db_core::{ObjectType, QueryCapability, VaultError, VaultManager};

const SPACE: &str = "space-personal-vault";

fn owner() -> db_core::QueryCapability {
    db_core::QueryCapability::owner()
}

pub fn cvs_blk_220_202_named_view_groups() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    let page = vault
        .create_object(SPACE, ObjectType::Page, "Plan page", None)
        .expect("page");
    let table = vault
        .create_object(SPACE, ObjectType::View, "Table", None)
        .expect("table");
    let board = vault
        .create_object(SPACE, ObjectType::View, "Board", None)
        .expect("board");
    let gallery = vault
        .create_object(SPACE, ObjectType::View, "Gallery", None)
        .expect("gallery");
    let groups = vec![
        NamedViewGroup {
            name: "Plan".to_string(),
            view_ids: vec![table.id.clone(), board.id.clone()],
        },
        NamedViewGroup {
            name: "Review".to_string(),
            view_ids: vec![gallery.id.clone()],
        },
    ];
    vault
        .save_page_view_groups(&page.id, &groups)
        .expect("save groups");
}
