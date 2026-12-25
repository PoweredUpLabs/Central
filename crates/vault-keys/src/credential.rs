//! OS credential manager for the vault key, separate from vault data (`ENG.SYN.240.205.COR`).
//!
//! The 12-word vault key lives in the platform credential store (Windows Credential
//! Manager or Linux Secret Service). Device keys, PIN verifiers, and other host-local
//! secrets stay in a passphrase-sealed file under the host state directory, never under
//! the vault data folder.

use std::fs;
use std::path::{Path, PathBuf};

use crate::keystore::{
    SealedFileStore, SecretServiceStore, SecretStore, ACCOUNT_PHRASE_SECRET_NAME,
};
#[cfg(windows)]
use crate::profile::check_os_entry;
use crate::profile::real_profile_in_use;
use crate::seal::KeyError;

const DEVICE_SECRETS_FILE: &str = "device.secrets";
const VAULT_KEY_SECRETS_FILE: &str = "vault-key.secrets";
const LOCAL_DEVICE_PASSPHRASE: &str = "central-host-device-v1";
const HOST_VAULT_KEY_PASSPHRASE: &str = "central-vault-key-file-v1";
const CREDENTIAL_PROBE: &str = "central.credential.probe";

/// Host state directory for sealed device secrets (sibling of vault data on desktop).
pub fn default_host_state_dir(vault_data_dir: &Path) -> PathBuf {
    if let Ok(custom) = std::env::var("CENTRAL_STATE_DIR") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    if vault_data_dir
        .file_name()
        .and_then(|s| s.to_str())
        .is_some_and(|n| n == "vault")
    {
        vault_data_dir
            .parent()
            .unwrap_or(vault_data_dir)
            .join("state")
    } else {
        vault_data_dir.with_extension("host-state")
    }
}

pub fn host_device_secrets_path(host_state_dir: &Path) -> PathBuf {
    host_state_dir.join(DEVICE_SECRETS_FILE)
}

pub fn host_vault_key_secrets_path(host_state_dir: &Path) -> PathBuf {
    host_state_dir.join(VAULT_KEY_SECRETS_FILE)
}

fn os_credential_usable(store: &dyn SecretStore) -> bool {
    store.get(CREDENTIAL_PROBE).is_ok()
}

fn prefer_host_file_vault_key() -> bool {
    !real_profile_in_use()
        || std::env::var("CENTRAL_VAULT_KEY_FILE_ONLY").is_ok()
        || std::env::var("CI").is_ok()
}

fn vault_key_backend(host_state_dir: &Path) -> Result<Box<dyn SecretStore>, KeyError> {
    if !prefer_host_file_vault_key() {
        if let Ok(os) = os_vault_key_store() {
            if os_credential_usable(os.as_ref()) {
                return Ok(os);
            }
        }
    }
    fs::create_dir_all(host_state_dir).map_err(|e| KeyError::Store(e.to_string()))?;
    Ok(Box::new(SealedFileStore::open(
        host_vault_key_secrets_path(host_state_dir),
        HOST_VAULT_KEY_PASSPHRASE,
    )?))
}

/// Legacy sealed store adjacent to vault data (`{vault_dir}.secrets`). Phrase bytes must
/// not remain here after migration.
pub fn legacy_sibling_secrets_path(vault_data_dir: &Path) -> PathBuf {
    let mut p = vault_data_dir.as_os_str().to_os_string();
    p.push(".secrets");
    PathBuf::from(p)
}

/// The OS-backed store used for the vault recovery phrase on Windows and Linux.
pub fn os_vault_key_store() -> Result<Box<dyn SecretStore>, KeyError> {
    #[cfg(windows)]
    {
        Ok(Box::new(WindowsCredentialStore::new()))
    }
    #[cfg(all(target_os = "linux", not(windows)))]
    {
        Ok(Box::new(SecretServiceStore::new()))
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        Err(KeyError::Store(
            "OS credential store is only available on Windows and Linux".into(),
        ))
    }
}

/// Routes the vault key to the OS credential manager; everything else to host device secrets.
pub struct PartitionedSecretStore {
    vault_key: Box<dyn SecretStore>,
    local: SealedFileStore,
    vault_data_dir: PathBuf,
}

impl PartitionedSecretStore {
    /// Open stores for `vault_data_dir`, migrating a legacy sibling `.secrets` file when present.
    pub fn open(vault_data_dir: &Path, host_state_dir: &Path) -> Result<Self, KeyError> {
        Self::open_with_vault_key(
            vault_data_dir,
            host_state_dir,
            vault_key_backend(host_state_dir)?,
        )
    }

