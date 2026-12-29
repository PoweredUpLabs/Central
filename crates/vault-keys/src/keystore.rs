//! Secret stores and PIN verifier.

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use argon2::{Algorithm, Argon2, Params, Version};
use rand::RngCore;
use zeroize::Zeroize;

use crate::phrase::Phrase;
use crate::seal::{open, seal, KeyError};

#[cfg(target_os = "linux")]
use crate::profile::check_os_entry;
#[cfg(target_os = "linux")]
use secret_service::{EncryptionType, SecretService};

/// Secret-store name for the recovery phrase (reveal-only path).
pub const ACCOUNT_PHRASE_SECRET_NAME: &str = "central.account.phrase";

/// Name Central saves its secrets under in every OS store (`keyring` service, Secret
/// Service `app` attribute).
pub const OS_STORE_SERVICE: &str = "central";

/// Label of a secret in the Linux keyring, as Passwords and Keys lists it.
pub fn secret_service_label(name: &str) -> String {
    format!("{OS_STORE_SERVICE}:{name}")
}

const FILE_STORE_AAD: &[u8] = b"central/sealed-file-store/v1";
/// Passphrase for the legacy sibling `{vault_dir}.secrets` store (pre CNTRL-F-080).
pub const LEGACY_SIBLING_SECRETS_PASSPHRASE: &str = "central-local-v1";

/// Secret names migrated from the legacy sibling store into host device secrets.
pub const LEGACY_DEVICE_SECRET_NAME: &str = "central.device.secret";
pub const LEGACY_DEVICE_CERT_NAME: &str = "central.device.cert";
pub const LEGACY_HOST_PIN_SECRET_NAMES: &[&str] = &[
    "central.app.pin.salt",
    "central.app.pin.verifier",
    "central.app.lock.kind",
];
const PIN_PARAMS_M_KIB: u32 = 19 * 1024;
const PIN_PARAMS_T: u32 = 2;
const PIN_PARAMS_P: u32 = 1;

/// Put / get / delete named secrets.
pub trait SecretStore {
    fn put(&self, name: &str, secret: &[u8]) -> Result<(), KeyError>;
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, KeyError>;
    fn delete(&self, name: &str) -> Result<(), KeyError>;
}

/// In-memory store for tests.
#[derive(Default)]
pub struct MemoryStore {
    inner: Mutex<HashMap<String, Vec<u8>>>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl SecretStore for MemoryStore {
    fn put(&self, name: &str, secret: &[u8]) -> Result<(), KeyError> {
        let mut map = self
            .inner
            .lock()
            .map_err(|_| KeyError::Store("memory store poisoned".into()))?;
        map.insert(name.to_string(), secret.to_vec());
        Ok(())
    }

    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, KeyError> {
        let map = self
            .inner
            .lock()
            .map_err(|_| KeyError::Store("memory store poisoned".into()))?;
        Ok(map.get(name).cloned())
    }

    fn delete(&self, name: &str) -> Result<(), KeyError> {
        let mut map = self
            .inner
            .lock()
            .map_err(|_| KeyError::Store("memory store poisoned".into()))?;
        map.remove(name);
        Ok(())
    }
}

impl std::fmt::Debug for MemoryStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}

/// OS Secret Service store (collection `default`, attribute `app=central`).
///
/// On non-Linux hosts this type exists for API stability but every call returns
/// [`KeyError::Store`]; use [`SealedFileStore`] instead.
pub struct SecretServiceStore;

impl SecretServiceStore {
    pub fn new() -> Self {
        Self
    }

    #[cfg(target_os = "linux")]
    fn block_on<F, T>(fut: F) -> Result<T, KeyError>
    where
        F: std::future::Future<Output = Result<T, KeyError>> + Send + 'static,
        T: Send + 'static,
    {
        if tokio::runtime::Handle::try_current().is_ok() {
            let (tx, rx) = std::sync::mpsc::sync_channel(1);
            std::thread::spawn(move || {
                let rt = match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    Ok(rt) => rt,
                    Err(e) => {
                        let _ = tx.send(Err(KeyError::Store(e.to_string())));
                        return;
                    }
                };
                let _ = tx.send(rt.block_on(fut));
            });
            return rx
                .recv()
                .map_err(|_| KeyError::Store("Secret Service worker dropped".into()))?;
        }
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| KeyError::Store(e.to_string()))?;
        rt.block_on(fut)
    }
}

