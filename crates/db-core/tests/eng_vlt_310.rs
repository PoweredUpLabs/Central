//! Sprint 35 acceptance: ENG.VLT.310.*.COR

use automerge::{AutoCommit, ReadDoc, ScalarValue, Value};
use db_core::{ObjectQuery, ObjectType, PropertyValue, QueryCapability, VaultManager};
use rusqlite::Connection;
use tempfile::tempdir;

fn open_vault() -> (tempfile::TempDir, VaultManager) {
    let dir = tempdir().expect("tempdir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    (dir, vault)
}

/// Dewey: `ENG.VLT.390.201.COR` (recoded from `ENG.VLT.310.201.COR`, which is the Agent type)
#[test]
fn eng_vlt_390_201_property_write_appends_a_change() {
    let (_dir, vault) = open_vault();
    let space = "space-personal-vault";
    let doc = vault
        .create_object(space, ObjectType::Task, "Write path", None)
        .unwrap();
    let heads_before = vault.object_heads(&doc.id).unwrap();
    let conn = Connection::open(vault.data_dir().join("vault.sqlite")).unwrap();
    let before: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM changes WHERE object_id = ?1",
            [&doc.id],
            |r| r.get(0),
        )
        .unwrap();

    vault
        .set_object_property(&doc.id, "priority_score", "number", "9", true)
        .unwrap();

    let after: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM changes WHERE object_id = ?1",
            [&doc.id],
            |r| r.get(0),
        )
        .unwrap();
    assert!(after > before, "expected a new change row");
    let heads_after = vault.object_heads(&doc.id).unwrap();
    assert_ne!(heads_before, heads_after);
}

/// Dewey: `ENG.VLT.390.203.COR` (recoded from `ENG.VLT.310.202.COR`, which is the Audio type)
#[test]
fn eng_vlt_390_203_heads_readable_without_loading_document() {
    let (_dir, vault) = open_vault();
    let space = "space-personal-vault";
    let doc = vault
        .create_object(space, ObjectType::Note, "Heads", None)
        .unwrap();
    vault
        .set_object_property(&doc.id, "status", "select", "A", true)
        .unwrap();
    vault
        .set_object_property(&doc.id, "status", "select", "B", true)
        .unwrap();
    vault
        .set_object_property(&doc.id, "status", "select", "C", true)
        .unwrap();

    let heads = vault.object_heads(&doc.id).unwrap();
    let conn = Connection::open(vault.data_dir().join("vault.sqlite")).unwrap();
    let doc_bytes: Vec<u8> = conn
        .query_row(
            "SELECT doc FROM snapshots WHERE object_id = ?1",
            [&doc.id],
            |r| r.get(0),
        )
        .unwrap();
    let mut am = AutoCommit::load(&doc_bytes).unwrap();
    let doc_heads: Vec<[u8; 32]> = am.get_heads().into_iter().map(|h| h.0).collect();
    let mut a = heads.clone();
    let mut b = doc_heads;
    a.sort();
    b.sort();
    assert_eq!(a, b);
}

/// Dewey: `ENG.VLT.390.204.COR` (recoded from `ENG.VLT.310.203.COR`, which is the Book type)
#[test]
fn eng_vlt_390_204_values_are_native_in_the_document() {
    let (_dir, vault) = open_vault();
    let space = "space-personal-vault";
    let doc = vault
        .create_object(space, ObjectType::Task, "Native", None)
        .unwrap();
    vault
        .set_object_property(&doc.id, "priority_score", "number", "42.5", true)
        .unwrap();

    let conn = Connection::open(vault.data_dir().join("vault.sqlite")).unwrap();
    let doc_bytes: Vec<u8> = conn
        .query_row(
            "SELECT doc FROM snapshots WHERE object_id = ?1",
            [&doc.id],
            |r| r.get(0),
        )
        .unwrap();
    let am = AutoCommit::load(&doc_bytes).unwrap();
    let (Value::Object(_), map_id) = am.get(automerge::ROOT, "public_props").unwrap().unwrap()
    else {
        panic!("public_props missing");
    };
    let (val, _) = am.get(&map_id, "priority_score").unwrap().unwrap();
    match val {
        Value::Scalar(s) => match s.as_ref() {
            ScalarValue::F64(n) => assert!((*n - 42.5).abs() < f64::EPSILON),
            other => panic!("expected F64, got {other:?}"),
        },
        other => panic!("expected scalar, got {other:?}"),
    }
}

