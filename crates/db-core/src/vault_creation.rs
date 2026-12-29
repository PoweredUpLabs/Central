//! Making a new vault as one step: it is finished, or nothing of it is left (CNTRL-F-270).
//!
//! 1. write [`UNFINISHED_VAULT_FILE`] into the folder (a folder with it refuses to open)
//! 2. make the vault and fill it, with the vault key in memory only
//! 3. remove the marker: from here it is a vault
//! 4. save the key on this device, if chosen, then save the folder as the one to open
//!
//! An error at any point removes what this call made, its saved key included, and puts the
//! host files back. Other vaults' saved keys are never touched. If the process dies before step 3, the marker stays and the folder is
//! refused; nothing in it is deleted later, because a later run can't know it made it.

use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use vault_keys::{
    default_host_state_dir, host_device_secrets_path, legacy_sibling_secrets_path,
    store_account_phrase, KeyError, MemoryStore, PartitionedSecretStore, Phrase, SecretStore,
    ACCOUNT_PHRASE_SECRET_NAME,
};

use crate::host_state::{set_aside_legacy_sibling_secrets, set_aside_other_keys, state_dir};
use crate::key_choice::KEY_CHOICE_FILE;
use crate::key_choice::{check_no_other_vault, open_secret_store, record_key_choice};
use crate::vault::{VaultError, VaultManager};
use crate::vault_location::{
    save_vault_dir, saved_vault_dir, write_atomic, LOCATION_FILE, VAULT_KEY_FILE,
};

/// Marks a folder where a new vault was started and not finished.
pub const UNFINISHED_VAULT_FILE: &str = "central-unfinished-vault.json";

/// What a new vault puts in its folder. The database first, so it goes first in cleanup.
const VAULT_FILES: [&str; 8] = [
    "vault.sqlite",
    "vault.sqlite-wal",
    "vault.sqlite-shm",
    crate::store::at_rest::HEADER_FILE,
    "automerge_actor.json",
    "master_identity.json",
    "sprint22-library.json",
    "central.lock",
];
const VAULT_DIRS: [&str; 2] = ["automerge", "cas"];

pub struct NewVault<'a> {
    pub vault_dir: &'a Path,
    /// Default vault folder, beside which the location is saved. `None` saves no location.
    pub default_dir: Option<&'a Path>,
    pub phrase: &'a Phrase,
    pub save_key: bool,
}

/// Points where tests can make creation fail.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreateStep {
    Marked,
    Opened,
    Filled,
    Finished,
    KeySaved,
    LocationSaved,
}

impl CreateStep {
    pub const ALL: [Self; 6] = [
        Self::Marked,
        Self::Opened,
        Self::Filled,
        Self::Finished,
        Self::KeySaved,
        Self::LocationSaved,
    ];
}

/// True when making a vault in `dir` stopped partway.
pub fn is_unfinished_vault(dir: &Path) -> bool {
    dir.join(UNFINISHED_VAULT_FILE).exists()
}

pub fn check_not_unfinished_vault(dir: &Path) -> Result<(), VaultError> {
    if is_unfinished_vault(dir) {
        return Err(VaultError::UnsafeVaultFolder(
            "Central stopped while making a vault in this folder, so it can't be used. Choose a different folder.".into(),
        ));
    }
    Ok(())
}

/// Makes a vault and runs `fill` on it before it counts as made. `at` is a test seam.
pub fn create_vault<E: From<VaultError>>(
    new: &NewVault<'_>,
    fill: impl FnOnce(&VaultManager) -> Result<(), E>,
    at: &dyn Fn(CreateStep) -> Result<(), E>,
) -> Result<VaultManager, E> {
    check_not_unfinished_vault(new.vault_dir)?;
    check_no_vault(new)?;
    let mut undo = Undo::start(new)?;
    // A failed build drops its vault, and with it the lock and open files, before the undo.
    let result = build(new, fill, at, &mut undo);
    if result.is_err() {
        undo.run();
    }
    result
}

