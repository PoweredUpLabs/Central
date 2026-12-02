//! Dewey: `CVS.QRY.310.101.DSK` — a matrix view that crosses two properties.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::{ObjectType, PropertyValue, VaultManager};
use support::{drive, owner, show, SPACE};

fn set_pair(vault: &VaultManager, id: &str, status: &str, priority: &str) {
    vault
        .set_typed_property(
            id,
            "status",
            PropertyValue::Select(status.to_string()),
            true,
        )
        .expect("status");
    vault
        .set_typed_property(
            id,
            "priority",
            PropertyValue::Select(priority.to_string()),
            true,
        )
        .expect("priority");
}

pub fn cvs_qry_310_101_matrix_view_crosses_two_properties() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let open_high = vault
        .create_object(SPACE, ObjectType::Task, "Draft", None)
        .expect("draft");
    let open_low = vault
        .create_object(SPACE, ObjectType::Task, "File", None)
        .expect("file");
    let done_high = vault
        .create_object(SPACE, ObjectType::Task, "Ship", None)
        .expect("ship");
    set_pair(&vault, &open_high.id, "Open", "High");
    set_pair(&vault, &open_low.id, "Open", "Low");
    set_pair(&vault, &done_high.id, "Done", "High");
    let matrix = vault
        .matrix_view(SPACE, &ObjectType::Task, "status", "priority", Some(&cap))
        .expect("matrix");
    assert_eq!(
        matrix.row_labels,
        vec!["Done".to_string(), "Open".to_string()]
    );
    assert_eq!(
        matrix.column_labels,
        vec!["High".to_string(), "Low".to_string()]
    );
    let cell = |row: &str, column: &str| -> Vec<String> {
        matrix
            .cells
            .iter()
            .find(|cell| cell.row == row && cell.column == column)
            .map(|cell| cell.titles.clone())
            .unwrap_or_default()
    };
    assert_eq!(cell("Open", "High"), vec!["Draft".to_string()]);
    assert_eq!(cell("Open", "Low"), vec!["File".to_string()]);
    assert_eq!(cell("Done", "High"), vec!["Ship".to_string()]);
    let summary = "Open×High:Draft|Open×Low:File|Done×High:Ship".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                matrix: summary,
                ..Sprint28Surface::default()
            },
            "CVS.QRY.310.101.DSK",
            &expected,
        )
    });
}
