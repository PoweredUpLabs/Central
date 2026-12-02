//! Exclusive lock for a vault directory (`central.lock`).

use std::collections::HashMap;
use std::fs::OpenOptions;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use crate::vault::VaultError;

struct VaultLockInner {
    path: PathBuf,
    _file: std::fs::File,
}

impl Drop for VaultLockInner {
    fn drop(&mut self) {
        // Explicitly unlock before the file handle closes so same-process reopen
        // after UI teardown cannot race an advisory lock that still looks held.
        let _ = self._file.unlock();
        if let Ok(mut map) = registry().lock() {
            map.remove(&self.path);
        }
    }
}

static OPEN_VAULTS: OnceLock<Mutex<HashMap<PathBuf, std::sync::Weak<VaultLockInner>>>> =
    OnceLock::new();

fn registry() -> &'static Mutex<HashMap<PathBuf, std::sync::Weak<VaultLockInner>>> {
    OPEN_VAULTS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Holds the exclusive vault lock while a [`crate::VaultManager`] is alive.
#[allow(dead_code)]
pub struct VaultLock(Arc<VaultLockInner>);

impl VaultLock {
    pub fn acquire(vault_dir: &Path) -> Result<Self, VaultError> {
        let path = vault_dir
            .canonicalize()
            .unwrap_or_else(|_| vault_dir.to_path_buf());
        let mut map = registry()
            .lock()
            .map_err(|_| VaultError::InvalidInput("vault lock poisoned".into()))?;

        // Drop stale Weak entries left by prior VaultManager drops.
        map.retain(|_, weak| weak.upgrade().is_some());

        if map.get(&path).and_then(|w| w.upgrade()).is_some() {
            return Err(VaultError::InvalidInput("vault is already open".into()));
        }

        let lock_path = path.join("central.lock");
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&lock_path)?;
        file.try_lock()
            .map_err(|_| VaultError::InvalidInput("vault is already open".into()))?;

        let inner = Arc::new(VaultLockInner {
            path: path.clone(),
            _file: file,
        });
        map.insert(path, Arc::downgrade(&inner));
        Ok(Self(inner))
    }
}
