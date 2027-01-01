//! OS credential manager for the vault key, separate from vault data (`ENG.SYN.240.205.COR`).
//!
//! The 12-word vault key lives in the platform credential store (Windows Credential
//! Manager, macOS Keychain or Linux Secret Service). Device keys, PIN verifiers, and other host-local
//! secrets stay in a passphrase-sealed file under the host state directory, never under
//! the vault data folder.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use zeroize::Zeroize;

use crate::derive::derive_account;
use crate::keystore::{SealedFileStore, SecretStore, ACCOUNT_PHRASE_SECRET_NAME, OS_STORE_SERVICE};
use crate::phrase::Phrase;
#[cfg(any(windows, target_os = "macos"))]
use crate::profile::check_os_entry;
use crate::profile::real_profile_in_use;
use crate::seal::KeyError;

const DEVICE_SECRETS_FILE: &str = "device.secrets";
/// Entry (host device secrets) holding the vault key wrapped under a PIN or password.
const PROTECTED_KEY_PREFIX: &str = "central.vault.key.protected.";
const VAULT_KEY_SECRETS_FILE: &str = "vault-key.secrets";
const LOCAL_DEVICE_PASSPHRASE: &str = "central-host-device-v1";
const HOST_VAULT_KEY_PASSPHRASE: &str = "central-vault-key-file-v1";
const CREDENTIAL_PROBE: &str = "central.credential.probe";

/// The state directory set with `CENTRAL_STATE_DIR`. Every vault then shares it.
pub fn custom_state_dir() -> Option<PathBuf> {
    let custom = std::env::var("CENTRAL_STATE_DIR").ok()?;
    let trimmed = custom.trim();
    (!trimmed.is_empty()).then(|| PathBuf::from(trimmed))
}

/// Host state directory for sealed device secrets (sibling of vault data on desktop).
pub fn default_host_state_dir(vault_data_dir: &Path) -> PathBuf {
    if let Some(custom) = custom_state_dir() {
        return custom;
    }
    match vault_data_dir.file_name() {
        Some(name) if name == "vault" => vault_data_dir
            .parent()
            .unwrap_or(vault_data_dir)
            .join("state"),
        Some(name) => {
            // The whole name: `Home 1.a` and `Home 1.b` are different vaults.
            let mut name = name.to_os_string();
            name.push(".host-state");
            vault_data_dir.with_file_name(name)
        }
        None => vault_data_dir.to_path_buf(),
    }
}

/// Where older versions kept the state of a vault whose folder name has a dot: they dropped
/// the part after the last dot. `None` when that is the same folder as today.
pub fn old_host_state_dir(vault_data_dir: &Path) -> Option<PathBuf> {
    if custom_state_dir().is_some() || vault_data_dir.file_name()? == "vault" {
        return None;
    }
    let old = vault_data_dir.with_extension("host-state");
    (old != default_host_state_dir(vault_data_dir)).then_some(old)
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

/// Entry in the OS credential store that holds the random key of a host secrets file.
fn file_key_entry(file: &str) -> String {
    format!("central.file-key.{file}")
}

/// Opens a host secrets file. With a usable OS credential store the file is sealed under
/// a random key kept there, so no passphrase is built into the app. A file made under the
/// old built-in passphrase is moved to the random key the first time it is opened.
/// With no credential store the file keeps the built-in passphrase: the vault key is then
/// kept under the owner's password instead (see `protect_vault_key`).
fn open_host_file(
    path: PathBuf,
    legacy: &str,
    os: Option<&dyn SecretStore>,
) -> Result<SealedFileStore, KeyError> {
    let Some(os) = os else {
        return SealedFileStore::open(path, legacy);
    };
    let entry = file_key_entry(
        &path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
    );
    let key = match os.get(&entry)? {
        Some(bytes) => String::from_utf8(bytes).map_err(|e| KeyError::Store(e.to_string()))?,
        None => {
            let mut raw = [0u8; 32];
            rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut raw);
            let hex: String = raw.iter().map(|b| format!("{b:02x}")).collect();
            os.put(&entry, hex.as_bytes())?;
            hex
        }
    };
    match SealedFileStore::open(&path, &key) {
        Ok(store) => Ok(store),
        Err(first) => match SealedFileStore::open_rekeyed(&path, legacy, &key) {
            Ok(store) => Ok(store),
            // Neither opens it: the key that sealed it is gone (the key store was reset,
            // or the file came from another computer). Keeping it in place would shut the
            // owner out even with the recovery words, so it is moved aside, never deleted.
            Err(KeyError::AuthFailed) => {
                set_aside_unreadable(&path)?;
                SealedFileStore::open(&path, &key)
            }
            Err(_) => Err(first),
        },
    }
}

