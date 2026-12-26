//! OS credential manager for the vault key, separate from vault data (`ENG.SYN.240.205.COR`).
//!
//! The 12-word vault key lives in the platform credential store (Windows Credential
//! Manager, macOS Keychain or Linux Secret Service). Device keys, PIN verifiers, and other host-local
//! secrets stay in a passphrase-sealed file under the host state directory, never under
//! the vault data folder.

use std::fs;
use std::path::{Path, PathBuf};

use zeroize::Zeroize;

use crate::keystore::{SealedFileStore, SecretStore, ACCOUNT_PHRASE_SECRET_NAME, OS_STORE_SERVICE};
#[cfg(any(windows, target_os = "macos"))]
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

/// Where this device's vault key is saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultKeyLocation {
    /// In the operating system's key store, under the vault key's entry.
    OsStore,
    /// In Central's own sealed file: the OS store was off or unavailable.
    SealedFile,
    /// Not saved on this device: saving was turned off, or the saved key was removed.
    NotSaved,
    /// The OS store could not be read (for example, it is locked) and the sealed file
    /// has no key, so the key may still be in the OS store.
    OsStoreUnavailable,
}

/// Find where the vault key is saved, without returning it or creating any file.
pub fn vault_key_location(host_state_dir: &Path) -> Result<VaultKeyLocation, KeyError> {
    let os = if prefer_host_file_vault_key() {
        None
    } else {
        os_vault_key_store().ok()
    };
    locate_vault_key(os.as_deref(), host_state_dir)
}

/// Same as [`vault_key_location`], with a custom OS store (`None` when it is turned off).
pub fn locate_vault_key(
    os: Option<&dyn SecretStore>,
    host_state_dir: &Path,
) -> Result<VaultKeyLocation, KeyError> {
    let os_has_key = os.map(has_vault_key);
    if matches!(os_has_key, Some(Ok(true))) {
        return Ok(VaultKeyLocation::OsStore);
    }
    let file = host_vault_key_secrets_path(host_state_dir);
    // Opening a missing file would create it.
    if file.is_file() && has_vault_key(&SealedFileStore::open(file, HOST_VAULT_KEY_PASSPHRASE)?)? {
        return Ok(VaultKeyLocation::SealedFile);
    }
    Ok(match os_has_key {
        Some(Err(_)) => VaultKeyLocation::OsStoreUnavailable,
        _ => VaultKeyLocation::NotSaved,
    })
}

fn has_vault_key(store: &dyn SecretStore) -> Result<bool, KeyError> {
    let mut secret = store.get(ACCOUNT_PHRASE_SECRET_NAME)?;
    let found = secret.is_some();
    secret.zeroize();
    Ok(found)
}

/// Legacy sealed store adjacent to vault data (`{vault_dir}.secrets`). Phrase bytes must
/// not remain here after migration.
pub fn legacy_sibling_secrets_path(vault_data_dir: &Path) -> PathBuf {
    let mut p = vault_data_dir.as_os_str().to_os_string();
    p.push(".secrets");
    PathBuf::from(p)
}

