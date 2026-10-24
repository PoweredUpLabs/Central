//! Dewey: `CVS.QRY.250.101.DSK` — list view.

mod common;

use common::{label, show_sprint17, SPACE};
use db_core::{ObjectType, QueryCapability, QuerySource, VaultManager};

/// Dewey: `CVS.QRY.250.101.DSK`
#[test]
fn cvs_qry_250_101_list_view() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    vault
        .create_object(SPACE, ObjectType::Task, "Mango", Some("Todo"))
        .expect("mango");
    vault
        .create_object(SPACE, ObjectType::Task, "Apple", Some("Todo"))
        .expect("apple");
    let query = vault
        .create_query_object(
            SPACE,
            "Tasks",
            &QuerySource {
                types: vec![ObjectType::Task],
                properties: vec!["status".to_string()],
            },
        )
        .expect("query");
    let rows = vault.list_view(&query.id, Some(&owner)).expect("list");
    let titles: Vec<_> = rows.iter().map(|doc| doc.title().to_string()).collect();
    assert_eq!(titles, vec!["Apple".to_string(), "Mango".to_string()]);

    common::with_shell(move |window| async move {
        show_sprint17(&window);
        central_shell::publish_list(&window, &rows);
        let control = label(&window, "CVS.QRY.250.101.DSK");
        assert_eq!(control.len(), 1);
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("Apple|Mango")
        );
        assert!(control[0].size().width > 20.0);
        assert!(control[0].size().height > 20.0);
    });
}