/// Renames a secrets file that can no longer be opened to the first free `<name>.old-N`.
fn set_aside_unreadable(path: &Path) -> Result<(), KeyError> {
    let aside = (1u32..)
        .map(|n| {
            let mut name = path.as_os_str().to_os_string();
            name.push(format!(".old-{n}"));
            PathBuf::from(name)
        })
        .find(|aside| !aside.exists())
        .ok_or_else(|| KeyError::Store("no free name for the old secrets file".into()))?;
    fs::rename(path, aside).map_err(|e| KeyError::Store(e.to_string()))
}

/// The OS credential store that holds the file keys, when this computer has a usable one.
fn host_file_os() -> Option<Box<dyn SecretStore>> {
    if prefer_host_file_vault_key() {
        return None;
    }
    os_vault_key_store()
        .ok()
        .filter(|os| os_credential_usable(os.as_ref()))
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
    Ok(Box::new(open_host_file(
        host_vault_key_secrets_path(host_state_dir),
        HOST_VAULT_KEY_PASSPHRASE,
        host_file_os().as_deref(),
    )?))
}

/// Short public id of the account a vault key opens. Safe to show: it comes from the
/// account's public key.
pub fn vault_key_id(phrase: &Phrase) -> String {
    account_key_id(&hex::encode(
        derive_account(phrase).signing.verifying_key().to_bytes(),
    ))
}

fn account_key_id(account_public_hex: &str) -> String {
    account_public_hex.chars().take(16).collect()
}

/// Entry name for the key of one account. Every vault has its own account, so vaults on
/// one device don't share an entry. `None` gives the one name older versions used.
pub fn vault_key_entry_name(account_public_hex: Option<&str>) -> String {
    match account_public_hex {
        Some(account) => format!("{ACCOUNT_PHRASE_SECRET_NAME}.{}", account_key_id(account)),
        None => ACCOUNT_PHRASE_SECRET_NAME.to_string(),
    }
}

/// Entry name for this key itself, so a key can only be saved under its own account.
fn entry_name_of(secret: &[u8]) -> String {
    match key_id_of(secret) {
        Some(id) => format!("{ACCOUNT_PHRASE_SECRET_NAME}.{id}"),
        None => ACCOUNT_PHRASE_SECRET_NAME.to_string(),
    }
}

fn key_id_of(secret: &[u8]) -> Option<String> {
    let words = std::str::from_utf8(secret).ok()?;
    Phrase::parse(words)
        .ok()
        .map(|phrase| vault_key_id(&phrase))
}

