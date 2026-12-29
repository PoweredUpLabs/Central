//! CNTRL-B-027: thumbnails, space backups and import text are sealed, not readable.

use std::fs;
use std::path::{Path, PathBuf};

use db_core::{ImportSource, ObjectType, VaultManager};
use tempfile::tempdir;

const SPACE: &str = "space-personal-vault";
const TITLE: &str = "Zyxqsidetitle";
const THUMB: &[u8] = b"ZyxqthumbPIXELS-ZyxqthumbPIXELS";
const IMPORTED: &str = "Zyxqimported";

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

fn leaks(root: &Path, words: &[&[u8]]) -> Vec<String> {
    let mut files = Vec::new();
    files_under(root, &mut files);
    let mut found = Vec::new();
    for file in files {
        let mut bytes = fs::read(&file).unwrap();
        bytes.extend_from_slice(file.to_string_lossy().as_bytes());
        for word in words {
            if bytes.windows(word.len()).any(|w| w == *word) {
                found.push(format!(
                    "{} in {}",
                    String::from_utf8_lossy(word),
                    file.display()
                ));
            }
        }
    }
    found
}

#[test]
fn thumbnails_backups_and_imports_leave_nothing_readable() {
    let dir = tempdir().unwrap();
    let backups = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let doc = vault
        .create_object(SPACE, ObjectType::Task, TITLE, Some("Backlog"))
        .unwrap();
    let binding = vault.bind_gallery_thumbnail(&doc.id, THUMB).unwrap();
    assert_eq!(binding.byte_len, THUMB.len());
    assert_eq!(vault.read_gallery_thumbnail(&binding.cid).unwrap(), THUMB);

    vault
        .import_notes(
            SPACE,
            &ImportSource::Markdown {
                filename: "note.md".into(),
                text: format!("# {IMPORTED}\n\nbody"),
            },
        )
        .unwrap();
    let leftovers: Vec<_> = fs::read_dir(std::env::temp_dir())
        .unwrap()
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("central-import-")
                && leaks(&e.path(), &[IMPORTED.as_bytes()]).len() > 0
        })
        .collect();
    assert!(leftovers.is_empty(), "import left a temp file");

    let backup = vault.write_space_backup(SPACE, backups.path(), 1).unwrap();
    let words: [&[u8]; 3] = [TITLE.as_bytes(), b"ZyxqthumbPIXELS", IMPORTED.as_bytes()];
    assert_eq!(leaks(dir.path(), &words), Vec::<String>::new());
    assert_eq!(leaks(backups.path(), &words), Vec::<String>::new());

    let restored = vault.restore_space_backup(&backup).unwrap();
    assert!(!restored.is_empty());
}

#[test]
fn older_plain_thumbnails_and_backups_still_load() {
    let dir = tempdir().unwrap();
    let backups = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let doc = vault
        .create_object(SPACE, ObjectType::Task, TITLE, Some("Backlog"))
        .unwrap();
    let binding = vault.bind_gallery_thumbnail(&doc.id, THUMB).unwrap();
    let path = dir
        .path()
        .join("cas")
        .join(binding.cid.shard_prefix())
        .join(binding.cid.as_str());
    fs::write(&path, THUMB).unwrap();
    assert_eq!(vault.read_gallery_thumbnail(&binding.cid).unwrap(), THUMB);

    let backup = vault.write_space_backup(SPACE, backups.path(), 2).unwrap();
    assert!(fs::read(&backup).unwrap().starts_with(b"CSF1"));
    let legacy = br#"{"format":"central.space-backup/v1","space_id":"s","space_name":"Old","objects":[],"created_at_ms":1}"#;
    fs::write(&backup, legacy).unwrap();
    assert!(vault.restore_space_backup(&backup).is_ok());
}
