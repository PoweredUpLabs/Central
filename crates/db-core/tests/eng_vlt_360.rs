//! Sprint 53 — ENG.VLT.360.*.COR (crash survival, disk-full, backup/restore).

#[path = "support/saved_key.rs"]
mod saved_key;

use db_core::{
    deterministic_crash_schedule, random_crash_schedule, restore_backup, scheduled_backup_open,
    set_abort_after_change, set_fail_disk_full, snapshot_vault_files, write_dated_vault_backup,
    CrashStep, ObjectType, QueryCapability, VaultError, VaultManager, BACKUP_MANIFEST_VERSION,
};
use rusqlite::Connection;
use tempfile::tempdir;

#[test]
fn eng_vlt_360_201_kill_during_idle_keeps_committed_data() {
    // Write 100 committed objects, snapshot on-disk files (as a hard kill would leave
    // them), reopen from the snapshot, and assert integrity + all titles present.
    // In-flight uncommitted transactions are lost by design — see abort injection below.
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    let mut titles = Vec::new();
    for i in 0..100 {
        let title = format!("Committed-{i}");
        vault
            .create_object(space, ObjectType::Note, &title, None)
            .unwrap();
        titles.push(title);
    }

    let snap = dir.path().join("kill-snap");
    snapshot_vault_files(dir.path(), &snap).unwrap();
    saved_key::share_saved_key(dir.path(), &snap);
    drop(vault);

    let vault = VaultManager::init_or_load(&snap).unwrap();
    let report = vault.check_integrity().unwrap();
    assert!(report.sqlite_ok, "integrity: {}", report.sqlite_message);
    assert!(report.bad_change_hashes.is_empty());

    let notes = vault
        .query_objects(
            space,
            Some(&ObjectType::Note),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    let mut found: Vec<_> = notes.iter().map(|d| d.title().to_string()).collect();
    found.sort();
    titles.sort();
    assert_eq!(
        found, titles,
        "every committed object must survive hard kill"
    );

    // Document: uncommitted mid-transaction writes are rolled back.
    set_abort_after_change(true);
    let err = vault.create_object(space, ObjectType::Note, "InFlight", None);
    set_abort_after_change(false);
    assert!(err.is_err(), "in-flight abort must fail");
    let still = vault
        .query_objects(
            space,
            Some(&ObjectType::Note),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert_eq!(still.len(), 100, "uncommitted object must not appear");
}

#[test]
fn eng_vlt_360_202_disk_full_fails_cleanly() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    let kept = vault
        .create_object(space, ObjectType::Note, "BeforeFull", None)
        .unwrap();

    let before_changes: i64 = {
        let conn = Connection::open(vault.data_dir().join("vault.sqlite")).unwrap();
        conn.query_row("SELECT COUNT(*) FROM changes", [], |r| r.get(0))
            .unwrap()
    };

    set_fail_disk_full(true);
    let err = vault.create_object(space, ObjectType::Note, "ShouldFail", None);
    set_fail_disk_full(false);

    match err {
        Err(VaultError::DiskFull) => {}
        other => panic!("expected DiskFull, got {other:?}"),
    }

    // Previous projection remains readable.
    let again = vault.get_object(&kept.id).unwrap().unwrap();
    assert_eq!(again.title(), "BeforeFull");

    let after_changes: i64 = {
        let conn = Connection::open(vault.data_dir().join("vault.sqlite")).unwrap();
        conn.query_row("SELECT COUNT(*) FROM changes", [], |r| r.get(0))
            .unwrap()
    };
    assert_eq!(
        before_changes, after_changes,
        "disk-full must not leave a truncated change row"
    );

    let notes = vault
        .query_objects(
            space,
            Some(&ObjectType::Note),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].title(), "BeforeFull");
}

#[test]
fn eng_vlt_360_203_backup_manifest_matches() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    for i in 0..5 {
        vault
            .create_object(space, ObjectType::Task, &format!("T{i}"), Some("Open"))
            .unwrap();
    }
    let dest = dir.path().join("backup-out");
    let manifest = scheduled_backup_open(&vault, &dest).unwrap();
    assert_eq!(manifest.version, BACKUP_MANIFEST_VERSION);
    assert_eq!(manifest.account_public_key, vault.public_key_hex());
    assert!(manifest.object_count >= 5);
    assert!(dest.join("manifest.toml").is_file());
    assert!(dest.join("vault.sqlite").is_file());

    let loaded = db_core::store::backup::read_manifest(&dest).unwrap();
    assert_eq!(loaded, manifest);
}

