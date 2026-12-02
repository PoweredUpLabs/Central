//! Dewey: `CVS.QRY.290.101.DSK` — a range timeline that spans more than one day.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::{ObjectType, VaultManager};
use support::{drive, owner, show, SPACE};

pub fn cvs_qry_290_101_range_timeline_spans_more_than_one_day() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let trip = vault
        .create_object(SPACE, ObjectType::Task, "Trip", None)
        .expect("trip");
    vault
        .drag_calendar_card(&trip.id, "start", "2026-06-01")
        .expect("start");
    vault
        .drag_calendar_card(&trip.id, "end", "2026-06-04")
        .expect("end");
    let meeting = vault
        .create_object(SPACE, ObjectType::Task, "Meeting", None)
        .expect("meeting");
    vault
        .drag_calendar_card(&meeting.id, "start", "2026-06-02")
        .expect("start");
    vault
        .drag_calendar_card(&meeting.id, "end", "2026-06-02")
        .expect("end");
    let spans = vault
        .range_timeline(SPACE, &ObjectType::Task, "start", "end", Some(&cap))
        .expect("timeline");
    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].title, "Trip");
    assert_eq!(spans[0].start_day, "2026-06-01");
    assert_eq!(spans[0].end_day, "2026-06-04");
    assert_eq!(spans[0].span_days, 4);
    assert!(spans[0].span_days > 1);
    let summary = "Trip:2026-06-01..2026-06-04:4".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                timeline: summary,
                ..Sprint28Surface::default()
            },
            "CVS.QRY.290.101.DSK",
            &expected,
        )
    });
}
