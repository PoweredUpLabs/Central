//! Seal Automerge change payloads at rest with the space read key (sprint 42).

use vault_keys::{is_aes_sealed, open, seal, SpaceKeys};

use crate::vault::VaultError;

/// On-disk magic: sealed change payload (`C42S` + key_id + ciphertext).
pub const SEAL_MAGIC: &[u8; 4] = b"C42S";

const ACCOUNT_SPACE_INFO: &[u8] = b"central/account-space-read/v1";

/// AAD for change content: `space_id || object_id || key_id`.
pub fn change_aad(space_id: &str, object_id: &str, key_id: &[u8; 8]) -> Vec<u8> {
    let mut aad = Vec::with_capacity(space_id.len() + object_id.len() + 8);
    aad.extend_from_slice(space_id.as_bytes());
    aad.extend_from_slice(object_id.as_bytes());
    aad.extend_from_slice(key_id);
    aad
}

/// Derive the account-space read key from the account wrap key.
pub fn account_space_read_key(wrap_key: &[u8; 32]) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new_keyed(wrap_key);
    hasher.update(ACCOUNT_SPACE_INFO);
    *hasher.finalize().as_bytes()
}

/// Account-space key id (stable BLAKE3 prefix of the derived read key).
pub fn account_space_key_id(wrap_key: &[u8; 32]) -> [u8; 8] {
    let read = account_space_read_key(wrap_key);
    let hash = blake3::hash(&read);
    let mut id = [0u8; 8];
    id.copy_from_slice(&hash.as_bytes()[..8]);
    id
}

pub fn is_sealed_disk_payload(bytes: &[u8]) -> bool {
    bytes.len() >= 4 + 8 + 24 + 16 && bytes.starts_with(SEAL_MAGIC)
}

/// Seal plaintext Automerge change bytes for disk / wire.
///
/// Layout: `C42S || key_id(8) || nonce||ciphertext`.
pub fn seal_change_payload(
    read_key: &[u8; 32],
    key_id: &[u8; 8],
    space_id: &str,
    object_id: &str,
    plaintext: &[u8],
) -> Vec<u8> {
    let aad = change_aad(space_id, object_id, key_id);
    let sealed = seal(read_key, &aad, plaintext);
    let mut out = Vec::with_capacity(4 + 8 + sealed.len());
    out.extend_from_slice(SEAL_MAGIC);
    out.extend_from_slice(key_id);
    out.extend_from_slice(&sealed);
    out
}

/// Open a sealed disk/wire payload to Automerge change bytes.
pub fn open_change_payload(
    read_key: &[u8; 32],
    space_id: &str,
    object_id: &str,
    disk: &[u8],
) -> Result<Vec<u8>, VaultError> {
    if !is_sealed_disk_payload(disk) {
        return Err(VaultError::InvalidInput(
            "change payload is not sealed".into(),
        ));
    }
    let mut key_id = [0u8; 8];
    key_id.copy_from_slice(&disk[4..12]);
    let sealed = &disk[12..];
    let aad = change_aad(space_id, object_id, &key_id);
    open(read_key, &aad, sealed).map_err(|e| VaultError::InvalidInput(e.to_string()))
}

/// True for a sealed payload written before AES-256-GCM (XChaCha20-Poly1305).
pub fn is_legacy_cipher_payload(disk: &[u8]) -> bool {
    is_sealed_disk_payload(disk) && !is_aes_sealed(&disk[12..])
}

/// Opens an old-cipher payload and seals it again with AES-256-GCM, keeping its key id.
/// Returns `None` for a payload that is already AES or not sealed.
pub fn reseal_legacy_payload(
    read_key: &[u8; 32],
    space_id: &str,
    object_id: &str,
    disk: &[u8],
) -> Result<Option<Vec<u8>>, VaultError> {
    if !is_legacy_cipher_payload(disk) {
        return Ok(None);
    }
    let plain = open_change_payload(read_key, space_id, object_id, disk)?;
    let mut key_id = [0u8; 8];
    key_id.copy_from_slice(&disk[4..12]);
    Ok(Some(seal_change_payload(
        read_key, &key_id, space_id, object_id, &plain,
    )))
}

/// Extract key_id from a sealed disk payload.
pub fn key_id_from_sealed(disk: &[u8]) -> Option<[u8; 8]> {
    if !is_sealed_disk_payload(disk) {
        return None;
    }
    let mut key_id = [0u8; 8];
    key_id.copy_from_slice(&disk[4..12]);
    Some(key_id)
}

/// Seal using [`SpaceKeys`], or leave plaintext when keys are absent (legacy path).
pub fn maybe_seal_with_space_keys(
    keys: Option<&SpaceKeys>,
    space_id: &str,
    object_id: &str,
    plaintext: &[u8],
) -> Vec<u8> {
    match keys {
        Some(k) => seal_change_payload(&k.read_key, &k.key_id, space_id, object_id, plaintext),
        None => plaintext.to_vec(),
    }
}

/// Open sealed payload when magic is present; otherwise return bytes as-is (legacy).
pub fn maybe_open_with_read_key(
    read_key: Option<&[u8; 32]>,
    space_id: &str,
    object_id: &str,
    disk: &[u8],
) -> Result<Vec<u8>, VaultError> {
    if !is_sealed_disk_payload(disk) {
        return Ok(disk.to_vec());
    }
    let key = read_key.ok_or_else(|| {
        VaultError::InvalidInput("sealed change payload but no space read key".into())
    })?;
    open_change_payload(key, space_id, object_id, disk)
}

#[cfg(test)]
mod reseal_tests {
    use super::*;

    #[test]
    fn legacy_payload_is_resealed_with_aes() {
        let key = [3u8; 32];
        let key_id = [1u8; 8];
        let aad = change_aad("s", "o", &key_id);
        let legacy_inner = vault_keys::seal_legacy_for_test(&key, &aad, b"hello");
        let mut disk = SEAL_MAGIC.to_vec();
        disk.extend_from_slice(&key_id);
        disk.extend_from_slice(&legacy_inner);
        assert!(is_legacy_cipher_payload(&disk));
        let new = reseal_legacy_payload(&key, "s", "o", &disk)
            .unwrap()
            .unwrap();
        assert!(!is_legacy_cipher_payload(&new));
        assert_eq!(open_change_payload(&key, "s", "o", &new).unwrap(), b"hello");
        assert!(reseal_legacy_payload(&key, "s", "o", &new)
            .unwrap()
            .is_none());
    }
}
