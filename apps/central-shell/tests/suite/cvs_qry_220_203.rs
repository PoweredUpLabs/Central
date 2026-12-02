//! Dewey: `CVS.QRY.220.203.DSK` — hide a board group, color it, and hand-order cards.

#[path = "support/sprint22.rs"]
mod support;

use std::collections::BTreeMap;

use central_shell::Sprint22Surface;
use db_core::sprint22::{arrange_board, board_label, BoardOptions};
use db_core::{ObjectType, QueryCapability, VaultManager};
use support::{drive, show, SPACE};

pub fn cvs_qry_220_203_board_hide_color_order() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    let apple = vault
        .create_object(SPACE, ObjectType::Task, "Apple", Some("Todo"))
        .expect("apple");
    let mango = vault
        .create_object(SPACE, ObjectType::Task, "Mango", Some("Todo"))
        .expect("mango");
    let _berry = vault
        .create_object(SPACE, ObjectType::Task, "Berry", Some("Done"))
        .expect("berry");
    let mut colors = BTreeMap::new();
    colors.insert("Todo".to_string(), "blue".to_string());
    let mut order = BTreeMap::new();
    order.insert("Todo".to_string(), vec![mango.id.clone(), apple.id.clone()]);
    let options = BoardOptions {
        hidden: vec!["Done".to_string()],
        colors,
        order,
    };
    let docs = vault
        .query_objects(SPACE, Some(&ObjectType::Task), &[], Some(&owner))
        .expect("tasks");
    let groups = arrange_board(&docs, "status", &options);
    let summary = board_label(&groups);
    assert_eq!(summary, "hidden:Done|Todo:blue:Mango,Apple");
    let view = vault
        .create_object(SPACE, ObjectType::View, "Board", None)
        .expect("view");
    vault.save_board(&view.id, &options).expect("save board");
    assert_eq!(vault.load_board(&view.id).expect("load board"), options);

    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                board: summary,
                ..Sprint22Surface::default()
            },
            "CVS.QRY.220.203.DSK",
            &expected,
        )
    });
}
