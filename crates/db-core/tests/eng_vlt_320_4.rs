//! Sprint 42: ENG.VLT.320.401 / ENG.VLT.320.402

use db_core::{ObjectType, PropertyValue, VaultManager};
use rusqlite::Connection;
use tempfile::tempdir;
use vault_keys::{MemoryStore, Phrase};

#[test]
fn eng_vlt_320_401_payload_on_disk_is_sealed() {
    let dir = tempdir().unwrap();
    let store = MemoryStore::new();
    let phrase = Phrase::generate();
    let vault = VaultManager::init_with_phrase(dir.path(), &phrase, &store).unwrap();
    let space = "space-personal-vault";
    let marker = "SEAL_MARKER_TITLE_XYZ_42";
    let doc = vault
        .create_object(space, ObjectType::Note, marker, None)
        .unwrap();

    let conn = Connection::open(vault.data_dir().join("vault.sqlite")).unwrap();
    let payloads: Vec<Vec<u8>> = conn
        .prepare("SELECT payload FROM changes WHERE object_id = ?1")
        .unwrap()
        .query_map([&doc.id], |row| row.get(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert!(!payloads.is_empty());
    for p in &payloads {
        let as_str = String::from_utf8_lossy(p);
        assert!(
            !as_str.contains(marker),
            "marker leaked into on-disk payload"
        );
        assert!(
            p.starts_with(b"C42S"),
            "payload should start with seal magic"
        );
    }
    drop(conn);

    let store2 = MemoryStore::new();
    // Re-open with same phrase/store contents: put phrase+device into a fresh MemoryStore
    // by reusing the same store reference for reopen.
    drop(vault);
    let vault2 = VaultManager::init_with_phrase(dir.path(), &phrase, &store).unwrap();
    let _ = store2;
    let again = vault2.get_object(&doc.id).unwrap().unwrap();
    assert_eq!(again.title(), marker);
}

#[test]
fn eng_vlt_320_402_no_secret_in_vault_folder() {
    let dir = tempdir().unwrap();
    let store = MemoryStore::new();
    let phrase = Phrase::generate();
    let vault = VaultManager::init_with_phrase(dir.path(), &phrase, &store).unwrap();
    let account_pk = vault.account_public_bytes().unwrap();
    let device_sk = {
        let crypto = vault.crypto().unwrap();
        crypto.device_signing.to_bytes()
    };
    let account_sk = {
        let crypto = vault.crypto().unwrap();
        crypto.account_signing.to_bytes()
    };
    drop(vault);

    fn scan(path: &std::path::Path, needles: &[&[u8]]) {
        if path.is_dir() {
            for entry in std::fs::read_dir(path).unwrap() {
                let entry = entry.unwrap();
                scan(&entry.path(), needles);
            }
            return;
        }
        let bytes = std::fs::read(path).unwrap_or_default();
        for n in needles {
            assert!(
                !bytes.windows(n.len()).any(|w| w == *n),
                "secret bytes found in {}",
                path.display()
            );
        }
    }
    scan(dir.path(), &[&account_sk, &device_sk]);

    let dir_b = tempdir().unwrap();
    let store_b = MemoryStore::new();
    let vault_b = VaultManager::init_with_phrase(dir_b.path(), &phrase, &store_b).unwrap();
    assert_eq!(vault_b.account_public_bytes().unwrap(), account_pk);
}
