//! Whole-vault scheduled backup and restore (sprint 53).
//!
//! Produces a consistent vault copy (SQLite `VACUUM INTO` while the vault lock
//! is held, plus CAS / automerge / sibling secrets) and a `manifest.toml`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::store::account::{self, copy_vault_secrets, default_secrets_path};
use crate::store::at_rest;
use crate::store::crash::{checkpoint_wal, map_io};
use crate::vault::{VaultError, VaultManager};

/// Manifest written beside every scheduled vault backup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupManifest {
    pub version: u32,
    pub account_public_key: String,
    pub object_count: u64,
    pub created_at_ms: i64,
}

pub const BACKUP_MANIFEST_VERSION: u32 = 1;
pub const MANIFEST_FILE: &str = "manifest.toml";

/// Consistent whole-vault backup of `vault_dir` into `dest_dir`.
///
/// When a [`VaultManager`] already holds the lock, prefer
/// [`scheduled_backup_open`]. This path acquires the exclusive lock itself and
/// therefore fails if the vault is already open in-process.
pub fn scheduled_backup(vault_dir: &Path, dest_dir: &Path) -> Result<BackupManifest, VaultError> {
    if !vault_dir.join("vault.sqlite").exists() {
        return Err(VaultError::InvalidInput(format!(
            "no vault.sqlite at {}",
            vault_dir.display()
        )));
    }
    // The database is encrypted: only opening the vault, with its key, can read it.
    let vault = VaultManager::init_or_load(vault_dir)?;
    scheduled_backup_open(&vault, dest_dir)
}

/// Whole-vault backup while a [`VaultManager`] already holds the lock.
pub fn scheduled_backup_open(
    vault: &VaultManager,
    dest_dir: &Path,
) -> Result<BackupManifest, VaultError> {
    let conn = vault.indexer.connection();
    checkpoint_wal(conn)?;
    let account_public_key = vault.public_key_hex().to_string();
    let object_count = count_objects(conn)?;
    write_backup_tree(
        vault.data_dir(),
        dest_dir,
        conn,
        &account_public_key,
        object_count,
    )
}

fn write_backup_tree(
    vault_dir: &Path,
    dest_dir: &Path,
    conn: &Connection,
    account_public_key: &str,
    object_count: u64,
) -> Result<BackupManifest, VaultError> {
    if dest_dir.exists() {
        let is_empty = fs::read_dir(dest_dir).map_err(map_io)?.next().is_none();
        if !is_empty {
            return Err(VaultError::InvalidInput(format!(
                "backup destination is not empty: {}",
                dest_dir.display()
            )));
        }
    }
    fs::create_dir_all(dest_dir).map_err(map_io)?;

    vacuum_into(conn, &dest_dir.join("vault.sqlite"))?;

    // Copy supporting trees (skip live sqlite / lock / wal — vacuum already consistent).
    let am = vault_dir.join("automerge");
    if am.is_dir() {
        copy_dir_recursive(&am, &dest_dir.join("automerge"))?;
    }
    let cas = vault_dir.join("cas");
    if cas.is_dir() {
        copy_dir_recursive(&cas, &dest_dir.join("cas"))?;
    }
    for name in [
        "automerge_actor.json",
        "owner-device-props.json",
        "frontier.json",
        crate::store::at_rest::HEADER_FILE,
    ] {
        let from = vault_dir.join(name);
        if from.is_file() {
            fs::copy(&from, dest_dir.join(name)).map_err(map_io)?;
        }
    }
    // Sibling secrets so restore can reopen sealed payloads.
    if default_secrets_path(vault_dir).exists() {
        copy_vault_secrets(vault_dir, dest_dir)?;
    }

    let created_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let manifest = BackupManifest {
        version: BACKUP_MANIFEST_VERSION,
        account_public_key: account_public_key.to_string(),
        object_count,
        created_at_ms,
    };
    let toml = toml::to_string_pretty(&manifest)
        .map_err(|e| VaultError::InvalidInput(format!("manifest toml: {e}")))?;
    fs::write(dest_dir.join(MANIFEST_FILE), toml).map_err(map_io)?;
    Ok(manifest)
}

