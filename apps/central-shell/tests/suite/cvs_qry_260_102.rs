//! Dewey: `CVS.QRY.260.102.DSK` — open a calendar day and list the objects dated that day.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::joined_titles;
use db_core::{ObjectType, PropertyValue, QueryCapability, QuerySource, VaultManager};
use support::{drive, show, SPACE};

fn task_due(vault: &VaultManager, title: &str, day: u32) -> db_core::ObjectDoc {
    let doc = vault
        .create_object(SPACE, ObjectType::Task, title, Some("Todo"))
        .expect(title);
    vault
        .set_typed_property(
            &doc.id,
            "due",
            PropertyValue::DateTime(db_core::utc_day_millis(2026, 10, day)),
            true,
        )
        .expect("due")
}

pub fn cvs_qry_260_102_open_calendar_day() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    task_due(&vault, "Apple", 24);
    task_due(&vault, "Mango", 24);
    task_due(&vault, "Kiwi", 23);
    let query = vault
        .create_query_object(
            SPACE,
            "Days",
            &QuerySource {
                types: vec![ObjectType::Task],
                properties: vec!["due".to_string()],
            },
        )
        .expect("query");
    let day = vault
        .open_calendar_day(&query.id, "due", "2026-10-24", Some(&owner))
        .expect("day");
    assert_eq!(joined_titles(&day), "Apple,Mango");
    let summary = format!("2026-10-24:{}", joined_titles(&day));
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                calendar_day: summary,
                ..Sprint22Surface::default()
            },
            "CVS.QRY.260.102.DSK",
            &expected,
        )
    });
}
