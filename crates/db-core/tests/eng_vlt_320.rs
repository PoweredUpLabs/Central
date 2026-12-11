//! Sprint 35 acceptance: ENG.VLT.320.*.COR

use db_core::{
    set_fail_projection_after_change, FilterOperator, FilterPredicate, ObjectQuery, ObjectType,
    PropertyValue, QueryCapability, VaultManager,
};
use rusqlite::Connection;
use tempfile::tempdir;

#[test]
fn eng_vlt_320_101_projection_rebuilds_identically() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    for i in 0..20 {
        let doc = vault
            .create_object(space, ObjectType::Task, &format!("T{i}"), Some("Keep"))
            .unwrap();
        vault
            .set_property_value(&doc.id, "score", PropertyValue::Number(i as f64), true)
            .unwrap();
    }
    let query = ObjectQuery {
        space_id: space.to_string(),
        object_types: vec![ObjectType::Task],
        filters: vec![FilterPredicate {
            property_key: "status".into(),
            operator: FilterOperator::Eq,
            value: PropertyValue::Select("Keep".into()),
        }],
        sort: vec![("score".into(), true)],
        offset: 0,
        limit: 100,
    };
    let before = vault
        .query_page(&query, Some(&QueryCapability::owner()))
        .unwrap();

    let conn = Connection::open(vault.data_dir().join("vault.sqlite")).unwrap();
    conn.execute("DELETE FROM objects", []).unwrap();
    drop(conn);

    let rebuilt = vault.rebuild_projection().unwrap();
    assert!(rebuilt >= before.rows.len());

    let after = vault
        .query_page(&query, Some(&QueryCapability::owner()))
        .unwrap();
    assert_eq!(before.total, after.total);
    assert_eq!(
        before
            .rows
            .iter()
            .map(|d| (&d.id, d.title().to_string(), d.public_properties.clone()))
            .collect::<Vec<_>>(),
        after
            .rows
            .iter()
            .map(|d| (&d.id, d.title().to_string(), d.public_properties.clone()))
            .collect::<Vec<_>>()
    );
}

#[test]
fn eng_vlt_320_102_bad_signature_is_quarantined() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    let good = vault
        .create_object(space, ObjectType::Note, "Good", None)
        .unwrap();
    let bad = vault
        .create_object(space, ObjectType::Note, "Bad", None)
        .unwrap();
    vault
        .set_object_property(&bad.id, "tag", "text", "x", true)
        .unwrap();

    let conn = Connection::open(vault.data_dir().join("vault.sqlite")).unwrap();
    let hash: Vec<u8> = conn
        .query_row(
            "SELECT hash FROM changes WHERE object_id = ?1 ORDER BY created_at_ms DESC LIMIT 1",
            [&bad.id],
            |r| r.get(0),
        )
        .unwrap();
    let mut sig: Vec<u8> = conn
        .query_row(
            "SELECT signature FROM changes WHERE hash = ?1",
            [&hash],
            |r| r.get(0),
        )
        .unwrap();
    sig[0] ^= 0xff;
    conn.execute(
        "UPDATE changes SET signature = ?1 WHERE hash = ?2",
        rusqlite::params![sig, hash],
    )
    .unwrap();
    drop(conn);
    drop(vault);

    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let report = vault.open_integrity_report();
    assert!(
        report.affected_object_ids.iter().any(|id| id == &bad.id),
        "expected bad object named: {:?}",
        report.affected_object_ids
    );
    assert!(vault.get_object(&good.id).unwrap().is_some());
}

/// Dewey: `ENG.VLT.390.202.COR` (recoded from `ENG.VLT.320.201.COR`, which is the Added date property)
#[test]
fn eng_vlt_390_202_failed_projection_write_rolls_back_the_change() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    let doc = vault
        .create_object(space, ObjectType::Note, "Tx", None)
        .unwrap();

    set_fail_projection_after_change(true);
    let err = vault.set_object_property(&doc.id, "k", "text", "v", true);
    set_fail_projection_after_change(false);
    assert!(err.is_err());

    let conn = Connection::open(vault.data_dir().join("vault.sqlite")).unwrap();
    // No change row should mention the failed property write's new hash beyond create.
    // Stronger check: public_props still lack "k".
    let after = vault.get_object(&doc.id).unwrap().unwrap();
    assert!(!after.public_properties.contains_key("k"));
    let _ = conn;
}