/// The saved key of `account` and the entry it is under. The entry with the old shared
/// name counts only when its key belongs to `account`; it is read, never moved or changed.
/// With no account to compare with, only the old name can be looked up.
fn find_vault_key(
    store: &dyn SecretStore,
    account: Option<&str>,
) -> Result<Option<(String, Vec<u8>)>, KeyError> {
    if account.is_some() {
        let own = vault_key_entry_name(account);
        if let Some(secret) = store.get(&own)? {
            return Ok(Some((own, secret)));
        }
    }
    let Some(mut secret) = store.get(ACCOUNT_PHRASE_SECRET_NAME)? else {
        return Ok(None);
    };
    if let Some(account) = account {
        if key_id_of(&secret) != Some(account_key_id(account)) {
            secret.zeroize();
            return Ok(None);
        }
    }
    Ok(Some((ACCOUNT_PHRASE_SECRET_NAME.to_string(), secret)))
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

/// Find where the key of `account` is saved and the name of its entry, without returning
/// the key or creating any file.
pub fn vault_key_location(
    host_state_dir: &Path,
    account: Option<&str>,
) -> Result<(VaultKeyLocation, String), KeyError> {
    let os = if prefer_host_file_vault_key() {
        None
    } else {
        os_vault_key_store().ok()
    };
    locate_vault_key(os.as_deref(), host_state_dir, account)
}

/// Same as [`vault_key_location`], with a custom OS store (`None` when it is turned off).
pub fn locate_vault_key(
    os: Option<&dyn SecretStore>,
    host_state_dir: &Path,
    account: Option<&str>,
) -> Result<(VaultKeyLocation, String), KeyError> {
    let in_os = os.map(|os| vault_key_entry(os, account));
    if let Some(Ok(Some(entry))) = in_os {
        return Ok((VaultKeyLocation::OsStore, entry));
    }
    let file = host_vault_key_secrets_path(host_state_dir);
    // Opening a missing file would create it.
    if file.is_file() {
        let file = open_host_file(file, HOST_VAULT_KEY_PASSPHRASE, host_file_os().as_deref())?;
        if let Some(entry) = vault_key_entry(&file, account)? {
            return Ok((VaultKeyLocation::SealedFile, entry));
        }
    }
    let location = match in_os {
        Some(Err(_)) => VaultKeyLocation::OsStoreUnavailable,
        _ => VaultKeyLocation::NotSaved,
    };
    Ok((location, vault_key_entry_name(account)))
}

fn vault_key_entry(
    store: &dyn SecretStore,
    account: Option<&str>,
) -> Result<Option<String>, KeyError> {
    Ok(find_vault_key(store, account)?.map(|(entry, mut secret)| {
        secret.zeroize();
        entry
    }))
}

/// Removes the key of `account` from every place this device may keep it: the OS store,
/// Central's sealed file and the old file next to the vault. Another account's key stays.
/// An error means a copy may be left.
pub fn forget_vault_key(
    vault_data_dir: &Path,
    host_state_dir: &Path,
    account: &str,
) -> Result<(), KeyError> {
    let (os, opened) = if prefer_host_file_vault_key() {
        (None, Ok(()))
    } else {
        match os_vault_key_store() {
            Ok(os) => (Some(os), Ok(())),
            Err(err) => (None, Err(err)),
        }
    };
    // Clear the files even when the OS store can't be opened, then report it.
    forget_vault_key_in(os.as_deref(), vault_data_dir, host_state_dir, account).and(opened)
}

fn forget_vault_key_in(
    os: Option<&dyn SecretStore>,
    vault_data_dir: &Path,
    host_state_dir: &Path,
    account: &str,
) -> Result<(), KeyError> {
    // Try every place before reporting, so one failure doesn't leave the other copies.
    let mut result = os.map_or(Ok(()), |os| delete_vault_key(os, account));
    for (path, passphrase) in [
        (
            host_vault_key_secrets_path(host_state_dir),
            HOST_VAULT_KEY_PASSPHRASE,
        ),
        (
            legacy_sibling_secrets_path(vault_data_dir),
            crate::keystore::LEGACY_SIBLING_SECRETS_PASSPHRASE,
        ),
    ] {
        // Opening a missing file would create it.
        if path.is_file() {
            let removed = open_host_file(path, passphrase, host_file_os().as_deref())
                .and_then(|file| delete_vault_key(&file, account));
            result = result.and(removed);
        }
    }
    result
}

fn delete_vault_key(store: &dyn SecretStore, account: &str) -> Result<(), KeyError> {
    // At most two entries: the account's own and the old shared one.
    for _ in 0..2 {
        let Some(entry) = vault_key_entry(store, Some(account))? else {
            return Ok(());
        };
        store.delete(&entry)?;
    }
    match vault_key_entry(store, Some(account))? {
        None => Ok(()),
        Some(_) => Err(KeyError::Store("the saved key is still there".into())),
    }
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
///
/// Callers always use [`ACCOUNT_PHRASE_SECRET_NAME`]; this store turns it into the entry
/// of the vault's own account (see [`vault_key_entry_name`]).
pub struct PartitionedSecretStore {
    vault_key: Box<dyn SecretStore>,
    /// Account of the vault in `vault_data_dir`; for a new vault, set when its key is saved.
    account: Mutex<Option<String>>,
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
        Self::open_stores(vault_data_dir, host_state_dir, vault_key, true)
    }

    /// Same as [`Self::open`], for an owner who chose not to save the key: it stays in
    /// memory until the store is dropped. A key in the old `.secrets` file is not used and
    /// not removed, because that file may have the only copy.
    pub fn open_without_saving_key(
        vault_data_dir: &Path,
        host_state_dir: &Path,
    ) -> Result<Self, KeyError> {
        Self::open_stores(
            vault_data_dir,
            host_state_dir,
            Box::new(crate::MemoryStore::new()),
            false,
        )
    }

    fn open_stores(
        vault_data_dir: &Path,
        host_state_dir: &Path,
        vault_key: Box<dyn SecretStore>,
        saves_key: bool,
    ) -> Result<Self, KeyError> {
        fs::create_dir_all(host_state_dir).map_err(|e| KeyError::Store(e.to_string()))?;
        let local_path = host_device_secrets_path(host_state_dir);
        let local = open_host_file(
            local_path,
            LOCAL_DEVICE_PASSPHRASE,
            host_file_os().as_deref(),
        )?;
        let store = Self {
            vault_key,
            account: Mutex::new(None),
            local,
            vault_data_dir: vault_data_dir.to_path_buf(),
        };
        store.migrate_legacy_sibling(saves_key)?;
        Ok(store)
    }

    /// Says whose key this store looks for: the hex public key of the vault's account.
    pub fn for_account(self, account_public_hex: Option<String>) -> Self {
        Self {
            account: Mutex::new(account_public_hex),
            ..self
        }
    }

    fn account(&self) -> Result<Option<String>, KeyError> {
        self.account
            .lock()
            .map(|account| account.clone())
            .map_err(|_| KeyError::Store("vault key account poisoned".into()))
    }

    /// With no account and no vault yet, no saved key can be this vault's.
    fn has_nothing_to_match(&self, account: Option<&str>) -> bool {
        account.is_none() && !self.vault_data_dir.join("vault.sqlite").exists()
    }

    fn get_vault_key(&self) -> Result<Option<Vec<u8>>, KeyError> {
        let account = self.account()?;
        if self.has_nothing_to_match(account.as_deref()) {
            return Ok(None);
        }
        let found = find_vault_key(self.vault_key.as_ref(), account.as_deref())?;
        if found.is_none() && self.vault_key_is_protected()? {
            return Err(KeyError::Locked);
        }
        Ok(found.map(|(_, secret)| secret))
    }

    fn protected_entry(&self) -> Result<Option<String>, KeyError> {
        Ok(self
            .account()?
            .map(|account| format!("{PROTECTED_KEY_PREFIX}{account}")))
    }

    /// Whether the saved vault key is kept only under a PIN or password.
    pub fn vault_key_is_protected(&self) -> Result<bool, KeyError> {
        let Some(entry) = self.protected_entry()? else {
            return Ok(false);
        };
        Ok(self
            .local
            .get(&entry)?
            .is_some_and(|bytes| crate::is_password_wrapped(&bytes)))
    }

    /// Keeps the saved vault key only under `password`: it is wrapped, read back and
    /// compared, and only then is the plain entry deleted. No saved key is an error.
    pub fn protect_vault_key(&self, password: &str) -> Result<(), KeyError> {
        let entry = self.protected_entry()?.ok_or(KeyError::NotFound)?;
        let plain = find_vault_key(self.vault_key.as_ref(), self.account()?.as_deref())?
            .map(|(_, secret)| zeroize::Zeroizing::new(secret))
            .ok_or(KeyError::NotFound)?;
        let wrapped = crate::wrap_with_password(password, &plain)?;
        self.local.put(&entry, &wrapped)?;
        let back = self.local.get(&entry)?.ok_or(KeyError::NotFound)?;
        if crate::unwrap_with_password(password, &back)?.as_slice() != plain.as_slice() {
            let _ = self.local.delete(&entry);
            return Err(KeyError::Crypto);
        }
        self.delete_vault_key()
    }

    /// The vault key words, opened with `password`. Nothing is saved.
    pub fn unlock_vault_key(
        &self,
        password: &str,
    ) -> Result<zeroize::Zeroizing<Vec<u8>>, KeyError> {
        let entry = self.protected_entry()?.ok_or(KeyError::NotFound)?;
        let wrapped = self.local.get(&entry)?.ok_or(KeyError::NotFound)?;
        crate::unwrap_with_password(password, &wrapped)
    }

    /// Takes the protection off: the key is saved plain again and the wrapped copy removed.
    pub fn unprotect_vault_key(&self, password: &str) -> Result<(), KeyError> {
        let entry = self.protected_entry()?.ok_or(KeyError::NotFound)?;
        let plain = self.unlock_vault_key(password)?;
        self.put_vault_key(&plain)?;
        self.local.delete(&entry)
    }

    fn put_vault_key(&self, secret: &[u8]) -> Result<(), KeyError> {
        self.vault_key.put(&entry_name_of(secret), secret)?;
        if let Some(phrase) = std::str::from_utf8(secret)
            .ok()
            .and_then(|words| Phrase::parse(words).ok())
        {
            let public = derive_account(&phrase).signing.verifying_key().to_bytes();
            *self
                .account
                .lock()
                .map_err(|_| KeyError::Store("vault key account poisoned".into()))? =
                Some(hex::encode(public));
        }
        // A key saved plain again (the owner entered it) replaces any protected copy.
        if let Some(entry) = self.protected_entry()? {
            self.local.delete(&entry)?;
        }
        Ok(())
    }

    /// Removes this vault's own entry, and the old shared one only when it holds the same
    /// account's key.
    fn delete_vault_key(&self) -> Result<(), KeyError> {
        match self.account()? {
            Some(account) => delete_vault_key(self.vault_key.as_ref(), &account),
            None => Ok(()),
        }
    }

    pub fn vault_data_dir(&self) -> &Path {
        &self.vault_data_dir
    }

    pub fn host_device_secrets_file(&self) -> &Path {
        self.local.path()
    }

    fn migrate_legacy_sibling(&self, saves_key: bool) -> Result<(), KeyError> {
        let legacy = legacy_sibling_secrets_path(&self.vault_data_dir);
        if !legacy.is_file() {
            return Ok(());
        }
        let legacy_store =
            SealedFileStore::open(&legacy, crate::keystore::LEGACY_SIBLING_SECRETS_PASSPHRASE)?;
        let legacy_phrase = if saves_key {
            legacy_store.get(ACCOUNT_PHRASE_SECRET_NAME)?
        } else {
            None
        };
        let entry = legacy_phrase.as_deref().map(entry_name_of);
        if let (Some(phrase), Some(entry)) = (&legacy_phrase, &entry) {
            if self.vault_key.get(entry)?.is_none() {
                self.vault_key.put(entry, phrase)?;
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
        // Drop the phrase from the legacy file only when the saved one is the same:
        // otherwise this file has the only copy.
        if let Some(entry) = entry {
            if self.vault_key.get(&entry)? == legacy_phrase {
                let _ = legacy_store.delete(ACCOUNT_PHRASE_SECRET_NAME);
            }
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
            self.put_vault_key(secret)
        } else {
            self.local.put(name, secret)
        }
    }

    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, KeyError> {
        if name == ACCOUNT_PHRASE_SECRET_NAME {
            self.get_vault_key()
        } else {
            self.local.get(name)
        }
    }

    fn delete(&self, name: &str) -> Result<(), KeyError> {
        if name == ACCOUNT_PHRASE_SECRET_NAME {
            self.delete_vault_key()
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
        let locate = |os: Option<&dyn SecretStore>| locate_vault_key(os, &state, None).unwrap().0;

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
            locate_vault_key(Some(&MemoryStore::new()), &state, None)
                .unwrap()
                .0,
            VaultKeyLocation::NotSaved
        );
    }

    fn account_of(phrase: &Phrase) -> String {
        hex::encode(derive_account(phrase).signing.verifying_key().to_bytes())
    }

    #[test]
    fn cntrl_f_283_forget_removes_every_copy_of_this_key_only() {
        let dir = tempfile::tempdir().unwrap();
        let (vault, state) = (dir.path().join("vault"), dir.path().join("state"));
        let (mine, other) = (Phrase::generate(), Phrase::generate());
        let (account, other_account) = (account_of(&mine), account_of(&other));
        let os = MemoryStore::new();
        let file = || {
            SealedFileStore::open(
                host_vault_key_secrets_path(&state),
                HOST_VAULT_KEY_PASSPHRASE,
            )
            .unwrap()
        };
        let old_file = || {
            SealedFileStore::open(
                legacy_sibling_secrets_path(&vault),
                crate::keystore::LEGACY_SIBLING_SECRETS_PASSPHRASE,
            )
            .unwrap()
        };
        let save_everywhere = || {
            for store in [&os as &dyn SecretStore, &file(), &old_file()] {
                store_account_phrase(store, &mine).unwrap();
                for phrase in [&mine, &other] {
                    let name = vault_key_entry_name(Some(&account_of(phrase)));
                    store.put(&name, phrase.words().as_bytes()).unwrap();
                }
            }
        };
        let left = |store: &dyn SecretStore, account: &str| {
            vault_key_entry(store, Some(account)).unwrap().is_some()
        };

        save_everywhere();
        forget_vault_key_in(Some(&os), &vault, &state, &account).unwrap();
        for store in [&os as &dyn SecretStore, &file(), &old_file()] {
            assert!(!left(store, &account));
            assert!(left(store, &other_account));
        }

        // A key store that can't be reached is reported, and the files are still cleared.
        save_everywhere();
        assert!(forget_vault_key_in(Some(&UnavailableStore), &vault, &state, &account).is_err());
        assert!(!left(&file(), &account) && !left(&old_file(), &account));

        // The old shared entry stays when it holds another vault's key.
        store_account_phrase(&os, &other).unwrap();
        forget_vault_key_in(Some(&os), &vault, &state, &account).unwrap();
        assert!(os.get(ACCOUNT_PHRASE_SECRET_NAME).unwrap().is_some());
    }

    #[test]
    fn cntrl_f_283_forgetting_creates_no_files() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state");
        let account = account_of(&Phrase::generate());
        forget_vault_key_in(None, &dir.path().join("vault"), &state, &account).unwrap();
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn cntrl_f_312_recovery_names_the_entry_that_has_the_key() {
        let dir = tempfile::tempdir().unwrap();
        let (mine, other) = (Phrase::generate(), Phrase::generate());
        let account = account_of(&mine);
        let own = vault_key_entry_name(Some(&account));
        let os = MemoryStore::new();
        let locate = || locate_vault_key(Some(&os), dir.path(), Some(&account)).unwrap();

        store_account_phrase(&os, &other).unwrap();
        assert_eq!(locate(), (VaultKeyLocation::NotSaved, own.clone()));
        store_account_phrase(&os, &mine).unwrap();
        assert_eq!(
            locate(),
            (VaultKeyLocation::OsStore, ACCOUNT_PHRASE_SECRET_NAME.into())
        );
        os.put(&own, mine.words().as_bytes()).unwrap();
        assert_eq!(locate(), (VaultKeyLocation::OsStore, own));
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

    #[test]
    fn cntrl_b_027_host_files_move_off_the_built_in_passphrase() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("device.secrets");
        let old = SealedFileStore::open(&path, LOCAL_DEVICE_PASSPHRASE).unwrap();
        old.put("a", b"one").unwrap();
        drop(old);
        let os = MemoryStore::new();
        let store = open_host_file(path.clone(), LOCAL_DEVICE_PASSPHRASE, Some(&os)).unwrap();
        assert_eq!(store.get("a").unwrap().as_deref(), Some(&b"one"[..]));
        drop(store);
        assert!(
            SealedFileStore::open(&path, LOCAL_DEVICE_PASSPHRASE).is_err(),
            "the built-in passphrase no longer opens the file"
        );
        let again = open_host_file(path, LOCAL_DEVICE_PASSPHRASE, Some(&os)).unwrap();
        assert_eq!(again.get("a").unwrap().as_deref(), Some(&b"one"[..]));
    }

    #[test]
    fn cntrl_b_027_a_lost_file_key_sets_the_file_aside_instead_of_locking_out() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("device.secrets");
        let before = MemoryStore::new();
        let store = open_host_file(path.clone(), LOCAL_DEVICE_PASSPHRASE, Some(&before)).unwrap();
        store.put("a", b"one").unwrap();
        drop(store);
        let sealed = fs::read(&path).unwrap();
        // The key store no longer holds the key that sealed the file.
        let after = MemoryStore::new();
        let fresh = open_host_file(path.clone(), LOCAL_DEVICE_PASSPHRASE, Some(&after)).unwrap();
        assert_eq!(fresh.get("a").unwrap(), None);
        assert_eq!(
            fs::read(dir.path().join("device.secrets.old-1")).unwrap(),
            sealed
        );
        // With no key store to ask, a file is left where it is.
        drop(fresh);
        let kept = fs::read(&path).unwrap();
        assert!(open_host_file(path.clone(), LOCAL_DEVICE_PASSPHRASE, None).is_err());
        assert_eq!(fs::read(&path).unwrap(), kept);
    }

    #[test]
    fn cntrl_b_027_protected_vault_key_needs_the_password() {
        let dir = tempfile::tempdir().unwrap();
        let (data, state) = (dir.path().join("vault"), dir.path().join("state"));
        let phrase = Phrase::generate();
        let words = phrase.words();
        let open = || {
            PartitionedSecretStore::open_with_vault_key(&data, &state, Box::new(MemoryStore::new()))
                .unwrap()
        };
        let store = open();
        assert!(!store.vault_key_is_protected().unwrap());
        store
            .put(ACCOUNT_PHRASE_SECRET_NAME, words.as_bytes())
            .unwrap();
        store.protect_vault_key("long password").unwrap();
        assert!(store.vault_key_is_protected().unwrap());
        // The plain key is gone, so reading it asks for the password.
        assert!(matches!(
            store.get(ACCOUNT_PHRASE_SECRET_NAME),
            Err(KeyError::Locked)
        ));
        assert!(matches!(
            store.unlock_vault_key("wrong"),
            Err(KeyError::AuthFailed)
        ));
        let opened = store.unlock_vault_key("long password").unwrap();
        assert_eq!(opened.as_slice(), words.as_bytes());
        // Nothing readable is left in the host files.
        for file in [
            host_device_secrets_path(&state),
            host_vault_key_secrets_path(&state),
        ] {
            if let Ok(bytes) = std::fs::read(file) {
                assert!(!bytes.windows(words.len()).any(|w| w == words.as_bytes()));
            }
        }
        store.unprotect_vault_key("long password").unwrap();
        assert!(!store.vault_key_is_protected().unwrap());
        assert_eq!(
            store.get(ACCOUNT_PHRASE_SECRET_NAME).unwrap().unwrap(),
            words.as_bytes()
        );
    }
}
