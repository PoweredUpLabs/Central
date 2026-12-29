//! Sealed side files (CNTRL-B-027): JSON files, thumbnails, temp files and
//! per-space backups are written sealed under a key derived from the vault key.
//!
//! Layout on disk: `CSF1` || sealed (`vault_keys::seal`, AAD = file purpose).
//! Reading a file without the `CSF1` prefix returns it as it is, so older plain
//! files still load; the next write seals them.

use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::Zeroize;

use crate::vault::VaultError;

pub const SIDE_MAGIC: &[u8; 4] = b"CSF1";
const KEY_CONTEXT: &[u8] = b"central/side-file-key/v1";

/// Key for sealing side files of one vault.
#[derive(Clone)]
pub struct SideFileKey([u8; 32]);

impl SideFileKey {
    pub fn derive(wrap_key: &[u8; 32]) -> Self {
        let mut key = [0u8; 32];
        Hkdf::<Sha256>::new(None, wrap_key)
            .expand(KEY_CONTEXT, &mut key)
            .expect("32 bytes is a valid HKDF-SHA-256 length");
        Self(key)
    }

    /// Seals `plaintext`; `purpose` (for example `"thumbnail"`) is bound as AAD.
    pub fn seal(&self, purpose: &str, plaintext: &[u8]) -> Vec<u8> {
        let sealed = vault_keys::seal(&self.0, purpose.as_bytes(), plaintext);
        let mut out = Vec::with_capacity(SIDE_MAGIC.len() + sealed.len());
        out.extend_from_slice(SIDE_MAGIC);
        out.extend_from_slice(&sealed);
        out
    }

    /// Opens a sealed file, or returns an older plain file unchanged.
    pub fn open(&self, purpose: &str, disk: &[u8]) -> Result<Vec<u8>, VaultError> {
        match disk.strip_prefix(SIDE_MAGIC.as_slice()) {
            Some(sealed) => vault_keys::open(&self.0, purpose.as_bytes(), sealed)
                .map_err(|e| VaultError::InvalidInput(e.to_string())),
            None => Ok(disk.to_vec()),
        }
    }
}

impl Drop for SideFileKey {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl std::fmt::Debug for SideFileKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}

/// Reads a side file. `None` when it does not exist. Opens it with `key` when sealed;
/// a plain older file is returned as it is.
pub fn read_side_file(
    key: Option<&SideFileKey>,
    purpose: &str,
    path: &std::path::Path,
) -> Result<Option<Vec<u8>>, VaultError> {
    let disk = match std::fs::read(path) {
        Ok(disk) => disk,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.into()),
    };
    if !is_sealed_side_file(&disk) {
        return Ok(Some(disk));
    }
    let key = key.ok_or_else(|| VaultError::InvalidInput("sealed file but no vault key".into()))?;
    key.open(purpose, &disk).map(Some)
}

/// Writes a side file sealed under `key` (plain only when the vault has no key).
pub fn write_side_file(
    key: Option<&SideFileKey>,
    purpose: &str,
    path: &std::path::Path,
    bytes: &[u8],
) -> Result<(), VaultError> {
    match key {
        Some(key) => std::fs::write(path, key.seal(purpose, bytes))?,
        None => std::fs::write(path, bytes)?,
    }
    Ok(())
}

/// Deletes every sealed side file under `dir`. For a reset, after which the vault has new
/// keys and the old files could never be opened again.
pub fn remove_sealed_side_files(dir: &std::path::Path) {
    use std::io::Read;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => remove_sealed_side_files(&path),
            Ok(kind) if kind.is_file() => {
                let mut magic = [0u8; 4];
                let sealed = std::fs::File::open(&path)
                    .and_then(|mut file| file.read_exact(&mut magic))
                    .is_ok_and(|()| &magic == SIDE_MAGIC);
                if sealed {
                    let _ = std::fs::remove_file(&path);
                }
            }
            _ => {}
        }
    }
}

pub fn is_sealed_side_file(bytes: &[u8]) -> bool {
    bytes.starts_with(SIDE_MAGIC)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_binds_purpose() {
        let key = SideFileKey::derive(&[7u8; 32]);
        let sealed = key.seal("thumbnail", b"secret title");
        assert!(is_sealed_side_file(&sealed));
        assert!(!sealed.windows(6).any(|w| w == b"secret"));
        assert_eq!(key.open("thumbnail", &sealed).unwrap(), b"secret title");
        assert!(key.open("backup", &sealed).is_err());
        assert_eq!(key.open("x", b"{\"a\":1}").unwrap(), b"{\"a\":1}");
    }
}