/// Restore a backup directory into an empty `dest_dir`.
pub fn restore_backup(backup_dir: &Path, dest_dir: &Path) -> Result<(), VaultError> {
    if !backup_dir.join("vault.sqlite").exists() {
        return Err(VaultError::InvalidInput(format!(
            "backup missing vault.sqlite: {}",
            backup_dir.display()
        )));
    }
    let manifest = read_manifest(backup_dir)?;
    if manifest.version != BACKUP_MANIFEST_VERSION {
        return Err(VaultError::InvalidInput(format!(
            "unsupported backup manifest version {}",
            manifest.version
        )));
    }

    if dest_dir.exists() {
        let mut entries = fs::read_dir(dest_dir).map_err(map_io)?;
        if entries.next().is_some() {
            return Err(VaultError::InvalidInput(format!(
                "restore destination is not empty: {}",
                dest_dir.display()
            )));
        }
    }
    fs::create_dir_all(dest_dir).map_err(map_io)?;
    copy_dir_recursive(backup_dir, dest_dir)?;
    // Sibling sealed secrets sit beside the vault dir (`{dir}.secrets`).
    if default_secrets_path(backup_dir).exists() {
        copy_vault_secrets(backup_dir, dest_dir)?;
    }
    // Do not keep the lock file from a backup copy.
    let _ = fs::remove_file(dest_dir.join("central.lock"));

    // Compare against the backup contents, not against what opening may migrate in.
    let verify_conn = at_rest::open_database(dest_dir)?;
    let count = count_objects(&verify_conn)?;
    if count != manifest.object_count {
        return Err(VaultError::InvalidInput(format!(
            "restored object count {count} != manifest {}",
            manifest.object_count
        )));
    }
    drop(verify_conn);

    // Verify by opening and running integrity.
    let vault = VaultManager::init_or_load(dest_dir)?;
    let report = vault.check_integrity()?;
    if !report.sqlite_ok {
        return Err(VaultError::InvalidInput(format!(
            "restored vault failed integrity: {}",
            report.sqlite_message
        )));
    }
    drop(vault);
    Ok(())
}

pub fn read_manifest(backup_dir: &Path) -> Result<BackupManifest, VaultError> {
    let raw = fs::read_to_string(backup_dir.join(MANIFEST_FILE)).map_err(map_io)?;
    toml::from_str(&raw).map_err(|e| VaultError::InvalidInput(format!("manifest parse: {e}")))
}

fn vacuum_into(conn: &Connection, dest_db: &Path) -> Result<(), VaultError> {
    if let Some(parent) = dest_db.parent() {
        fs::create_dir_all(parent).map_err(map_io)?;
    }
    if dest_db.exists() {
        fs::remove_file(dest_db).map_err(map_io)?;
    }
    let escaped = dest_db.to_string_lossy().replace('\'', "''");
    conn.execute_batch(&format!("VACUUM INTO '{escaped}';"))
        .map_err(|e| VaultError::InvalidInput(format!("VACUUM INTO backup: {e}")))?;
    Ok(())
}

fn count_objects(conn: &Connection) -> Result<u64, VaultError> {
    let n: i64 = conn
        .query_row("SELECT COUNT(*) FROM objects", [], |row| row.get(0))
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    Ok(n as u64)
}

fn copy_dir_recursive(src: &Path, dest: &Path) -> Result<(), VaultError> {
    fs::create_dir_all(dest).map_err(map_io)?;
    for entry in fs::read_dir(src).map_err(map_io)? {
        let entry = entry.map_err(map_io)?;
        let name = entry.file_name();
        // Skip runtime lock / wal/shm from live trees when copying a backup dir.
        let name_str = name.to_string_lossy();
        if name_str == "central.lock"
            || name_str == "vault.sqlite-wal"
            || name_str == "vault.sqlite-shm"
        {
            continue;
        }
        let to = dest.join(&name);
        let ft = entry.file_type().map_err(map_io)?;
        if ft.is_dir() {
            copy_dir_recursive(&entry.path(), &to)?;
        } else if ft.is_file() {
            fs::copy(entry.path(), &to).map_err(map_io)?;
        }
    }
    Ok(())
}

/// Convenience: write a dated whole-vault backup under `backup_root`.
pub fn write_dated_vault_backup(
    vault: &VaultManager,
    backup_root: &Path,
    now_ms: i64,
) -> Result<(PathBuf, BackupManifest), VaultError> {
    fs::create_dir_all(backup_root).map_err(map_io)?;
    let dest = backup_root.join(format!("vault-backup-{now_ms}"));
    let manifest = scheduled_backup_open(vault, &dest)?;
    Ok((dest, manifest))
}