impl Default for SecretServiceStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_os = "linux")]
impl SecretStore for SecretServiceStore {
    fn put(&self, name: &str, secret: &[u8]) -> Result<(), KeyError> {
        check_os_entry(name)?;
        let name = name.to_string();
        let secret = secret.to_vec();
        Self::block_on(async move {
            let ss = SecretService::connect(EncryptionType::Dh)
                .await
                .map_err(|e| KeyError::Store(e.to_string()))?;
            let collection = ss
                .get_default_collection()
                .await
                .map_err(|e| KeyError::Store(e.to_string()))?;
            let mut attrs = HashMap::new();
            attrs.insert("app", OS_STORE_SERVICE);
            attrs.insert("name", name.as_str());
            if let Ok(items) = collection.search_items(attrs.clone()).await {
                for item in items {
                    let _ = item.delete().await;
                }
            }
            collection
                .create_item(
                    &secret_service_label(&name),
                    attrs,
                    &secret,
                    true,
                    "application/octet-stream",
                )
                .await
                .map_err(|e| KeyError::Store(e.to_string()))?;
            Ok(())
        })
    }

    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, KeyError> {
        check_os_entry(name)?;
        let name = name.to_string();
        Self::block_on(async move {
            let ss = SecretService::connect(EncryptionType::Dh)
                .await
                .map_err(|e| KeyError::Store(e.to_string()))?;
            let collection = ss
                .get_default_collection()
                .await
                .map_err(|e| KeyError::Store(e.to_string()))?;
            let mut attrs = HashMap::new();
            attrs.insert("app", OS_STORE_SERVICE);
            attrs.insert("name", name.as_str());
            let items = collection
                .search_items(attrs)
                .await
                .map_err(|e| KeyError::Store(e.to_string()))?;
            let Some(item) = items.into_iter().next() else {
                return Ok(None);
            };
            let secret = item
                .get_secret()
                .await
                .map_err(|e| KeyError::Store(e.to_string()))?;
            Ok(Some(secret))
        })
    }

    fn delete(&self, name: &str) -> Result<(), KeyError> {
        check_os_entry(name)?;
        let name = name.to_string();
        Self::block_on(async move {
            let ss = SecretService::connect(EncryptionType::Dh)
                .await
                .map_err(|e| KeyError::Store(e.to_string()))?;
            let collection = ss
                .get_default_collection()
                .await
                .map_err(|e| KeyError::Store(e.to_string()))?;
            let mut attrs = HashMap::new();
            attrs.insert("app", OS_STORE_SERVICE);
            attrs.insert("name", name.as_str());
            let items = collection
                .search_items(attrs)
                .await
                .map_err(|e| KeyError::Store(e.to_string()))?;
            for item in items {
                item.delete()
                    .await
                    .map_err(|e| KeyError::Store(e.to_string()))?;
            }
            Ok(())
        })
    }
}

#[cfg(not(target_os = "linux"))]
impl SecretStore for SecretServiceStore {
    fn put(&self, _name: &str, _secret: &[u8]) -> Result<(), KeyError> {
        Err(KeyError::Store(
            "Secret Service is only available on Linux; use SealedFileStore".into(),
        ))
    }

    fn get(&self, _name: &str) -> Result<Option<Vec<u8>>, KeyError> {
        Err(KeyError::Store(
            "Secret Service is only available on Linux; use SealedFileStore".into(),
        ))
    }

    fn delete(&self, _name: &str) -> Result<(), KeyError> {
        Err(KeyError::Store(
            "Secret Service is only available on Linux; use SealedFileStore".into(),
        ))
    }
}

impl std::fmt::Debug for SecretServiceStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}

