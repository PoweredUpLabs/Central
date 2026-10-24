//! Dewey: `ENG.VLT.270.202.COR` — recurring rule creates next object on device.

use db_core::{ObjectType, RecurrenceRule, VaultManager};

#[test]
fn eng_vlt_270_202_recurring_rule_creates_next_on_device() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    let task = vault
        .create_object(space, ObjectType::Task, "Water plants", None)
        .unwrap();

    let day_ms = 86_400_000_i64;
    vault
        .set_recurrence_rule(
            &task.id,
            &RecurrenceRule {
                every_days: 1,
                anchor_ms: 1_000,
                title_template: "Water plants {date}".into(),
            },
        )
        .unwrap();

    let rule = vault.recurrence_rule(&task.id).unwrap().unwrap();
    assert_eq!(rule.every_days, 1);

    // Server never reads the rule.
    let visible = vault.server_visible_properties(&task.id).unwrap();
    assert!(!visible.contains_key("recurrence_rule"));
    let stored = vault.get_object(&task.id).unwrap().unwrap();
    assert!(stored.private_properties.contains_key("recurrence_rule"));
    assert!(!stored.public_properties.contains_key("recurrence_rule"));

    assert!(vault
        .materialize_next_recurrence(&task.id, 1_000)
        .unwrap()
        .is_none());

    let next = vault
        .materialize_next_recurrence(&task.id, 1_000 + day_ms)
        .unwrap()
        .expect("next occurrence");
    assert_ne!(next.id, task.id);
    assert!(next.title().starts_with("Water plants"));
    assert!(vault.recurrence_rule(&next.id).unwrap().is_some());
}