    /// Same as [`Self::open`], with a custom credential backend (tests use [`MemoryStore`](crate::MemoryStore)).
    pub fn open_with_vault_key(
        vault_data_dir: &Path,
        host_state_dir: &Path,
        vault_key: Box<dyn SecretStore>,
    ) -> Result<Self, KeyError> {
        fs::create_dir_all(host_state_dir).map_err(|e| KeyError::Store(e.to_string()))?;
        let local_path = host_device_secrets_path(host_state_dir);
        let local = SealedFileStore::open(&local_path, LOCAL_DEVICE_PASSPHRASE)?;
        let store = Self {
            vault_key,
            local,
            vault_data_dir: vault_data_dir.to_path_buf(),
        };
        store.migrate_legacy_sibling()?;
        Ok(store)
    }

    pub fn vault_data_dir(&self) -> &Path {
        &self.vault_data_dir
    }

    pub fn host_device_secrets_file(&self) -> &Path {
        self.local.path()
    }

    fn migrate_legacy_sibling(&self) -> Result<(), KeyError> {
        let legacy = legacy_sibling_secrets_path(&self.vault_data_dir);
        if !legacy.is_file() {
            return Ok(());
        }
        let legacy_store =
            SealedFileStore::open(&legacy, crate::keystore::LEGACY_SIBLING_SECRETS_PASSPHRASE)?;
        let legacy_phrase = legacy_store.get(ACCOUNT_PHRASE_SECRET_NAME)?;
        if let Some(phrase) = &legacy_phrase {
            if self.vault_key.get(ACCOUNT_PHRASE_SECRET_NAME)?.is_none() {
                self.vault_key.put(ACCOUNT_PHRASE_SECRET_NAME, phrase)?;
            }
        }
        for name in [
            crate::keystore::LEGACY_DEVICE_SECRET_NAME,
            crate::keystore::LEGACY_DEVICE_CERT_NAME,
        ] {
            if self.local.get(name)?.is_none() {
                if let Some(bytes) = legacy_store.get(name)? {
                    self.local.put(name, &bytes)?;
                }
            }
        }
        for pin_name in crate::keystore::LEGACY_HOST_PIN_SECRET_NAMES {
            if self.local.get(pin_name)?.is_none() {
                if let Some(bytes) = legacy_store.get(pin_name)? {
                    self.local.put(pin_name, &bytes)?;
                }
            }
        }
        // Drop the phrase from the legacy file only when the saved one is the same. The
        // saved one can belong to another vault, and then this file has the only copy.
        if legacy_phrase.is_some()
            && self.vault_key.get(ACCOUNT_PHRASE_SECRET_NAME)? == legacy_phrase
        {
            let _ = legacy_store.delete(ACCOUNT_PHRASE_SECRET_NAME);
        }
        Ok(())
    }
}

impl std::fmt::Debug for PartitionedSecretStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}

impl SecretStore for PartitionedSecretStore {
    fn put(&self, name: &str, secret: &[u8]) -> Result<(), KeyError> {
        if name == ACCOUNT_PHRASE_SECRET_NAME {
            self.vault_key.put(name, secret)
        } else {
            self.local.put(name, secret)
        }
    }

    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, KeyError> {
        if name == ACCOUNT_PHRASE_SECRET_NAME {
            self.vault_key.get(name)
        } else {
            self.local.get(name)
        }
    }

    fn delete(&self, name: &str) -> Result<(), KeyError> {
        if name == ACCOUNT_PHRASE_SECRET_NAME {
            self.vault_key.delete(name)
        } else {
            self.local.delete(name)
        }
    }
}

/// Windows Credential Manager (`keyring` crate).
#[cfg(windows)]
pub struct WindowsCredentialStore;

#[cfg(windows)]
impl WindowsCredentialStore {
    pub fn new() -> Self {
        Self
    }

    fn entry(name: &str) -> Result<keyring::Entry, KeyError> {
        check_os_entry(name)?;
        keyring::Entry::new("central", name).map_err(|e| KeyError::Store(e.to_string()))
    }
}

#[cfg(windows)]
impl Default for WindowsCredentialStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(windows)]
impl SecretStore for WindowsCredentialStore {
    fn put(&self, name: &str, secret: &[u8]) -> Result<(), KeyError> {
        let text = String::from_utf8(secret.to_vec()).map_err(|_| KeyError::Crypto)?;
        Self::entry(name)?
            .set_password(&text)
            .map_err(|e| KeyError::Store(e.to_string()))
    }

    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, KeyError> {
        match Self::entry(name)?.get_password() {
            Ok(text) => Ok(Some(text.into_bytes())),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(KeyError::Store(e.to_string())),
        }
    }

    fn delete(&self, name: &str) -> Result<(), KeyError> {
        match Self::entry(name)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(KeyError::Store(e.to_string())),
        }
    }
}

#[cfg(windows)]
impl std::fmt::Debug for WindowsCredentialStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}
