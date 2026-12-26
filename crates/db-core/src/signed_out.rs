//! Signed-out vaults on this device (CNTRL-F-282).
//!
//! Signing out keeps the saved key, but the vault then opens only when the key is entered
//! again. Recorded per account in the host state folder, never in the vault or in sync.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::host_state::state_dir;
use crate::vault::{VaultError, VaultManager};
use crate::vault_location::write_atomic;

pub const SIGNED_OUT_FILE: &str = "signed-out-vaults.json";

#[derive(Default, Serialize, Deserialize)]
struct SignedOut {
    version: u32,
    /// Account public keys.
    accounts: BTreeSet<String>,
}

fn file(vault_dir: &Path) -> Result<PathBuf, VaultError> {
    Ok(state_dir(vault_dir)?.join(SIGNED_OUT_FILE))
}

/// An unreadable record is an error, not "signed in".
fn read(vault_dir: &Path) -> Result<SignedOut, VaultError> {
    match fs::read(file(vault_dir)?) {
        Ok(raw) => Ok(serde_json::from_slice(&raw)?),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(SignedOut::default()),
        Err(err) => Err(err.into()),
    }
}

fn write(vault_dir: &Path, mut record: SignedOut) -> Result<(), VaultError> {
    record.version = 1;
    write_atomic(&file(vault_dir)?, &serde_json::to_vec_pretty(&record)?)
}

/// Whether the vault of `account` in `vault_dir` needs its key entered again.
pub fn is_signed_out(vault_dir: &Path, account: &str) -> Result<bool, VaultError> {
    Ok(read(vault_dir)?.accounts.contains(account))
}

/// Signs back in. Call only once the entered key opened the vault.
pub(crate) fn clear_signed_out(vault_dir: &Path, account: &str) -> Result<(), VaultError> {
    let mut record = read(vault_dir)?;
    if record.accounts.remove(account) {
        write(vault_dir, record)?;
    }
    Ok(())
}

impl VaultManager {
    /// From the next time it is opened, this vault asks for its key. It stays open now.
    pub fn mark_signed_out(&self) -> Result<(), VaultError> {
        let mut record = read(self.data_dir())?;
        record.accounts.insert(self.public_key_hex().to_string());
        write(self.data_dir(), record)
    }
}
