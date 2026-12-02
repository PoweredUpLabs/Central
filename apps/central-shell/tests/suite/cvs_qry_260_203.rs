//! Dewey: `CVS.QRY.260.203.DSK` — create an object on a chosen calendar day.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::sprint28::property_day;
use db_core::{ObjectType, VaultManager};
use support::{drive, owner, show, SPACE};

pub fn cvs_qry_260_203_create_object_on_chosen_calendar_day() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let created = vault
        .create_on_calendar_day(
            SPACE,
            ObjectType::Task,
            "Standup",
            "due",
            "2026-05-01",
            Some(&cap),
        )
        .expect("create");
    assert_eq!(created.title(), "Standup");
    assert_eq!(property_day(&created, "due").as_deref(), Some("2026-05-01"));
    let visible = vault
        .query_objects(SPACE, Some(&ObjectType::Task), &[], Some(&cap))
        .expect("query");
    assert!(visible.iter().any(|doc| doc.id == created.id));
    let summary = "day:2026-05-01|title:Standup|visible:yes".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                calendar_create: summary,
                ..Sprint28Surface::default()
            },
            "CVS.QRY.260.203.DSK",
            &expected,
        )
    });
}