fn check_no_vault(new: &NewVault<'_>) -> Result<(), VaultError> {
    check_no_other_vault(new.vault_dir, new.phrase)?;
    // An old lock file alone is not a vault.
    let mut names = VAULT_FILES.iter().chain(&VAULT_DIRS);
    if names.any(|name| *name != "central.lock" && new.vault_dir.join(name).exists()) {
        return Err(VaultError::UnsafeVaultFolder(
            "There is already a vault here. Open it with its key.".into(),
        ));
    }
    Ok(())
}

fn build<E: From<VaultError>>(
    new: &NewVault<'_>,
    fill: impl FnOnce(&VaultManager) -> Result<(), E>,
    at: &dyn Fn(CreateStep) -> Result<(), E>,
    undo: &mut Undo,
) -> Result<VaultManager, E> {
    let dir = new.vault_dir;
    at(CreateStep::Marked)?;
    record_key_choice(dir, new.phrase, new.save_key)?;
    undo.legacy_set_aside = set_aside_legacy_sibling_secrets(dir, Some(new.phrase))?;
    undo.set_aside = set_aside_other_keys(dir, Some(new.phrase))?;
    // Memory only: the key is saved on the device once the vault is finished.
    let store = PartitionedSecretStore::open_with_vault_key(
        dir,
        &default_host_state_dir(dir),
        Box::new(MemoryStore::new()),
    )
    .map_err(key_error)?;
    let vault = VaultManager::init_unchecked(dir, Some(new.phrase), &store)?;
    at(CreateStep::Opened)?;
    fill(&vault)?;
    at(CreateStep::Filled)?;
    vault.checkpoint_wal()?;
    fs::remove_file(dir.join(UNFINISHED_VAULT_FILE)).map_err(VaultError::from)?;
    at(CreateStep::Finished)?;

    if new.save_key {
        let store = open_secret_store(dir, Some(new.phrase))?;
        // The store finds and saves only this vault's key, under this vault's own name. A key
        // that is already there was not saved by this run, so the undo must leave it.
        let saved = store.get(ACCOUNT_PHRASE_SECRET_NAME).map_err(key_error)?;
        if saved.is_none() {
            store_account_phrase(undo.key.insert(store), new.phrase).map_err(key_error)?;
        }
    }
    at(CreateStep::KeySaved)?;
    if let Some(default_dir) = new.default_dir {
        if saved_vault_dir(default_dir).ok().as_deref() != Some(dir) {
            save_vault_dir(default_dir, dir)?;
        }
    }
    at(CreateStep::LocationSaved)?;
    Ok(vault)
}

fn key_error(err: KeyError) -> VaultError {
    VaultError::InvalidInput(err.to_string())
}

/// What to put back when creation fails.
struct Undo {
    dir: PathBuf,
    /// Folders this run made, deepest first.
    created_dirs: Vec<PathBuf>,
    /// Vault files and folders that were not there before.
    entries: Vec<PathBuf>,
    /// Host files as they were; `None` when there was none.
    host_files: Vec<(PathBuf, Option<Vec<u8>>)>,
    /// New name of another vault's device keys that were in the way.
    set_aside: Option<PathBuf>,
    /// New name of a legacy sibling `{vault}.secrets` file that was in the way.
    legacy_set_aside: Option<PathBuf>,
    /// The key store, once this run is about to save this vault's key in it.
    key: Option<PartitionedSecretStore>,
}

