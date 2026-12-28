//! CNTRL-B-027: a vault made before encryption at rest is encrypted when it opens.

use std::fs;
use std::path::{Path, PathBuf};

use db_core::search::SearchOpts;
use db_core::store::at_rest::{is_plaintext_database, open_database};
use db_core::store::encrypt_existing::BACKUP_PREFIX;
use db_core::{ObjectType, QueryCapability, VaultManager};

const TITLE: &str = "Zyxqtitle";
const SPACE: &str = "space-personal-vault";

/// A vault as an earlier build left it: the same, with a plaintext database.
fn plaintext_vault(vault_dir: &Path) -> String {
    let vault = VaultManager::init_or_load(vault_dir).unwrap();
    let doc = vault
        .create_object(SPACE, ObjectType::Note, TITLE, None)
        .unwrap();
    drop(vault);
    let database = vault_dir.join("vault.sqlite");
    let plain = vault_dir.join("plain.sqlite");
    let conn = open_database(vault_dir).unwrap();
    let version: i32 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    conn.execute(
        "ATTACH DATABASE ?1 AS plain KEY ''",
        [plain.to_str().unwrap()],
    )
    .unwrap();
    conn.query_row("SELECT sqlcipher_export('plain')", [], |_| Ok(()))
        .unwrap();
    conn.execute_batch(&format!(
        "PRAGMA plain.user_version = {version}; PRAGMA plain.journal_mode = WAL;
         DETACH DATABASE plain;"
    ))
    .unwrap();
    drop(conn);
    for name in ["vault.sqlite-wal", "vault.sqlite-shm", "vault.header"] {
        let _ = fs::remove_file(vault_dir.join(name));
    }
    fs::rename(plain, &database).unwrap();
    assert!(is_plaintext_database(&database));
    doc.id
}

fn holds_title(path: &Path) -> bool {
    let bytes = fs::read(path).unwrap();
    bytes.windows(TITLE.len()).any(|w| w == TITLE.as_bytes())
}

fn databases_under(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            databases_under(&path, out);
        } else {
            out.push(path);
        }
    }
}

/// Dewey: `ENG.SYN.240.205.COR`
#[test]
fn cntrl_b_027_an_existing_vault_is_encrypted_with_a_backup() {
    let root = tempfile::tempdir().unwrap();
    let vault_dir = root.path().join("vault");
    let id = plaintext_vault(&vault_dir);
    // A copy an earlier schema migration would have left beside the vault.
    let old = db_core::store::migrate::backup_vault_before_migration(&vault_dir, 1).unwrap();
    assert!(is_plaintext_database(&old.join("vault.sqlite")));
    // A half-written copy from a run that stopped.
    fs::write(vault_dir.join("vault.sqlite.encrypting"), b"half").unwrap();

    let vault = VaultManager::init_or_load(&vault_dir).unwrap();
    assert_eq!(vault.get_object(&id).unwrap().unwrap().title(), TITLE);
    let hits = vault
        .search(
            TITLE,
            SearchOpts::default(),
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert!(hits.iter().any(|hit| hit.object_id == id));
    drop(vault);

    let mut files = Vec::new();
    databases_under(root.path(), &mut files);
    let readable: Vec<_> = files.iter().filter(|path| holds_title(path)).collect();
    assert_eq!(readable, Vec::<&PathBuf>::new());
    assert!(!vault_dir.join("vault.sqlite.encrypting").exists());
    assert!(!is_plaintext_database(&old.join("vault.sqlite")));
    let backup = fs::read_dir(root.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with(BACKUP_PREFIX))
        })
        .expect("an encrypted backup beside the vault");
    // Put back in the vault's place, the backup opens with the same key and has it all.
    assert!(!is_plaintext_database(&backup.join("vault.sqlite")));
    fs::copy(backup.join("vault.sqlite"), vault_dir.join("vault.sqlite")).unwrap();
    let vault = VaultManager::init_or_load(&vault_dir).unwrap();
    assert_eq!(vault.get_object(&id).unwrap().unwrap().title(), TITLE);
}

/// Dewey: `ENG.SYN.240.205.COR`
#[test]
fn cntrl_b_027_a_failed_encryption_leaves_the_vault_as_it_was() {
    let root = tempfile::tempdir().unwrap();
    let vault_dir = root.path().join("vault");
    let id = plaintext_vault(&vault_dir);
    let database = vault_dir.join("vault.sqlite");
    // Something in the way of the encrypted copy.
    let in_the_way = vault_dir.join("vault.sqlite.encrypting");
    fs::create_dir(&in_the_way).unwrap();

    assert!(VaultManager::init_or_load(&vault_dir).is_err());
    assert!(is_plaintext_database(&database));
    let conn = rusqlite::Connection::open(&database).unwrap();
    let kept: i64 = conn
        .query_row("SELECT COUNT(*) FROM objects WHERE id = ?1", [&id], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(kept, 1);
    drop(conn);

    fs::remove_dir(&in_the_way).unwrap();
    let vault = VaultManager::init_or_load(&vault_dir).unwrap();
    assert_eq!(vault.get_object(&id).unwrap().unwrap().title(), TITLE);
}
