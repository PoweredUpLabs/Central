//! Dewey: `ENG.VLT.270.101.COR` — today/tomorrow journal and week page.

use db_core::{CalendarDay, JournalMention, ObjectType, QueryCapability, VaultManager};

#[test]
fn eng_vlt_270_101_today_tomorrow_journal_and_week_page() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    let today = CalendarDay::parse("2026-10-24").unwrap();
    let week = today.iso_week_id().unwrap();

    let today_page = vault
        .open_journal_mention(space, JournalMention::Today, &today)
        .unwrap();
    assert_eq!(today_page.title(), "2026-10-24");

    let tomorrow_page = vault
        .open_journal_mention(space, JournalMention::Tomorrow, &today)
        .unwrap();
    assert_eq!(tomorrow_page.title(), "2026-10-25");

    let again = vault
        .open_journal_mention(space, JournalMention::Today, &today)
        .unwrap();
    assert_eq!(again.id, today_page.id);

    assert_eq!(JournalMention::parse("TODAY"), Some(JournalMention::Today));
    assert_eq!(
        JournalMention::parse("tomorrow"),
        Some(JournalMention::Tomorrow)
    );

    let linked = vault
        .create_object(space, ObjectType::Task, "Ship sprint", None)
        .unwrap();
    vault
        .set_typed_property(
            &linked.id,
            "week_of",
            db_core::PropertyValue::Text(week.clone()),
            true,
        )
        .unwrap();

    let week_rows = vault
        .week_page_objects(space, &week, &QueryCapability::owner())
        .unwrap();
    let titles: Vec<_> = week_rows
        .iter()
        .map(|doc| doc.title().to_string())
        .collect();
    assert!(titles.iter().any(|t| t == "2026-10-24"));
    assert!(titles.iter().any(|t| t == "2026-10-25"));
    assert!(titles.iter().any(|t| t == "Ship sprint"));
}
