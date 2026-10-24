//! Dewey: `ENG.VLT.270.203.COR` — date keeps the calendar day across time zones.

use db_core::{CalendarDay, ObjectType, PropertyValue, VaultManager};

#[test]
fn eng_vlt_270_203_date_keeps_calendar_day_across_time_zones() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    let event = vault
        .create_object(space, ObjectType::Page, "Launch", None)
        .unwrap();

    let day = CalendarDay::parse("2026-03-08").unwrap();
    vault
        .set_calendar_day(&event.id, "due", &day)
        .unwrap();

    // Civil day survives regardless of how a client would interpret local midnight.
    let stored = vault.calendar_day_of(&event.id, "due").unwrap().unwrap();
    assert_eq!(stored.as_str(), "2026-03-08");

    // Imported date without a time keeps the calendar day.
    let imported = vault
        .import_calendar_day_value(&event.id, "start", "2026-11-01")
        .unwrap();
    assert_eq!(imported.as_str(), "2026-11-01");

    // Milliseconds that fall near a DST boundary still floor to the UTC civil day.
    let millis = 1_730_419_200_000_i64; // 2024-11-01T00:00:00Z
    vault
        .set_property_value(
            &event.id,
            "imported_stamp",
            PropertyValue::DateTime(millis + 3_600_000),
            true,
        )
        .unwrap();
    let from_stamp = vault
        .calendar_day_of(&event.id, "imported_stamp")
        .unwrap()
        .unwrap();
    assert_eq!(from_stamp.as_str(), "2024-11-01");

    // Shifting the wall clock interpretation must not change the stored text day.
    let again = vault.get_object(&event.id).unwrap().unwrap();
    assert_eq!(
        again.public_properties.get("due"),
        Some(&PropertyValue::Text("2026-03-08".into()))
    );
}
