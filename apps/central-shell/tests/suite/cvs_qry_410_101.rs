//! Dewey: `CVS.QRY.410.101.DSK` — open a row beside the list and keep the list on screen.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::{ObjectType, QueryCapability, VaultManager};
use support::{drive, show, SPACE};

pub fn cvs_qry_410_101_open_row_beside_list() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    let apple = vault
        .create_object(SPACE, ObjectType::Task, "Apple", Some("Todo"))
        .expect("apple");
    vault
        .create_object(SPACE, ObjectType::Task, "Mango", Some("Todo"))
        .expect("mango");
    let beside = vault
        .open_row_beside_list(SPACE, Some(&ObjectType::Task), &apple.id, Some(&owner))
        .expect("beside");
    assert!(beside.list_visible);
    assert_eq!(beside.open_title, "Apple");
    assert_eq!(beside.rows, vec!["Apple".to_string(), "Mango".to_string()]);
    let summary = "list:1|open:Apple|rows:Apple,Mango".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                beside: summary,
                ..Sprint22Surface::default()
            },
            "CVS.QRY.410.101.DSK",
            &expected,
        )
    });
}
