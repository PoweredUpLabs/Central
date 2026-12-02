//! Dewey: `CVS.BLK.220.202.DSK` — a page holds several named view groups.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::NamedViewGroup;
use db_core::{ObjectType, QueryCapability, VaultError, VaultManager};
use support::{drive, show, SPACE};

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
    let summary = vault
        .page_view_group_label(&page.id, Some(&owner))
        .expect("label");
    assert_eq!(summary, "Plan:Table,Board|Review:Gallery");
    assert_eq!(vault.page_view_groups(&page.id).expect("reload"), groups);
    let empty = [NamedViewGroup {
        name: "Plan".to_string(),
        view_ids: Vec::new(),
    }];
    match vault.save_page_view_groups(&page.id, &empty) {
        Err(VaultError::ObjectNotFound(message)) => {
            assert!(message.contains("at least one view"), "{message}");
        }
        other => panic!("empty group should be refused, got {other:?}"),
    }
    assert_eq!(vault.page_view_groups(&page.id).expect("unchanged"), groups);

    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                view_groups: summary,
                ..Sprint22Surface::default()
            },
            "CVS.BLK.220.202.DSK",
            &expected,
        )
    });
}
