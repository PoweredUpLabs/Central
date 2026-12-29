//! CNTRL-B-027: upgrading a vault made before encryption at rest leaves no file readable.

use std::fs;
use std::path::{Path, PathBuf};

use db_core::model::file_object::{get_cas_bytes_open, put_cas_bytes};
use db_core::store::at_rest::{is_plaintext_database, open_database};
use db_core::store::migrate::backup_vault_before_migration;
use db_core::{ObjectType, VaultManager};

const SPACE: &str = "space-personal-vault";
/// In every value below, so one scan finds any of them.
const MARK: &str = "Zyxqleft";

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

fn readable(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    files_under(root, &mut files);
    files.retain(|file| {
        fs::read(file)
            .unwrap()
            .windows(MARK.len())
            .any(|w| w == MARK.as_bytes())
    });
    files
}

fn write(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

/// Puts a plaintext database in place of the vault's encrypted one, running `sql` on it.
fn make_database_plain(vault_dir: &Path, sql: &str) {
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
        "PRAGMA plain.user_version = {version}; DETACH DATABASE plain;"
    ))
    .unwrap();
    drop(conn);
    for name in ["vault.sqlite-wal", "vault.sqlite-shm", "vault.header"] {
        let _ = fs::remove_file(vault_dir.join(name));
    }
    fs::rename(plain, vault_dir.join("vault.sqlite")).unwrap();
    let conn = rusqlite::Connection::open(vault_dir.join("vault.sqlite")).unwrap();
    conn.execute_batch(sql).unwrap();
}

const STATE: [&str; 6] = [
    "vault-meta.json",
    "device-display.json",
    "this-device-properties.json",
    "object-files.json",
    "this-device/session.json",
    "sprint33_ai.json",
];

/// Dewey: `ENG.SYN.240.205.COR`
#[test]
fn cntrl_b_027_an_upgraded_vault_leaves_no_file_readable() {
    let root = tempfile::tempdir().unwrap();
    let vault_dir = root.path().join("vault");
    let attached = format!("{MARK}-attached-bytes").into_bytes();
    let thumbnail = format!("{MARK}-thumb").into_bytes();
    let orphan = format!("{MARK}-orphan-bytes").into_bytes();
    let legacy_row = format!("{MARK}-database-row-bytes").into_bytes();

    let vault = VaultManager::init_or_load(&vault_dir).unwrap();
    let doc = vault
        .create_object(SPACE, ObjectType::Note, &format!("{MARK}title"), None)
        .unwrap();
    let from_row = vault
        .create_object(SPACE, ObjectType::Note, "row", None)
        .unwrap();
    // As older builds wrote them: plain files in the CAS.
    let attached_cid = put_cas_bytes(&vault_dir, &attached).unwrap();
    vault
        .set_object_property(&doc.id, "cid", "cid", attached_cid.as_str(), true)
        .unwrap();
    let thumbnail_cid = put_cas_bytes(&vault_dir, &thumbnail).unwrap();
    vault
        .set_object_property(
            &doc.id,
            "thumbnail_cid",
            "cid",
            thumbnail_cid.as_str(),
            true,
        )
        .unwrap();
    put_cas_bytes(&vault_dir, &orphan).unwrap();
    let change_document = vault.get_object(&doc.id).unwrap().unwrap().automerge_bytes;
    drop(vault);

    make_database_plain(
        &vault_dir,
        &format!(
            "CREATE TABLE object_file_blobs (object_id TEXT, blob_key TEXT, bytes BLOB);
             INSERT INTO object_file_blobs VALUES ('{}', 'attachment', X'{}');
             DELETE FROM sprint39_data_flags WHERE flag = 'data_3902';",
            from_row.id,
            hex::encode(&legacy_row)
        ),
    );
    let am = vault_dir.join("automerge").join(format!("{}.am", doc.id));
    let mut document = change_document;
    document.extend_from_slice(MARK.as_bytes());
    write(&am, &document);
    for name in STATE {
        let json = format!("{{\"note\":\"{MARK}\"}}");
        write(&vault_dir.join(name), json.as_bytes());
    }
    for name in ["object-file-bytes/file-1", "android-picker/obj-1"] {
        write(&vault_dir.join(name), format!("{MARK}-file").as_bytes());
    }
    // A copy an earlier schema upgrade left beside the vault.
    let copy = backup_vault_before_migration(&vault_dir, 1).unwrap();
    assert!(!readable(&copy).is_empty());

    let vault = VaultManager::init_or_load(&vault_dir).unwrap();
    assert!(!is_plaintext_database(&vault_dir.join("vault.sqlite")));
    assert_eq!(readable(root.path()), Vec::<PathBuf>::new());

    // Everything is still there for the vault's owner.
    let keys = vault.crypto().unwrap().space_keys_for(SPACE).unwrap();
    let row_cid = db_core::Blake3Hash::from_bytes(&legacy_row);
    for (cid, bytes) in [(&attached_cid, &attached), (&row_cid, &legacy_row)] {
        let read = get_cas_bytes_open(&vault_dir, SPACE, &keys, cid)
            .unwrap()
            .unwrap();
        assert_eq!(&read, bytes);
    }
    assert_eq!(
        vault.read_gallery_thumbnail(&thumbnail_cid).unwrap(),
        thumbnail
    );
    let meta = vault.read_state_file("vault-meta.json").unwrap().unwrap();
    assert!(String::from_utf8(meta).unwrap().contains(MARK));
    drop(vault);

    // A second open changes nothing that was sealed.
    let sealed = fs::read(vault_dir.join("vault-meta.json")).unwrap();
    drop(VaultManager::init_or_load(&vault_dir).unwrap());
    assert_eq!(fs::read(vault_dir.join("vault-meta.json")).unwrap(), sealed);
    assert_eq!(readable(root.path()), Vec::<PathBuf>::new());
}

/// Dewey: `ENG.SYN.240.205.COR`
#[test]
fn cntrl_b_027_a_new_vaults_name_is_not_readable() {
    let root = tempfile::tempdir().unwrap();
    let vault_dir = root.path().join("vault");
    let vault = VaultManager::init_or_load(&vault_dir).unwrap();
    let name = format!("{MARK}-vault-name");
    vault.set_vault_name(&name).unwrap();
    let meta = format!("{{\"vault_name\":\"{name}\"}}");
    vault
        .write_state_file("vault-meta.json", meta.as_bytes())
        .unwrap();
    assert_eq!(readable(root.path()), Vec::<PathBuf>::new());
    assert_eq!(
        vault.read_state_file("vault-meta.json").unwrap().unwrap(),
        meta.into_bytes()
    );
}