/// Passphrase-sealed file store (mode `0600`). Fallback when no OS secret store.
pub struct SealedFileStore {
    path: PathBuf,
    key: [u8; 32],
    salt: [u8; 16],
    inner: Mutex<HashMap<String, Vec<u8>>>,
}

impl SealedFileStore {
    /// On-disk path of this store (host-local only; never under vault data).
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Open or create a sealed file at `path`, deriving the file key from `passphrase`.
    pub fn open(path: impl AsRef<Path>, passphrase: &str) -> Result<Self, KeyError> {
        if passphrase.is_empty() {
            return Err(KeyError::Store("passphrase required".into()));
        }
        let path = path.as_ref().to_path_buf();
        if path.exists() {
            let mut file = File::open(&path).map_err(|e| KeyError::Store(e.to_string()))?;
            let mut salt = [0u8; 16];
            file.read_exact(&mut salt)
                .map_err(|e| KeyError::Store(e.to_string()))?;
            let mut sealed = Vec::new();
            file.read_to_end(&mut sealed)
                .map_err(|e| KeyError::Store(e.to_string()))?;
            let key = file_key_from_passphrase(passphrase, &salt)?;
            let plain = open(&key, FILE_STORE_AAD, &sealed)?;
            let map = decode_map(&plain)?;
            Ok(Self {
                path,
                key,
                salt,
                inner: Mutex::new(map),
            })
        } else {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|e| KeyError::Store(e.to_string()))?;
            }
            let mut salt = [0u8; 16];
            rand::rngs::OsRng.fill_bytes(&mut salt);
            let key = file_key_from_passphrase(passphrase, &salt)?;
            let store = Self {
                path,
                key,
                salt,
                inner: Mutex::new(HashMap::new()),
            };
            store.persist()?;
            Ok(store)
        }
    }

    /// Opens a file sealed under `old`, then seals it again under `new` with a fresh salt.
    /// Used to move a file off a passphrase that is built into the app.
    pub fn open_rekeyed(path: impl AsRef<Path>, old: &str, new: &str) -> Result<Self, KeyError> {
        let mut store = Self::open(path, old)?;
        if new.is_empty() {
            return Err(KeyError::Store("passphrase required".into()));
        }
        let mut salt = [0u8; 16];
        rand::rngs::OsRng.fill_bytes(&mut salt);
        store.key = file_key_from_passphrase(new, &salt)?;
        store.salt = salt;
        store.persist()?;
        Ok(store)
    }

    fn persist(&self) -> Result<(), KeyError> {
        let map = self
            .inner
            .lock()
            .map_err(|_| KeyError::Store("sealed file store poisoned".into()))?;
        let plain = encode_map(&map);
        let sealed = seal(&self.key, FILE_STORE_AAD, &plain);
        let mut opts = OpenOptions::new();
        opts.create(true).write(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut file = opts
            .open(&self.path)
            .map_err(|e| KeyError::Store(e.to_string()))?;
        file.write_all(&self.salt)
            .map_err(|e| KeyError::Store(e.to_string()))?;
        file.write_all(&sealed)
            .map_err(|e| KeyError::Store(e.to_string()))?;
        file.sync_all()
            .map_err(|e| KeyError::Store(e.to_string()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = file
                .metadata()
                .map_err(|e| KeyError::Store(e.to_string()))?
                .permissions();
            perms.set_mode(0o600);
            fs::set_permissions(&self.path, perms).map_err(|e| KeyError::Store(e.to_string()))?;
        }
        Ok(())
    }
}

impl Drop for SealedFileStore {
    fn drop(&mut self) {
        self.key.zeroize();
        self.salt.zeroize();
        if let Ok(mut map) = self.inner.lock() {
            for value in map.values_mut() {
                value.zeroize();
            }
            map.clear();
        }
    }
}

impl SecretStore for SealedFileStore {
    fn put(&self, name: &str, secret: &[u8]) -> Result<(), KeyError> {
        {
            let mut map = self
                .inner
                .lock()
                .map_err(|_| KeyError::Store("sealed file store poisoned".into()))?;
            map.insert(name.to_string(), secret.to_vec());
        }
        self.persist()
    }

    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, KeyError> {
        let map = self
            .inner
            .lock()
            .map_err(|_| KeyError::Store("sealed file store poisoned".into()))?;
        Ok(map.get(name).cloned())
    }

    fn delete(&self, name: &str) -> Result<(), KeyError> {
        {
            let mut map = self
                .inner
                .lock()
                .map_err(|_| KeyError::Store("sealed file store poisoned".into()))?;
            if let Some(mut v) = map.remove(name) {
                v.zeroize();
            }
        }
        self.persist()
    }
}

impl std::fmt::Debug for SealedFileStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}

