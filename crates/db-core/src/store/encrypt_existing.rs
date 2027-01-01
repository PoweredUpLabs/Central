//! Encrypts the database of a vault made before encryption at rest (CNTRL-B-027).
//!
//! The plaintext database is replaced only after an encrypted copy of it has been
//! checked table by table and a second, encrypted backup has been written. Until
//! the final rename, a failure or a crash leaves the plaintext vault as it was,
//! and the next open starts again.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::types::ValueRef;
use rusqlite::{params, Connection};
use zeroize::Zeroizing;

use crate::store::at_rest::{self, DbKey};
use crate::store::migrate::{self, LATEST_MIGRATION};
use crate::vault::VaultError;

const DATABASE: &str = "vault.sqlite";
/// The encrypted copy while it is being written and checked.
const COPY: &str = "vault.sqlite.encrypting";
/// Start of the name of the folder, beside the vault, that keeps the encrypted backup.
pub const BACKUP_PREFIX: &str = "central-pre-encryption-";

fn failed(what: impl std::fmt::Display) -> VaultError {
    VaultError::InvalidInput(format!(
        "Central couldn't encrypt this vault, so it was left unchanged: {what}"
    ))
}

/// Encrypts the plaintext database in `vault_dir` with `key`, then the copies of it that
/// earlier schema migrations left beside the vault. The caller holds the vault lock.
pub(crate) fn encrypt_vault(
    vault_dir: &Path,
    key: &DbKey,
    account: &str,
) -> Result<(), VaultError> {
    let database = vault_dir.join(DATABASE);
    let copy = vault_dir.join(COPY);
    // Left by a run that stopped part way. The plaintext database is still the vault.
    remove_database(&copy)?;
    let digest = write_encrypted_copy(&database, &copy, key).inspect_err(|_| {
        let _ = remove_database(&copy);
    })?;
    let Some(digest) = digest else {
        // Written by a newer Central: opening it refuses, so change nothing.
        return Ok(());
    };
    let result = verify(&copy, key, &digest)
        .and_then(|()| keep_backup(vault_dir, &copy, key, account, &digest))
        .and_then(|()| swap_in(vault_dir, &copy, &database, account));
    if result.is_err() {
        let _ = remove_database(&copy);
    }
    result?;
    encrypt_earlier_backups(vault_dir, key, account);
    Ok(())
}

/// Copies `database` into a new encrypted database at `copy` and returns the digest of
/// what was copied, or `None` when a newer Central wrote it.
fn write_encrypted_copy(
    database: &Path,
    copy: &Path,
    key: &DbKey,
) -> Result<Option<[u8; 32]>, VaultError> {
    let conn = Connection::open(database).map_err(failed)?;
    // Folds the write-ahead log into the database, so no plaintext log outlives it.
    let mode: String = conn
        .query_row("PRAGMA journal_mode = DELETE", [], |row| row.get(0))
        .map_err(failed)?;
    if !mode.eq_ignore_ascii_case("delete") {
        return Err(failed("the database is in use"));
    }
    let version: i32 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(failed)?;
    if version > LATEST_MIGRATION {
        return Ok(None);
    }
    let digest = digest(&conn)?;
    let path = copy.to_str().ok_or_else(|| failed("the folder name"))?;
    let raw = Zeroizing::new(key.raw_literal());
    conn.execute(
        "ATTACH DATABASE ?1 AS encrypted KEY ?2",
        params![path, *raw],
    )
    .map_err(failed)?;
    conn.query_row("SELECT sqlcipher_export('encrypted')", [], |_| Ok(()))
        .map_err(failed)?;
    conn.execute_batch(&format!(
        "PRAGMA encrypted.user_version = {version}; DETACH DATABASE encrypted;"
    ))
    .map_err(failed)?;
    Ok(Some(digest))
}

/// Opens an encrypted database with the key and checks it holds exactly `expected`.
fn verify(path: &Path, key: &DbKey, expected: &[u8; 32]) -> Result<(), VaultError> {
    if at_rest::is_plaintext_database(path) {
        return Err(failed("the copy isn't encrypted"));
    }
    let conn = Connection::open(path).map_err(failed)?;
    key.apply(&conn).map_err(failed)?;
    let check: String = conn
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(failed)?;
    if check != "ok" {
        return Err(failed("the copy failed its integrity check"));
    }
    if &digest(&conn)? != expected {
        return Err(failed("the copy doesn't match the vault"));
    }
    drop(conn);
    // Open with write access: Windows FlushFileBuffers (sync_all) returns os error 5
    // on a read-only handle (#1195).
    fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .and_then(|file| file.sync_all())
        .map_err(failed)
}

