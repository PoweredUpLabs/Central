//! OS key store facade for the numeric app PIN (`SHL.SET.250.202.DSK`).
//!
//! Credentials live outside the vault data directory so a vault wipe or sync
//! does not clear them. On desktop this stands in for the platform keychain;
//! tests use a dedicated host directory under the session root.

use std::fs;
use std::path::{Path, PathBuf};

use crate::vault::VaultError;

pub const PIN_SERVICE: &str = "central.app.pin";

/// Host-local credential store. Not part of Automerge or SQLite.
pub struct OsKeyStore {
    root: PathBuf,
}

impl OsKeyStore {
    pub fn open(root: impl AsRef<Path>) -> Result<Self, VaultError> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    pub fn backend_name(&self) -> &'static str {
        "os-key"
    }

    pub fn set_pin(&self, pin: &str) -> Result<(), VaultError> {
        if pin.is_empty() || !pin.chars().all(|c| c.is_ascii_digit()) {
            return Err(VaultError::InvalidInput(
                "PIN must be numeric digits only".into(),
            ));
        }
        let path = self.pin_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, pin)?;
        Ok(())
    }

    pub fn get_pin(&self) -> Result<Option<String>, VaultError> {
        let path = self.pin_path();
        if !path.exists() {
            return Ok(None);
        }
        let raw = fs::read_to_string(path)?;
        let pin = raw.trim().to_string();
        if pin.is_empty() {
            return Ok(None);
        }
        Ok(Some(pin))
    }

    pub fn clear_pin(&self) -> Result<(), VaultError> {
        let path = self.pin_path();
        if path.exists() {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    fn pin_path(&self) -> PathBuf {
        self.root.join(PIN_SERVICE).join("pin")
    }
}