/// Argon2id PIN verifier (32-byte output). Never store the PIN itself.
pub fn pin_verifier(pin: &str, salt: &[u8; 16]) -> [u8; 32] {
    let params = Params::new(PIN_PARAMS_M_KIB, PIN_PARAMS_T, PIN_PARAMS_P, Some(32))
        .expect("valid Argon2id params");
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut out = [0u8; 32];
    argon
        .hash_password_into(pin.as_bytes(), salt, &mut out)
        .expect("Argon2id hash_password_into");
    out
}

/// Persist the recovery phrase in a secret store.
pub fn store_account_phrase(store: &dyn SecretStore, phrase: &Phrase) -> Result<(), KeyError> {
    store.put(ACCOUNT_PHRASE_SECRET_NAME, phrase.words().as_bytes())
}

/// Read the vault key from the local OS credential store (settings reveal / copy only).
pub fn reveal_account_phrase(store: &dyn SecretStore) -> Result<Phrase, KeyError> {
    let bytes = store
        .get(ACCOUNT_PHRASE_SECRET_NAME)?
        .ok_or(KeyError::NotFound)?;
    let words = String::from_utf8(bytes).map_err(|_| KeyError::InvalidPhrase)?;
    Phrase::parse(&words)
}

fn file_key_from_passphrase(passphrase: &str, salt: &[u8; 16]) -> Result<[u8; 32], KeyError> {
    let params = Params::new(PIN_PARAMS_M_KIB, PIN_PARAMS_T, PIN_PARAMS_P, Some(32))
        .map_err(|e| KeyError::Store(e.to_string()))?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = [0u8; 32];
    argon
        .hash_password_into(passphrase.as_bytes(), salt, &mut key)
        .map_err(|_| KeyError::Crypto)?;
    Ok(key)
}

fn encode_map(map: &HashMap<String, Vec<u8>>) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&(map.len() as u32).to_le_bytes());
    for (name, secret) in map {
        let name_bytes = name.as_bytes();
        out.extend_from_slice(&(name_bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(&(secret.len() as u32).to_le_bytes());
        out.extend_from_slice(secret);
    }
    out
}

fn decode_map(mut bytes: &[u8]) -> Result<HashMap<String, Vec<u8>>, KeyError> {
    if bytes.len() < 4 {
        return Err(KeyError::MalformedSealed);
    }
    let count = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
    bytes = &bytes[4..];
    let mut map = HashMap::with_capacity(count);
    for _ in 0..count {
        if bytes.len() < 4 {
            return Err(KeyError::MalformedSealed);
        }
        let name_len = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        bytes = &bytes[4..];
        if bytes.len() < name_len + 4 {
            return Err(KeyError::MalformedSealed);
        }
        let name = String::from_utf8(bytes[..name_len].to_vec()).map_err(|_| KeyError::Crypto)?;
        bytes = &bytes[name_len..];
        let secret_len = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        bytes = &bytes[4..];
        if bytes.len() < secret_len {
            return Err(KeyError::MalformedSealed);
        }
        let secret = bytes[..secret_len].to_vec();
        bytes = &bytes[secret_len..];
        map.insert(name, secret);
    }
    if !bytes.is_empty() {
        return Err(KeyError::MalformedSealed);
    }
    Ok(map)
}
