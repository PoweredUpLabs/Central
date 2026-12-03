//! Dewey: `CVS.QRY.410.101.DSK` — open a row beside the list and keep the list on screen.

use db_core::{ObjectType, QueryCapability, VaultManager};

const SPACE: &str = "space-personal-vault";

fn owner() -> db_core::QueryCapability {
    db_core::QueryCapability::owner()
}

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
}