impl Undo {
    fn start(new: &NewVault<'_>) -> Result<Self, VaultError> {
        let dir = new.vault_dir;
        let state = default_host_state_dir(dir);
        // Before the snapshot: an older vault in the default folder may get its own copy now.
        let default_state = new.default_dir.map(state_dir).transpose()?;
        let mut created_dirs: Vec<PathBuf> = [Some(dir), Some(&state), default_state.as_deref()]
            .into_iter()
            .flatten()
            .flat_map(|path| path.ancestors().take_while(|parent| !parent.exists()))
            .filter(|path| !path.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .collect();
        created_dirs.sort_by_key(|path| std::cmp::Reverse(path.components().count()));
        created_dirs.dedup();

        let mut host = vec![
            host_device_secrets_path(&state),
            state.join(VAULT_KEY_FILE),
            state.join(KEY_CHOICE_FILE),
        ];
        host.extend(default_state.map(|state| state.join(LOCATION_FILE)));
        let host_files = host
            .into_iter()
            .map(|path| match fs::read(&path) {
                Ok(bytes) => Ok((path, Some(bytes))),
                Err(err) if err.kind() == ErrorKind::NotFound => Ok((path, None)),
                Err(err) => Err(err),
            })
            .collect::<Result<_, _>>()?;

        let mut undo = Self {
            dir: dir.to_path_buf(),
            created_dirs,
            entries: Vec::new(),
            host_files,
            set_aside: None,
            legacy_set_aside: None,
            key: None,
        };
        // `create_new`, so of two runs at once only one goes on.
        let marked = fs::create_dir_all(dir).and_then(|()| {
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(dir.join(UNFINISHED_VAULT_FILE))
        });
        if let Err(err) = marked {
            undo.created_dirs.retain(|path| dir.starts_with(path));
            undo.remove_created_dirs();
            check_not_unfinished_vault(dir)?;
            return Err(err.into());
        }
        // Another run may have finished between the first check and the marker.
        if let Err(err) = check_no_vault(new) {
            let _ = fs::remove_file(dir.join(UNFINISHED_VAULT_FILE));
            undo.created_dirs.retain(|path| dir.starts_with(path));
            undo.remove_created_dirs();
            return Err(err);
        }
        undo.entries = VAULT_FILES
            .iter()
            .chain(&VAULT_DIRS)
            .map(|name| dir.join(name))
            .filter(|path| !path.exists())
            .collect();
        Ok(undo)
    }

    fn run(mut self) {
        let marker = self.dir.join(UNFINISHED_VAULT_FILE);
        // Back in place first, so what a failed cleanup leaves can't open as a vault.
        let marked = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&marker)
            .map(|_| ());
        let mut results = vec![marked];
        for path in &self.entries {
            results.push(ignore_missing(if path.is_dir() {
                fs::remove_dir_all(path)
            } else {
                fs::remove_file(path)
            }));
        }
        if let Some(store) = self.key.take() {
            // Removes this vault's key only; other vaults' keys have other names.
            let removed = store.delete(ACCOUNT_PHRASE_SECRET_NAME);
            results.push(removed.map_err(std::io::Error::other));
        }
        if let Some(aside) = &self.set_aside {
            let device = host_device_secrets_path(&default_host_state_dir(&self.dir));
            results.push(fs::rename(aside, device));
        }
        if let Some(aside) = &self.legacy_set_aside {
            results.push(fs::rename(aside, legacy_sibling_secrets_path(&self.dir)));
        }
        for (path, before) in &self.host_files {
            results.push(match before {
                Some(bytes) if fs::read(path).is_ok_and(|now| now == *bytes) => Ok(()),
                Some(bytes) => write_atomic(path, bytes).map_err(std::io::Error::other),
                None => ignore_missing(fs::remove_file(path)),
            });
        }
        let errors: Vec<_> = results.into_iter().filter_map(Result::err).collect();
        if errors.is_empty() {
            let _ = fs::remove_file(&marker);
            self.remove_created_dirs();
        } else {
            tracing::warn!("a vault that was not finished could not be cleared: {errors:?}");
        }
    }

    /// `remove_dir` only takes empty folders, so nothing someone else put there is lost.
    fn remove_created_dirs(&self) {
        for dir in &self.created_dirs {
            let _ = fs::remove_dir(dir);
        }
    }
}

fn ignore_missing(result: std::io::Result<()>) -> std::io::Result<()> {
    match result {
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
        other => other,
    }
}
