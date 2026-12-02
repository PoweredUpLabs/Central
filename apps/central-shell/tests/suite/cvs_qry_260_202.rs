//! Dewey: `CVS.QRY.260.202.DSK` — drag a calendar card to change its date property.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::sprint28::property_day;
use db_core::{ObjectType, VaultManager};
use support::{drive, show, SPACE};

pub fn cvs_qry_260_202_drag_calendar_card_changes_date() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let card = vault
        .create_object(SPACE, ObjectType::Task, "Review", None)
        .expect("card");
    let first = vault
        .drag_calendar_card(&card.id, "due", "2026-04-02")
        .expect("first day");
    assert_eq!(property_day(&first, "due").as_deref(), Some("2026-04-02"));
    let moved = vault
        .drag_calendar_card(&card.id, "due", "2026-04-09")
        .expect("drag");
    assert_eq!(property_day(&moved, "due").as_deref(), Some("2026-04-09"));
    assert_ne!(property_day(&moved, "due").as_deref(), Some("2026-04-02"));
    let summary = "from:2026-04-02|to:2026-04-09|property:due".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                calendar_drag: summary,
                ..Sprint28Surface::default()
            },
            "CVS.QRY.260.202.DSK",
            &expected,
        )
    });
}
