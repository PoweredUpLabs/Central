//! Dewey: `ENG.VLT.270.201.COR` — reminder data; offline snooze wins.

use db_core::{ObjectType, PropertyValue, ReminderData, VaultManager};

#[test]
fn eng_vlt_270_201_reminder_data_offline_snooze_wins() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    let task = vault
        .create_object(space, ObjectType::Task, "Call bank", None)
        .unwrap();

    vault
        .set_reminder(
            &task.id,
            &ReminderData {
                body: "Bring statements".into(),
                fire_at_ms: 1_000,
            },
        )
        .unwrap();

    let reminder = vault.reminder_data(&task.id).unwrap().unwrap();
    assert_eq!(reminder.body, "Bring statements");

    // Server-visible surface must not include the reminder body.
    let visible = vault.server_visible_properties(&task.id).unwrap();
    assert!(!visible.contains_key("reminder"));
    let stored = vault.get_object(&task.id).unwrap().unwrap();
    assert!(stored.private_properties.contains_key("reminder"));
    assert!(!stored.public_properties.contains_key("reminder"));

    vault.snooze_reminder_offline(&task.id, 2_000).unwrap();
    let local = vault.get_object(&task.id).unwrap().unwrap();
    let mut remote = local.clone();
    remote.private_properties.insert(
        "reminder_snooze_until".into(),
        PropertyValue::Number(5_000.0),
    );

    let merged = vault.merge_reminder_snooze(&local, &remote).unwrap();
    assert_eq!(
        merged
            .private_properties
            .get("reminder_snooze_until")
            .and_then(PropertyValue::as_number),
        Some(5_000.0)
    );

    assert!(!vault
        .evaluate_reminder_after_decrypt(&task.id, 4_000)
        .unwrap());
    assert!(vault
        .evaluate_reminder_after_decrypt(&task.id, 5_000)
        .unwrap());
}