fn secrets_path(data_dir: &std::path::Path) -> std::path::PathBuf {
    let mut p = data_dir.as_os_str().to_os_string();
    p.push(".secrets");
    std::path::PathBuf::from(p)
}

/// Dewey: `ENG.VLT.390.205.COR` (recoded from `ENG.VLT.310.204.COR`, which is the Bookmark type)
#[test]
fn eng_vlt_390_205_two_replicas_converge() {
    let dir_a = tempdir().unwrap();
    let dir_b = tempdir().unwrap();

    // Same identity on both replicas (sibling sealed secret store).
    let vault_a = VaultManager::init_or_load(dir_a.path()).unwrap();
    std::fs::create_dir_all(dir_b.path()).unwrap();
    std::fs::copy(secrets_path(dir_a.path()), secrets_path(dir_b.path())).unwrap();
    drop(vault_a);

    let vault_a = VaultManager::init_or_load(dir_a.path()).unwrap();
    let vault_b = VaultManager::init_or_load(dir_b.path()).unwrap();
    assert_eq!(vault_a.public_key_hex(), vault_b.public_key_hex());

    let space = "space-personal-vault";
    let created = vault_a
        .create_object_with_id("obj-shared", space, ObjectType::Note, "Shared", None)
        .unwrap();

    // Copy create changes A → B.
    let missing = vault_a.changes_missing_from(&created.id, &[]).unwrap();
    vault_b.apply_remote_changes(&missing).unwrap();

    vault_a
        .set_property_value(&created.id, "x", PropertyValue::Text("from-a".into()), true)
        .unwrap();
    vault_b
        .set_property_value(&created.id, "y", PropertyValue::Text("from-b".into()), true)
        .unwrap();

    let heads_b = vault_b.object_heads(&created.id).unwrap();
    let to_b = vault_a.changes_missing_from(&created.id, &heads_b).unwrap();
    vault_b.apply_remote_changes(&to_b).unwrap();

    let heads_a = vault_a.object_heads(&created.id).unwrap();
    let to_a = vault_b.changes_missing_from(&created.id, &heads_a).unwrap();
    vault_a.apply_remote_changes(&to_a).unwrap();

    let a = vault_a.get_object(&created.id).unwrap().unwrap();
    let b = vault_b.get_object(&created.id).unwrap().unwrap();
    assert_eq!(
        a.public_properties.get("x"),
        Some(&PropertyValue::Text("from-a".into()))
    );
    assert_eq!(
        b.public_properties.get("x"),
        Some(&PropertyValue::Text("from-a".into()))
    );
    assert_eq!(
        a.public_properties.get("y"),
        Some(&PropertyValue::Text("from-b".into()))
    );
    assert_eq!(
        b.public_properties.get("y"),
        Some(&PropertyValue::Text("from-b".into()))
    );

    // Concurrent clash on the same property.
    vault_a
        .set_property_value(&created.id, "clash", PropertyValue::Text("a".into()), true)
        .unwrap();
    vault_b
        .set_property_value(&created.id, "clash", PropertyValue::Text("b".into()), true)
        .unwrap();

    let heads_b = vault_b.object_heads(&created.id).unwrap();
    let to_b = vault_a.changes_missing_from(&created.id, &heads_b).unwrap();
    vault_b.apply_remote_changes(&to_b).unwrap();
    let heads_a = vault_a.object_heads(&created.id).unwrap();
    let to_a = vault_b.changes_missing_from(&created.id, &heads_a).unwrap();
    vault_a.apply_remote_changes(&to_a).unwrap();

    let a = vault_a.get_object(&created.id).unwrap().unwrap();
    let b = vault_b.get_object(&created.id).unwrap().unwrap();
    assert!(matches!(
        a.public_properties.get("clash"),
        Some(PropertyValue::MultiValueConflict(_))
    ));
    assert!(matches!(
        b.public_properties.get("clash"),
        Some(PropertyValue::MultiValueConflict(_))
    ));
}

