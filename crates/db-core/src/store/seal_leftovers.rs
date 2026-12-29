//! Seals what an older build left readable in a vault (CNTRL-B-027).
//!
//! Encrypting the database (`encrypt_existing`) leaves the other files of an old
//! vault as they were: change documents, state files, file bytes, and the copies of
//! the vault kept beside it. This runs at the end of every open. A sealed file is
//! known by its first bytes and skipped, so after the first run it only looks.
//! A file that can't be sealed is left as it was and logged.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::model::file_object::{get_cas_bytes_open, put_cas_bytes, put_cas_bytes_sealed};
use crate::store::side_file::{read_side_file, write_side_file, SideFileKey, SIDE_MAGIC};
use crate::store::{at_rest, migrate};
use crate::types::Blake3Hash;
use crate::vault::{VaultError, VaultManager};
use crate::vault_location::write_atomic;

const PERSONAL_SPACE: &str = "space-personal-vault";
const STATE_PURPOSE: &str = "state-json";

/// JSON files of a vault folder that hold vault data.
const STATE_FILES: [&str; 15] = [
    "vault-meta.json",
    "device-display.json",
    "space-home.json",
    "sprint22-library.json",
    "owner-device-properties.json",
    "this-device-properties.json",
    "account-read-frontier.json",
    "object-files.json",
    "sprint28-scopes.json",
    "member_open_spaces.json",
    "this-device/session.json",
    "this-device/recently-opened.json",
    "owner-device-props.json",
    "frontier.json",
    "sprint33_ai.json",
];

/// Folders whose every file holds vault data, with the purpose each is sealed for.
const SEALED_FOLDERS: [(&str, &str); 4] = [
    ("automerge", "automerge"),
    ("object-file-bytes", "object-file"),
    ("object-file-retry", "object-file"),
    ("android-picker", "android-picker"),
];

impl VaultManager {
    /// Writes a state file of the vault folder, sealed under the vault key.
    pub fn write_state_file(&self, name: &str, bytes: &[u8]) -> Result<(), VaultError> {
        let path = self.data_dir.join(name);
        write_side_file(self.side_key().as_ref(), STATE_PURPOSE, &path, bytes)
    }

    /// Reads a state file of the vault folder; `None` when there is none.
    pub fn read_state_file(&self, name: &str) -> Result<Option<Vec<u8>>, VaultError> {
        let path = self.data_dir.join(name);
        read_side_file(self.side_key().as_ref(), STATE_PURPOSE, &path)
    }

    /// Writes file bytes into the CAS, sealed with the key of the object's Space.
    pub(crate) fn put_file_for_object(
        &self,
        object_id: &str,
        bytes: &[u8],
    ) -> Result<Blake3Hash, VaultError> {
        let space_id = self
            .get_object(object_id)?
            .map_or_else(|| PERSONAL_SPACE.to_string(), |doc| doc.space_id);
        let Some(crypto) = self.crypto() else {
            return Ok(put_cas_bytes(&self.data_dir, bytes)?);
        };
        let (space_id, keys) = match crypto.space_keys_for(&space_id) {
            Some(keys) => (space_id, keys),
            None => {
                let keys = crypto.space_keys_for(PERSONAL_SPACE).ok_or_else(|| {
                    VaultError::InvalidInput("no Space key to seal the file with".into())
                })?;
                (PERSONAL_SPACE.to_string(), keys)
            }
        };
        Ok(put_cas_bytes_sealed(
            &self.data_dir,
            &space_id,
            &keys,
            bytes,
        )?)
    }
}

/// Seals every readable file of the open vault and of the copies kept beside it.
pub(crate) fn seal_leftover_files(vault: &VaultManager) {
    let Some(key) = vault.side_key() else {
        return;
    };
    for folder in folders_to_seal(vault) {
        for name in STATE_FILES {
            seal_in_place(&key, STATE_PURPOSE, &folder.join(name));
        }
        // A device key from before vault keys, copied into an old backup.
        seal_in_place(&key, "identity", &folder.join("master_identity.json"));
        for (name, purpose) in SEALED_FOLDERS {
            for file in files_under(&folder.join(name)) {
                seal_in_place(&key, purpose, &file);
            }
        }
        seal_plain_blobs(vault, &key, &folder);
    }
}

/// The vault folder and the copies of this vault that upgrades made beside it.
fn folders_to_seal(vault: &VaultManager) -> Vec<PathBuf> {
    let dir = vault.data_dir().to_path_buf();
    let mut folders = vec![dir.clone()];
    let Some(parent) = dir.parent() else {
        return folders;
    };
    let tag = migrate::migration_backup_vault_tag(&dir);
    let prefixes = [
        format!("central-pre-migration-{tag}-"),
        format!("{}{tag}-", super::encrypt_existing::BACKUP_PREFIX),
    ];
    for entry in fs::read_dir(parent).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let folder = entry.path();
        // Another vault may have been in this folder before: leave its copies.
        if prefixes.iter().any(|prefix| name.starts_with(prefix))
            && at_rest::account_without_key(&folder).as_deref() == Some(vault.public_key_hex())
        {
            folders.push(folder);
        }
    }
    folders
}

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => files.extend(files_under(&entry.path())),
            Ok(kind) if kind.is_file() => files.push(entry.path()),
            _ => {}
        }
    }
    files
}

