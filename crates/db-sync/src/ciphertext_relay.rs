//! A sync relay that stores ciphertext bytes and nothing else.
//! Pointing a Space at another relay does not rewrite object documents.
//! Dewey: `ENG.SYN.210.402.COR`.

use crate::SyncError;
use db_core::{Blake3Hash, SpaceConfig, VaultManager};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
struct StoredCiphertext {
    space_id: String,
    bytes: Vec<u8>,
}

/// In-memory relay. The only stored payload is opaque ciphertext.
#[derive(Debug, Default, Clone)]
pub struct CiphertextRelay {
    blobs: HashMap<String, StoredCiphertext>,
}

impl CiphertextRelay {
    pub fn new() -> Self {
        Self {
            blobs: HashMap::new(),
        }
    }

    pub fn store(&mut self, space_id: &str, bytes: &[u8]) -> Result<String, SyncError> {
        ensure_ciphertext(bytes)?;
        let cid = Blake3Hash::from_bytes(bytes).to_string();
        self.blobs.insert(
            cid.clone(),
            StoredCiphertext {
                space_id: space_id.to_string(),
                bytes: bytes.to_vec(),
            },
        );
        Ok(cid)
    }

    pub fn get(&self, cid: &str) -> Result<&[u8], SyncError> {
        self.blobs
            .get(cid)
            .map(|blob| blob.bytes.as_slice())
            .ok_or_else(|| SyncError::CiphertextNotFound(cid.to_string()))
    }

    pub fn space_id(&self, cid: &str) -> Result<&str, SyncError> {
        self.blobs
            .get(cid)
            .map(|blob| blob.space_id.as_str())
            .ok_or_else(|| SyncError::CiphertextNotFound(cid.to_string()))
    }
}

/// Accepts only non-text ciphertext. UTF-8 object documents and messages are rejected.
pub fn ensure_ciphertext(bytes: &[u8]) -> Result<(), SyncError> {
    if bytes.is_empty() || std::str::from_utf8(bytes).is_ok() {
        return Err(SyncError::PlaintextRejected);
    }
    Ok(())
}

/// Records a new relay URL on the Space. Object rows stay as they are.
pub fn point_space_at_relay(
    vault: &VaultManager,
    space_id: &str,
    relay_url: &str,
) -> Result<SpaceConfig, SyncError> {
    vault
        .set_space_relay_url(space_id, relay_url)
        .map_err(|err| SyncError::Vault(err.to_string()))
}