/// The OS-backed store used for the vault recovery phrase on Windows, macOS and Linux.
pub fn os_vault_key_store() -> Result<Box<dyn SecretStore>, KeyError> {
    #[cfg(any(windows, target_os = "macos"))]
    {
        Ok(Box::new(KeyringStore::new()))
    }
    #[cfg(target_os = "linux")]
    {
        Ok(Box::new(crate::keystore::SecretServiceStore::new()))
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        Err(KeyError::Store(
            "OS credential store is only available on Windows, macOS and Linux".into(),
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

/// Name of a secret's entry in Windows Credential Manager, as `keyring` builds it.
pub fn windows_credential_target(name: &str) -> String {
    format!("{name}.{OS_STORE_SERVICE}")
}

/// Windows PowerShell 5.1 script that prints the secret saved under `target` (see
/// [`windows_credential_target`]) for the signed-in Windows user. Local only.
pub fn windows_recovery_script(target: &str) -> String {
    include_str!("read-vault-key.ps1").replace("{{TARGET}}", &target.replace('\'', "''"))
}

/// Windows Credential Manager or macOS Keychain (`keyring` crate).
#[cfg(any(windows, target_os = "macos"))]
pub struct KeyringStore;

/// The name this store had when it covered Windows only.
#[cfg(windows)]
pub type WindowsCredentialStore = KeyringStore;

#[cfg(any(windows, target_os = "macos"))]
impl KeyringStore {
    pub fn new() -> Self {
        Self
    }

    fn entry(name: &str) -> Result<keyring::Entry, KeyError> {
        check_os_entry(name)?;
        keyring::Entry::new(OS_STORE_SERVICE, name).map_err(|e| KeyError::Store(e.to_string()))
    }
}

#[cfg(any(windows, target_os = "macos"))]
impl Default for KeyringStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(any(windows, target_os = "macos"))]
impl SecretStore for KeyringStore {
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

#[cfg(any(windows, target_os = "macos"))]
impl std::fmt::Debug for KeyringStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{store_account_phrase, MemoryStore, Phrase};

    /// Tests may not name the real entry, even without reading it.
    #[cfg(any(windows, target_os = "macos"))]
    const TEST_ENTRY: &str = "central-test-entry-name";

    struct UnavailableStore;

    impl SecretStore for UnavailableStore {
        fn put(&self, _: &str, _: &[u8]) -> Result<(), KeyError> {
            Err(KeyError::Store("unavailable".into()))
        }

        fn get(&self, _: &str) -> Result<Option<Vec<u8>>, KeyError> {
            Err(KeyError::Store("unavailable".into()))
        }

        fn delete(&self, _: &str) -> Result<(), KeyError> {
            Err(KeyError::Store("unavailable".into()))
        }
    }

    #[test]
    fn cntrl_f_240_finds_where_the_vault_key_is_saved() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state");
        let os = MemoryStore::new();
        let locate = |os: Option<&dyn SecretStore>| locate_vault_key(os, &state).unwrap();

        assert_eq!(locate(Some(&os)), VaultKeyLocation::NotSaved);
        assert_eq!(locate(None), VaultKeyLocation::NotSaved);
        assert_eq!(
            locate(Some(&UnavailableStore)),
            VaultKeyLocation::OsStoreUnavailable
        );
        assert!(!state.exists(), "looking must not create files");

        let file = SealedFileStore::open(
            host_vault_key_secrets_path(&state),
            HOST_VAULT_KEY_PASSPHRASE,
        )
        .unwrap();
        assert_eq!(locate(Some(&os)), VaultKeyLocation::NotSaved);
        store_account_phrase(&file, &Phrase::generate()).unwrap();
        assert_eq!(locate(None), VaultKeyLocation::SealedFile);
        assert_eq!(locate(Some(&os)), VaultKeyLocation::SealedFile);
        assert_eq!(
            locate(Some(&UnavailableStore)),
            VaultKeyLocation::SealedFile
        );

        store_account_phrase(&os, &Phrase::generate()).unwrap();
        assert_eq!(locate(Some(&os)), VaultKeyLocation::OsStore);
    }

    #[test]
    fn cntrl_f_240_opening_never_saves_a_key() {
        let dir = tempfile::tempdir().unwrap();
        let vault = dir.path().join("vault");
        let state = dir.path().join("state");
        let device = crate::keystore::LEGACY_DEVICE_SECRET_NAME;
        let key_file = host_vault_key_secrets_path(&state);
        let key_store = || SealedFileStore::open(&key_file, HOST_VAULT_KEY_PASSPHRASE).unwrap();
        // An old vault whose sibling file has device secrets but no vault key.
        SealedFileStore::open(
            legacy_sibling_secrets_path(&vault),
            crate::keystore::LEGACY_SIBLING_SECRETS_PASSPHRASE,
        )
        .unwrap()
        .put(device, b"device")
        .unwrap();

        for _ in 0..2 {
            let store =
                PartitionedSecretStore::open_with_vault_key(&vault, &state, Box::new(key_store()))
                    .unwrap();
            assert_eq!(store.get(ACCOUNT_PHRASE_SECRET_NAME).unwrap(), None);
            assert_eq!(store.get(device).unwrap().as_deref(), Some(&b"device"[..]));
            assert!(crate::reveal_account_phrase(&store).is_err());
            store.delete(ACCOUNT_PHRASE_SECRET_NAME).unwrap();
        }
        assert_eq!(key_store().get(ACCOUNT_PHRASE_SECRET_NAME).unwrap(), None);
        assert_eq!(
            locate_vault_key(Some(&MemoryStore::new()), &state).unwrap(),
            VaultKeyLocation::NotSaved
        );
    }

    /// Builds the entry without reading or writing Credential Manager.
    #[cfg(windows)]
    #[test]
    fn cntrl_f_240_windows_target_matches_keyring() {
        let entry = KeyringStore::entry(TEST_ENTRY).unwrap();
        let cred = entry
            .get_credential()
            .downcast_ref::<keyring::windows::WinCredential>()
            .unwrap();
        assert_eq!(cred.target_name, windows_credential_target(TEST_ENTRY));
    }

    /// Builds the entry without reading or writing the Keychain.
    #[cfg(target_os = "macos")]
    #[test]
    fn cntrl_f_240_macos_entry_matches_keyring() {
        let entry = KeyringStore::entry(TEST_ENTRY).unwrap();
        let cred = entry
            .get_credential()
            .downcast_ref::<keyring::macos::MacCredential>()
            .unwrap();
        assert_eq!(cred.service, OS_STORE_SERVICE);
        assert_eq!(cred.account, TEST_ENTRY);
    }
}