/// Dewey: `ENG.VLT.390.206.COR` (recoded from `ENG.VLT.310.205.COR`, which is the Collection type)
#[test]
fn eng_vlt_390_206_history_survives_150_edits() {
    let dir_a = tempdir().unwrap();
    let dir_b = tempdir().unwrap();
    let vault_a = VaultManager::init_or_load(dir_a.path()).unwrap();
    std::fs::create_dir_all(dir_b.path()).unwrap();
    std::fs::copy(secrets_path(dir_a.path()), secrets_path(dir_b.path())).unwrap();
    drop(vault_a);

    let vault_a = VaultManager::init_or_load(dir_a.path()).unwrap();
    let vault_b = VaultManager::init_or_load(dir_b.path()).unwrap();
    let space = "space-personal-vault";
    let doc = vault_a
        .create_object_with_id("obj-hist", space, ObjectType::Note, "Hist", None)
        .unwrap();
    let missing = vault_a.changes_missing_from(&doc.id, &[]).unwrap();
    vault_b.apply_remote_changes(&missing).unwrap();

    // Capture B's heads after create (old state).
    let old_heads_b = vault_b.object_heads(&doc.id).unwrap();

    for i in 0..150 {
        vault_a
            .set_property_value(&doc.id, "n", PropertyValue::Number(i as f64), true)
            .unwrap();
    }
    let to_b = vault_a.changes_missing_from(&doc.id, &old_heads_b).unwrap();
    vault_b.apply_remote_changes(&to_b).unwrap();

    vault_b
        .set_property_value(&doc.id, "from_b", PropertyValue::Text("ok".into()), true)
        .unwrap();
    let heads_a = vault_a.object_heads(&doc.id).unwrap();
    let to_a = vault_b.changes_missing_from(&doc.id, &heads_a).unwrap();
    vault_a.apply_remote_changes(&to_a).unwrap();

    let a = vault_a.get_object(&doc.id).unwrap().unwrap();
    let b = vault_b.get_object(&doc.id).unwrap().unwrap();
    assert_eq!(
        a.public_properties.get("from_b"),
        b.public_properties.get("from_b")
    );
    assert_eq!(a.public_properties.get("n"), b.public_properties.get("n"));
}

/// Dewey: `ENG.VLT.390.207.COR` (recoded from `ENG.VLT.310.206.COR`, which is the Company type)
#[test]
fn eng_vlt_390_207_malformed_identity_is_an_error() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    drop(vault);
    // Corrupt the sealed secret store so the vault cannot recover its phrase/keys.
    let path = secrets_path(dir.path());
    std::fs::write(&path, b"not-a-valid-sealed-store").unwrap();
    match VaultManager::init_or_load(dir.path()) {
        Ok(_) => panic!("expected malformed identity error"),
        Err(err) => assert!(
            err.to_string().contains("malformed")
                || err.to_string().contains("32-byte")
                || err.to_string().contains("auth")
                || err.to_string().contains("seal")
                || err.to_string().contains("secret")
                || err.to_string().contains("open")
                || err.to_string().contains("Invalid"),
            "unexpected error: {err}"
        ),
    }
}

#[test]
fn eng_vlt_310_101_query_page_filters_sorts_and_pages() {
    let (_dir, vault) = open_vault();
    let space = "space-personal-vault";
    for i in 0..500 {
        let status = if i % 2 == 0 { "Keep" } else { "Drop" };
        let doc = vault
            .create_object(
                space,
                ObjectType::Task,
                &format!("Item {i:03}"),
                Some(status),
            )
            .unwrap();
        vault
            .set_property_value(&doc.id, "score", PropertyValue::Number(i as f64), true)
            .unwrap();
    }

    let page = vault
        .query_page(
            &ObjectQuery {
                space_id: space.to_string(),
                object_types: vec![ObjectType::Task],
                filters: vec![db_core::FilterPredicate {
                    property_key: "status".into(),
                    operator: db_core::FilterOperator::Eq,
                    value: PropertyValue::Select("Keep".into()),
                }],
                sort: vec![("score".into(), false)],
                offset: 0,
                limit: 50,
            },
            Some(&QueryCapability::owner()),
        )
        .unwrap();

    assert_eq!(page.total, 250);
    assert_eq!(page.rows.len(), 50);
    // Descending scores among Keep items: 498, 496, ...
    let scores: Vec<f64> = page
        .rows
        .iter()
        .map(|d| {
            d.public_properties
                .get("score")
                .and_then(|v| v.as_number())
                .unwrap()
        })
        .collect();
    assert!(scores.windows(2).all(|w| w[0] >= w[1]));
    assert_eq!(scores[0], 498.0);
}