#[test]
fn eng_vlt_360_204_restore_query_parity() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path().join("src")).unwrap();
    let space = "space-personal-vault";
    for i in 0..12 {
        vault
            .create_object(space, ObjectType::Note, &format!("Parity-{i}"), None)
            .unwrap();
    }
    let source_page = vault
        .query_objects(
            space,
            Some(&ObjectType::Note),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    let mut source_titles: Vec<_> = source_page.iter().map(|d| d.title().to_string()).collect();
    source_titles.sort();

    let backup = dir.path().join("bak");
    scheduled_backup_open(&vault, &backup).unwrap();
    drop(vault);

    let dest = dir.path().join("restored");
    saved_key::share_saved_key(&dir.path().join("src"), &dest);
    restore_backup(&backup, &dest).unwrap();

    // Non-empty dest must be refused.
    let refuse = restore_backup(&backup, &dest);
    assert!(refuse.is_err(), "restore into non-empty dest must fail");

    let vault = VaultManager::init_or_load(&dest).unwrap();
    let report = vault.check_integrity().unwrap();
    assert!(report.sqlite_ok);
    let restored = vault
        .query_objects(
            space,
            Some(&ObjectType::Note),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    let mut restored_titles: Vec<_> = restored.iter().map(|d| d.title().to_string()).collect();
    restored_titles.sort();
    assert_eq!(source_titles, restored_titles);
}

#[test]
fn eng_vlt_360_crash_schedule_deterministic_subset() {
    let steps = deterministic_crash_schedule();
    assert!(steps.contains(&CrashStep::SimulatedKill));
    assert!(steps.contains(&CrashStep::DiskFullWrite));

    let dir = tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    let mut committed = 0usize;
    for step in steps {
        match step {
            CrashStep::WriteObject => {
                vault
                    .create_object(space, ObjectType::Note, &format!("S{committed}"), None)
                    .unwrap();
                committed += 1;
            }
            CrashStep::Checkpoint => {
                vault.checkpoint_wal().unwrap();
            }
            CrashStep::DiskFullWrite => {
                set_fail_disk_full(true);
                let err = vault.create_object(space, ObjectType::Note, "full", None);
                set_fail_disk_full(false);
                assert!(matches!(err, Err(VaultError::DiskFull)));
            }
            CrashStep::SimulatedKill => {
                let snap = dir.path().join(format!("sched-snap-{committed}"));
                snapshot_vault_files(vault.data_dir(), &snap).unwrap();
                saved_key::share_saved_key(vault.data_dir(), &snap);
                drop(vault);
                vault = VaultManager::init_or_load(&snap).unwrap();
            }
        }
    }
    let notes = vault
        .query_objects(
            space,
            Some(&ObjectType::Note),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert_eq!(notes.len(), committed);
}

#[test]
#[ignore = "slow random crash fuzz; run manually"]
fn eng_vlt_360_crash_schedule_random_fuzz() {
    let steps = random_crash_schedule(64, 0x00C3_A553_u64);
    assert_eq!(steps.len(), 64);
    let dir = tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    let mut committed = 0usize;
    for (i, step) in steps.into_iter().enumerate() {
        match step {
            CrashStep::WriteObject => {
                vault
                    .create_object(space, ObjectType::Note, &format!("R{i}"), None)
                    .unwrap();
                committed += 1;
            }
            CrashStep::Checkpoint => {
                let _ = vault.checkpoint_wal();
            }
            CrashStep::DiskFullWrite => {
                set_fail_disk_full(true);
                let _ = vault.create_object(space, ObjectType::Note, "full", None);
                set_fail_disk_full(false);
            }
            CrashStep::SimulatedKill => {
                let snap = dir.path().join(format!("fuzz-{i}"));
                let _ = snapshot_vault_files(vault.data_dir(), &snap);
                saved_key::share_saved_key(vault.data_dir(), &snap);
                drop(vault);
                vault = VaultManager::init_or_load(if snap.join("vault.sqlite").exists() {
                    snap
                } else {
                    dir.path().to_path_buf()
                })
                .unwrap();
            }
        }
    }
    let _ = write_dated_vault_backup(&vault, &dir.path().join("out"), 1);
    let _ = committed;
}
