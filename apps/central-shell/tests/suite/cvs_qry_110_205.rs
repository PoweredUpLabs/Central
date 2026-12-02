//! Dewey: `CVS.QRY.110.205.DSK` — group a date property by day, week, month, or year.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::{date_report, group_docs_by_date, DateGrain};
use db_core::{ObjectType, PropertyValue, QueryCapability, VaultManager};
use support::{drive, show, SPACE};

fn task_due(vault: &VaultManager, title: &str, year: i32, month: u32, day: u32) {
    let doc = vault
        .create_object(SPACE, ObjectType::Task, title, Some("Todo"))
        .expect(title);
    vault
        .set_typed_property(
            &doc.id,
            "due",
            PropertyValue::DateTime(db_core::utc_day_millis(year, month, day)),
            true,
        )
        .expect("due");
}

fn titles(group: &db_core::sprint22::DateGroup) -> Vec<String> {
    group.titles()
}

pub fn cvs_qry_110_205_group_date_by_day_week_month_year() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    task_due(&vault, "Apple", 2026, 10, 24);
    task_due(&vault, "Mango", 2026, 10, 23);
    task_due(&vault, "Kiwi", 2026, 10, 21);
    task_due(&vault, "Pear", 2026, 10, 1);
    task_due(&vault, "Fig", 2026, 10, 26);
    task_due(&vault, "Old", 2025, 6, 15);

    let docs = vault
        .query_objects(SPACE, Some(&ObjectType::Task), &[], Some(&owner))
        .expect("tasks");
    assert_eq!(docs.len(), 6);

    let day = group_docs_by_date(&docs, "due", DateGrain::Day);
    let apple_day = day
        .iter()
        .find(|group| group.key == "2026-10-24")
        .expect("apple day");
    assert_eq!(titles(apple_day), vec!["Apple".to_string()]);

    let week = group_docs_by_date(&docs, "due", DateGrain::Week);
    let apple_week = week
        .iter()
        .find(|group| titles(group).iter().any(|title| title == "Apple"))
        .expect("apple week");
    assert!(apple_week.key.starts_with("2026-W"), "{}", apple_week.key);
    for title in ["Apple", "Mango", "Kiwi"] {
        assert!(
            titles(apple_week).iter().any(|row| row == title),
            "{} missing from {}",
            title,
            apple_week.key
        );
    }
    for title in ["Pear", "Fig", "Old"] {
        assert!(
            !titles(apple_week).iter().any(|row| row == title),
            "{title} should be outside {}",
            apple_week.key
        );
    }

    let month = group_docs_by_date(&docs, "due", DateGrain::Month);
    let october = month
        .iter()
        .find(|group| group.key == "2026-10")
        .expect("october");
    assert_eq!(
        titles(october),
        vec![
            "Apple".to_string(),
            "Fig".to_string(),
            "Kiwi".to_string(),
            "Mango".to_string(),
            "Pear".to_string(),
        ]
    );
    let year = group_docs_by_date(&docs, "due", DateGrain::Year);
    let y2026 = year.iter().find(|group| group.key == "2026").expect("2026");
    assert!(titles(y2026).iter().all(|title| title != "Old"));
    let y2025 = year.iter().find(|group| group.key == "2025").expect("2025");
    assert_eq!(titles(y2025), vec!["Old".to_string()]);

    let summary = date_report(&docs, "due");
    assert!(summary.contains("day:"));
    assert!(summary.contains("week:"));
    assert!(summary.contains("month:"));
    assert!(summary.contains("year:"));
    assert!(summary.contains("2026-10-24=Apple"));
    assert!(summary.contains("2026-10="));
    assert!(summary.contains("2025=Old"));
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                date_groups: summary,
                ..Sprint22Surface::default()
            },
            "CVS.QRY.110.205.DSK",
            &expected,
        )
    });
}