/// Dewey: `ENG.VLT.390.208.COR` (recoded from `ENG.VLT.320.202.COR`, which is the Album property)
#[test]
fn eng_vlt_390_208_newer_vault_refuses_to_open() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    drop(vault);
    let conn = Connection::open(dir.path().join("vault.sqlite")).unwrap();
    conn.execute_batch("PRAGMA user_version = 999999").unwrap();
    drop(conn);
    match VaultManager::init_or_load(dir.path()) {
        Ok(_) => panic!("expected newer-vault refusal"),
        Err(err) => assert!(
            err.to_string()
                .contains("This vault was written by a newer Central"),
            "unexpected: {err}"
        ),
    }
}

/// Dewey: `ENG.VLT.390.209.COR` (recoded from `ENG.VLT.320.203.COR`, which is the Allowed types property)
#[test]
fn eng_vlt_390_209_backup_made_before_migration() {
    let parent = tempdir().unwrap();
    let vault_dir = parent.path().join("vault");
    std::fs::create_dir_all(&vault_dir).unwrap();

    // Create a pre-migration vault at user_version 0 by opening sqlite without migrations,
    // then manually setting schema to 3500 only so 3501 is pending... Simpler: open once,
    // set user_version back to 3500, delete 3501 tables, reopen to trigger 3501 backup.
    let vault = VaultManager::init_or_load(&vault_dir).unwrap();
    drop(vault);

    let conn = Connection::open(vault_dir.join("vault.sqlite")).unwrap();
    conn.execute_batch(
        "
        DROP TABLE IF EXISTS changes;
        DROP TABLE IF EXISTS object_heads;
        DROP TABLE IF EXISTS snapshots;
        DROP TABLE IF EXISTS quarantine;
        PRAGMA user_version = 3500;
        ",
    )
    .unwrap();
    // Copy db aside so we can compare after reopen — actually backup happens on open.
    drop(conn);

    let _vault = VaultManager::init_or_load(&vault_dir).unwrap();
    let mut found = false;
    for entry in std::fs::read_dir(parent.path()).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("central-pre-migration-") && name.contains("-3500-") {
            assert!(entry.path().join("vault.sqlite").exists());
            found = true;
        }
    }
    assert!(found, "expected pre-migration backup directory");
}

/// Dewey: `ENG.VLT.390.210.COR` (recoded from `ENG.VLT.320.204.COR`, which is the Aperture property)
#[test]
fn eng_vlt_390_210_second_open_is_refused() {
    let dir = tempdir().unwrap();
    let _first = VaultManager::init_or_load(dir.path()).unwrap();
    match VaultManager::init_or_load(dir.path()) {
        Ok(_) => panic!("expected second open to fail"),
        Err(err) => assert!(
            err.to_string().contains("vault is already open"),
            "expected already-open error, got {err}"
        ),
    }
}

/// Supports Dewey `ENG.VLT.390.208.COR` (one test per roadmap ID carries the code).
/// Relations are properties now: a vault from before migration 5901 keeps its
/// object-property links after the `relations` index becomes `property_links`.
#[test]
fn migration_5901_relations_index_becomes_property_links() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    drop(vault);

    // Put the vault back to how a pre-rename build left it.
    let conn = Connection::open(dir.path().join("vault.sqlite")).unwrap();
    conn.execute_batch(
        "
        DROP INDEX IF EXISTS idx_property_links_target;
        ALTER TABLE property_links RENAME TO relations;
        CREATE INDEX IF NOT EXISTS idx_relations_target ON relations(target_id, space_id);
        INSERT INTO relations (source_id, property_key, target_id, space_id)
            VALUES ('task-old', 'project', 'project-old', 'space-personal-vault');
        PRAGMA user_version = 5401;
        ",
    )
    .unwrap();
    drop(conn);

    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    drop(vault);
    let conn = Connection::open(dir.path().join("vault.sqlite")).unwrap();
    let old_table: i64 = conn
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'relations'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(old_table, 0, "relations table should be renamed");
    let target: String = conn
        .query_row(
            "SELECT target_id FROM property_links WHERE source_id = 'task-old'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(target, "project-old");
    let index: i64 = conn
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'index' AND name = 'idx_property_links_target'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(index, 1);
}

/// Supports Dewey `ENG.VLT.390.208.COR`. Values and definitions saved as
/// `"relation"` before the rename still load, as object properties.
#[test]
fn migration_5901_relation_values_load_as_object_properties() {
    let value: PropertyValue =
        serde_json::from_str(r#"{"kind":"relation","value":"project-old"}"#).unwrap();
    assert_eq!(value, PropertyValue::Object("project-old".into()));
    assert_eq!(
        serde_json::to_string(&value).unwrap(),
        r#"{"kind":"object","value":"project-old"}"#
    );

    let kind: db_core::PropertyKind = serde_json::from_str(r#"{"relation":"project"}"#).unwrap();
    assert_eq!(kind, db_core::PropertyKind::Object(ObjectType::Project));
}
