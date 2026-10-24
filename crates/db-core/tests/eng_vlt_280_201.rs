//! Dewey: `ENG.VLT.280.201.COR` — scheduled local backup of a space.

use db_core::{ObjectType, QueryCapability, VaultManager};

#[test]
fn eng_vlt_280_201_scheduled_local_backup_of_a_space() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = vault.create_space("Archive", true).unwrap();
    vault
        .create_object(&space.space_id, ObjectType::Note, "Keep me", None)
        .unwrap();

    let schedule = vault
        .schedule_space_backup(&space.space_id, 24, 1_000)
        .unwrap();
    assert_eq!(schedule.every_hours, 24);
    assert_eq!(schedule.next_due_ms, 1_000 + 24 * 3_600_000);

    let backup_root = dir.path().join("local-backups");
    assert!(vault
        .run_due_space_backup(&space.space_id, 2_000, &backup_root)
        .unwrap()
        .is_none());

    let path = vault
        .run_due_space_backup(&space.space_id, schedule.next_due_ms, &backup_root)
        .unwrap()
        .expect("backup written");
    assert!(path.is_file());

    let restored_space = vault.restore_space_backup(&path).unwrap();
    assert_ne!(restored_space, space.space_id);
    let notes = vault
        .query_objects(
            &restored_space,
            Some(&ObjectType::Note),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].title(), "Keep me");
}