/// Digest of the schema version, every table's definition and every row, whatever the
/// order rows come back in.
fn digest(conn: &Connection) -> Result<[u8; 32], VaultError> {
    let mut all = blake3::Hasher::new();
    let version: i32 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(failed)?;
    all.update(&version.to_le_bytes());
    let mut stmt = conn
        .prepare("SELECT type, name, IFNULL(sql, '') FROM sqlite_master ORDER BY type, name")
        .map_err(failed)?;
    let schema = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .and_then(Iterator::collect::<Result<Vec<_>, _>>)
        .map_err(failed)?;
    for (kind, name, sql) in schema {
        hash_part(&mut all, kind.as_bytes());
        hash_part(&mut all, name.as_bytes());
        // A virtual table's rows are in its shadow tables, which are tables too.
        if kind != "table" || sql.starts_with("CREATE VIRTUAL TABLE") {
            continue;
        }
        let quoted = name.replace('"', "\"\"");
        let mut rows_stmt = conn
            .prepare(&format!("SELECT * FROM \"{quoted}\""))
            .map_err(failed)?;
        let columns = rows_stmt.column_count();
        let mut rows = rows_stmt.query([]).map_err(failed)?;
        let mut hashes: Vec<[u8; 32]> = Vec::new();
        while let Some(row) = rows.next().map_err(failed)? {
            let mut one = blake3::Hasher::new();
            for column in 0..columns {
                match row.get_ref(column).map_err(failed)? {
                    ValueRef::Null => hash_part(&mut one, b"n"),
                    ValueRef::Integer(v) => {
                        hash_part(&mut one, b"i");
                        hash_part(&mut one, &v.to_le_bytes());
                    }
                    ValueRef::Real(v) => {
                        hash_part(&mut one, b"r");
                        hash_part(&mut one, &v.to_bits().to_le_bytes());
                    }
                    ValueRef::Text(v) => {
                        hash_part(&mut one, b"t");
                        hash_part(&mut one, v);
                    }
                    ValueRef::Blob(v) => {
                        hash_part(&mut one, b"b");
                        hash_part(&mut one, v);
                    }
                }
            }
            hashes.push(*one.finalize().as_bytes());
        }
        hashes.sort_unstable();
        all.update(&(hashes.len() as u64).to_le_bytes());
        for hash in hashes {
            all.update(&hash);
        }
    }
    Ok(*all.finalize().as_bytes())
}

fn hash_part(hasher: &mut blake3::Hasher, bytes: &[u8]) {
    hasher.update(&(bytes.len() as u64).to_le_bytes());
    hasher.update(bytes);
}

/// Keeps a checked, encrypted copy of the vault's database in a folder beside the vault.
fn keep_backup(
    vault_dir: &Path,
    copy: &Path,
    key: &DbKey,
    account: &str,
    digest: &[u8; 32],
) -> Result<(), VaultError> {
    let parent = vault_dir
        .parent()
        .ok_or_else(|| failed("no folder to keep a backup in"))?;
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let dest = parent.join(format!(
        "{BACKUP_PREFIX}{}-{ms}",
        migrate::migration_backup_vault_tag(vault_dir)
    ));
    fs::create_dir_all(&dest).map_err(failed)?;
    let database = dest.join(DATABASE);
    fs::copy(copy, &database).map_err(failed)?;
    at_rest::write_header(&dest, account)?;
    verify(&database, key, digest)
}

/// Puts the checked copy in the plaintext database's place in one step.
fn swap_in(
    vault_dir: &Path,
    copy: &Path,
    database: &Path,
    account: &str,
) -> Result<(), VaultError> {
    // A log left beside the plaintext database must never be read against the new one.
    let wal = sidecar(database, "-wal");
    if fs::metadata(&wal).is_ok_and(|meta| meta.len() > 0) {
        return Err(failed("the database is in use"));
    }
    for path in [wal, sidecar(database, "-shm")] {
        remove_if_there(&path).map_err(failed)?;
    }
    at_rest::write_header(vault_dir, account)?;
    fs::rename(copy, database).map_err(failed)?;
    // Makes the rename last through a power cut. Folders can't be opened on Windows.
    #[cfg(unix)]
    fs::File::open(vault_dir)
        .and_then(|dir| dir.sync_all())
        .map_err(failed)?;
    Ok(())
}

/// Encrypts, in place, the copies of this vault that schema migrations made before the
/// vault was encrypted. A copy that can't be encrypted stays as it was.
fn encrypt_earlier_backups(vault_dir: &Path, key: &DbKey, account: &str) {
    let Some(parent) = vault_dir.parent() else {
        return;
    };
    let prefix = format!(
        "central-pre-migration-{}-",
        migrate::migration_backup_vault_tag(vault_dir)
    );
    let Ok(entries) = fs::read_dir(parent) else {
        return;
    };
    for entry in entries.flatten() {
        let folder = entry.path();
        let database = folder.join(DATABASE);
        if !entry.file_name().to_string_lossy().starts_with(&prefix)
            || !at_rest::is_plaintext_database(&database)
        {
            continue;
        }
        // Another vault may have been in this folder before.
        if at_rest::account_without_key(&folder).as_deref() != Some(account) {
            continue;
        }
        let copy = folder.join(COPY);
        let done = remove_database(&copy)
            .and_then(|()| write_encrypted_copy(&database, &copy, key))
            .and_then(|digest| match digest {
                Some(digest) => verify(&copy, key, &digest)
                    .and_then(|()| swap_in(&folder, &copy, &database, account)),
                None => Ok(()),
            });
        if let Err(err) = done {
            tracing::warn!(%err, "an earlier copy of the vault is still unencrypted");
            let _ = remove_database(&copy);
        }
    }
}

fn sidecar(database: &Path, suffix: &str) -> PathBuf {
    let mut path = database.as_os_str().to_os_string();
    path.push(suffix);
    PathBuf::from(path)
}

fn remove_if_there(path: &Path) -> std::io::Result<()> {
    match fs::remove_file(path) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(err),
        _ => Ok(()),
    }
}

/// Removes a database made here, with its journal.
fn remove_database(path: &Path) -> Result<(), VaultError> {
    for path in [path.to_path_buf(), sidecar(path, "-journal")] {
        remove_if_there(&path).map_err(failed)?;
    }
    Ok(())
}
