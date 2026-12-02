//! Dewey: `CVS.QRY.210.204.DSK` — set one property on several selected rows.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::titles_of;
use db_core::{ObjectType, PropertyValue, QueryCapability, VaultManager};
use support::{drive, show, SPACE};

pub fn cvs_qry_210_204_set_property_on_selected_rows() {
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
    vault
        .set_property_on_selected(
            &[apple.id.clone(), mango.id.clone()],
            "status",
            PropertyValue::Select("Done".to_string()),
        )
        .expect("bulk status");
    let mut rows = vault
        .query_objects(SPACE, Some(&ObjectType::Task), &[], Some(&owner))
        .expect("tasks");
    rows.sort_by(|left, right| left.title().cmp(right.title()));
    assert_eq!(
        titles_of(&rows),
        vec!["Apple".to_string(), "Mango".to_string()]
    );
    for row in &rows {
        assert_eq!(
            row.public_properties.get("status"),
            Some(&PropertyValue::Select("Done".to_string()))
        );
    }
    let summary = "status:Done|Apple,Mango".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                bulk: summary,
                ..Sprint22Surface::default()
            },
            "CVS.QRY.210.204.DSK",
            &expected,
        )
    });
}