fn is_sealed(path: &Path) -> std::io::Result<bool> {
    let mut start = Vec::with_capacity(SIDE_MAGIC.len());
    File::open(path)?
        .take(SIDE_MAGIC.len() as u64)
        .read_to_end(&mut start)?;
    Ok(start == SIDE_MAGIC)
}

fn still_readable(path: &Path, err: &dyn std::fmt::Display) {
    tracing::warn!(path = %path.display(), %err, "a vault file is still unencrypted");
}

fn seal_in_place(key: &SideFileKey, purpose: &str, path: &Path) {
    if !path.is_file() {
        return;
    }
    let sealed = is_sealed(path)
        .map_err(VaultError::from)
        .and_then(|sealed| match sealed {
            true => Ok(()),
            false => write_atomic(path, &key.seal(purpose, &fs::read(path)?)),
        });
    if let Err(err) = sealed {
        still_readable(path, &err);
    }
}

/// Plain files of the old CAS layout, `cas/<first two letters>/<cid>`.
fn seal_plain_blobs(vault: &VaultManager, key: &SideFileKey, folder: &Path) {
    let cas = folder.join("cas");
    for shard in fs::read_dir(&cas).into_iter().flatten().flatten() {
        // `blobs/` holds the sealed layout; a shard's name is two letters.
        if shard.file_name().len() != 2 {
            continue;
        }
        for path in files_under(&shard.path()) {
            if matches!(is_sealed(&path), Ok(true)) {
                continue;
            }
            if let Err(err) = seal_blob(vault, key, folder, &path) {
                still_readable(&path, &err);
            }
        }
    }
}

fn seal_blob(
    vault: &VaultManager,
    key: &SideFileKey,
    folder: &Path,
    path: &Path,
) -> Result<(), VaultError> {
    let bytes = fs::read(path)?;
    let cid = Blake3Hash::from_bytes(&bytes);
    if path.file_name().and_then(|n| n.to_str()) != Some(cid.as_str()) {
        // Not a whole blob (a write that stopped part way): keep it, sealed.
        return write_atomic(path, &key.seal("cas-file", &bytes));
    }
    let (mut spaces, thumbnail) = spaces_using(vault, cid.as_str())?;
    if thumbnail && spaces.is_empty() {
        // Thumbnails are read from this same path.
        return write_atomic(path, &key.seal("thumbnail", &bytes));
    }
    // A blob nothing names any more goes under the personal Space.
    spaces.push(PERSONAL_SPACE.to_string());
    let crypto = vault
        .crypto()
        .ok_or_else(|| VaultError::InvalidInput("no vault key".into()))?;
    let keyed: Vec<_> = spaces
        .iter()
        .filter_map(|space| crypto.space_keys_for(space).map(|keys| (space, keys)))
        .collect();
    let (space, keys) = keyed
        .first()
        .ok_or_else(|| VaultError::InvalidInput("no Space key to seal the file with".into()))?;
    put_cas_bytes_sealed(folder, space, keys, &bytes)?;
    // The plain file goes only once the sealed one reads back the same.
    let reads_back = keyed.iter().any(|(space, keys)| {
        matches!(get_cas_bytes_open(folder, space, keys, &cid), Ok(Some(read)) if read == bytes)
    });
    if !reads_back {
        return Err(VaultError::InvalidInput(
            "the sealed copy doesn't read back".into(),
        ));
    }
    if thumbnail {
        write_atomic(path, &key.seal("thumbnail", &bytes))
    } else {
        Ok(fs::remove_file(path)?)
    }
}

/// The Spaces whose objects attach `cid`, and whether any object uses it as a thumbnail.
fn spaces_using(vault: &VaultManager, cid: &str) -> Result<(Vec<String>, bool), VaultError> {
    let failed = |err: rusqlite::Error| VaultError::InvalidInput(err.to_string());
    let conn = vault.indexer().connection();
    let mut stmt = conn
        .prepare(
            "SELECT space_id, public_props_json, private_props_json FROM objects
             WHERE instr(public_props_json, ?1) > 0 OR instr(private_props_json, ?1) > 0",
        )
        .map_err(failed)?;
    let rows = stmt
        .query_map([cid], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .and_then(Iterator::collect::<Result<Vec<_>, _>>)
        .map_err(failed)?;
    let mut spaces = Vec::new();
    let mut thumbnail = false;
    for (space, public, private) in rows {
        for props in [public, private] {
            let Ok(Value::Object(props)) = serde_json::from_str(&props) else {
                continue;
            };
            for (name, value) in props {
                if !value.to_string().contains(cid) {
                    continue;
                }
                if name == "thumbnail_cid" {
                    thumbnail = true;
                } else if !spaces.contains(&space) {
                    spaces.push(space.clone());
                }
            }
        }
    }
    Ok((spaces, thumbnail))
}
