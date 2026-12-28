//! CNTRL-B-027: vault data is encrypted at rest.

use std::fs;
use std::path::{Path, PathBuf};

use db_core::search::SearchOpts;
use db_core::store::at_rest::{is_plaintext_database, open_database};
use db_core::{ObjectType, QueryCapability, VaultError, VaultManager};
use vault_keys::{MemoryStore, Phrase};

const TITLE: &str = "Zyxqtitle";
const BODY: &str = "Zyxqbody";
const PROPERTY: &str = "Zyxqproperty";
const PROPERTY_KEY: &str = "zyxqkey";
const SPACE: &str = "space-personal-vault";

fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files_under(&path, out);
        } else {
            out.push(path);
        }
    }
}

/// Every file under `root` that names or holds one of `words`, ignoring case.
fn readable_in(root: &Path, words: &[&str]) -> Vec<String> {
    let mut files = Vec::new();
    files_under(root, &mut files);
    let mut found = Vec::new();
    for file in files {
        let mut bytes = fs::read(&file).unwrap();
        bytes.extend_from_slice(file.to_string_lossy().as_bytes());
        bytes.make_ascii_lowercase();
        for word in words {
            let word = word.to_ascii_lowercase();
            if bytes.windows(word.len()).any(|w| w == word.as_bytes()) {
                found.push(format!("{word} in {}", file.display()));
            }
        }
    }
    found
}

/// Dewey: `ENG.SYN.240.205.COR`
#[test]
fn cntrl_b_027_no_vault_data_is_readable_in_any_file() {
    let root = tempfile::tempdir().unwrap();
    let vault_dir = root.path().join("vault");
    let vault = VaultManager::init_or_load(&vault_dir).unwrap();
    let doc = vault
        .create_object(SPACE, ObjectType::Note, TITLE, None)
        .unwrap();
    vault.append_block(&doc.id, BODY).unwrap();
    vault
        .set_object_property(&doc.id, PROPERTY_KEY, "text", PROPERTY, true)
        .unwrap();
    let hits = vault
        .search(
            TITLE,
            SearchOpts::default(),
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert!(hits.iter().any(|hit| hit.object_id == doc.id));

    let words = [TITLE, BODY, PROPERTY, PROPERTY_KEY];
    // While open, with the write-ahead log, and after closing.
    assert_eq!(readable_in(root.path(), &words), Vec::<String>::new());
    drop(vault);
    assert_eq!(readable_in(root.path(), &words), Vec::<String>::new());
    assert!(!is_plaintext_database(&vault_dir.join("vault.sqlite")));

    // The saved key opens it again.
    let vault = VaultManager::init_or_load(&vault_dir).unwrap();
    assert_eq!(vault.get_object(&doc.id).unwrap().unwrap().title(), TITLE);
    drop(vault);
    let conn = open_database(&vault_dir).unwrap();
    let objects: i64 = conn
        .query_row("SELECT COUNT(*) FROM objects", [], |row| row.get(0))
        .unwrap();
    assert!(objects > 0);
    drop(conn);

    // Without the key, or with another one, nothing can be read.
    let plain = rusqlite::Connection::open(vault_dir.join("vault.sqlite")).unwrap();
    assert!(plain
        .query_row("SELECT COUNT(*) FROM objects", [], |row| row
            .get::<_, i64>(0))
        .is_err());
    drop(plain);
    let other =
        VaultManager::init_with_phrase(&vault_dir, &Phrase::generate(), &MemoryStore::new());
    assert!(matches!(other, Err(VaultError::WrongVaultKey)));
}
