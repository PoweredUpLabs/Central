//! Whether this device keeps the vault key (CNTRL-F-167, `ENG.SYN.240.205.COR`).
//!
//! The choice is made when a vault is created and recorded in the host state folder,
//! never in the vault or in sync. It is kept per account, so it still applies after a
//! move. With saving off, the key lives in memory while the vault is open and has to be
//! entered again at the next start. A vault with no recorded choice saves its key.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use vault_keys::{
    default_host_state_dir, derive_account, forget_vault_key, old_host_state_dir,
    vault_key_location, PartitionedSecretStore, Phrase, VaultKeyLocation,
};

use crate::host_state::{make_room_for_new_vault, state_dir};
use crate::vault::{VaultError, VaultManager};
use crate::vault_location::write_atomic;

pub const KEY_CHOICE_FILE: &str = "vault-key-choice.json";

#[derive(Default, Serialize, Deserialize)]
struct KeyChoices {
    version: u32,
    /// Account public key to "save the key on this device".
    save_key: BTreeMap<String, bool>,
}

pub(crate) fn key_choice_file(vault_dir: &Path) -> PathBuf {
    default_host_state_dir(vault_dir).join(KEY_CHOICE_FILE)
}

/// An unreadable record is an error, not "no choice": guessing could save a key the owner
/// asked us not to save.
fn read_choices(vault_dir: &Path) -> Result<KeyChoices, VaultError> {
    match fs::read(state_dir(vault_dir)?.join(KEY_CHOICE_FILE)) {
        Ok(raw) => Ok(serde_json::from_slice(&raw)?),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(KeyChoices::default()),
        Err(err) => Err(err.into()),
    }
}

/// The choice recorded on this device, or `None` when it was never asked.
pub fn recorded_key_choice(vault_dir: &Path, account: &str) -> Result<Option<bool>, VaultError> {
    Ok(read_choices(vault_dir)?.save_key.get(account).copied())
}

/// Records the choice. Call before the vault is created, so no step can save the key first.
pub fn record_key_choice(vault_dir: &Path, phrase: &Phrase, save: bool) -> Result<(), VaultError> {
    let mut choices = read_choices(vault_dir)?;
    choices.version = 1;
    choices.save_key.insert(account_of(phrase), save);
    write_choices(vault_dir, &choices)
}

fn write_choices(vault_dir: &Path, choices: &KeyChoices) -> Result<(), VaultError> {
    write_atomic(
        &key_choice_file(vault_dir),
        &serde_json::to_vec_pretty(choices)?,
    )
}

pub(crate) fn account_of(phrase: &Phrase) -> String {
    hex::encode(derive_account(phrase).signing.verifying_key().to_bytes())
}

/// Account that owns the vault in `vault_dir`, read without its key. `None` when there is
/// no vault, or it is too old to say.
pub(crate) fn vault_account(vault_dir: &Path) -> Option<String> {
    crate::store::at_rest::account_without_key(vault_dir)
}

/// Refuses to create a vault with a new key where another vault already is.
pub fn check_no_other_vault(vault_dir: &Path, phrase: &Phrase) -> Result<(), VaultError> {
    if vault_dir.join("vault.sqlite").exists()
        && vault_account(vault_dir) != Some(account_of(phrase))
    {
        return Err(VaultError::UnsafeVaultFolder(
            "There is already a vault here. Open it with its key.".into(),
        ));
    }
    Ok(())
}

/// Opens this device's secrets for a vault. With key saving off, the vault key slot is
/// memory only: neither the OS key store nor the key file is opened or created.
pub fn open_secret_store(
    vault_dir: &Path,
    phrase: Option<&Phrase>,
) -> Result<PartitionedSecretStore, VaultError> {
    if phrase.is_some() {
        make_room_for_new_vault(vault_dir, phrase)?;
    }
    let state = state_dir(vault_dir)?;
    // The vault here decides, not the key being tried: a wrong key must not open a key slot.
    let account = vault_account(vault_dir).or_else(|| phrase.map(account_of));
    let save = match &account {
        Some(account) => recorded_key_choice(vault_dir, account)?.unwrap_or(true),
        None => true,
    };
    if save {
        PartitionedSecretStore::open(vault_dir, &state)
    } else {
        PartitionedSecretStore::open_without_saving_key(vault_dir, &state)
    }
    .map(|store| store.for_account(account))
    .map_err(|err| VaultError::InvalidInput(err.to_string()))
}

/// Where the key of the vault in `vault_dir` is saved, and the name of its entry. Never
/// returns the key.
pub fn saved_key_location(vault_dir: &Path) -> Result<(VaultKeyLocation, String), VaultError> {
    vault_key_location(&state_dir(vault_dir)?, vault_account(vault_dir).as_deref())
        .map_err(|err| VaultError::InvalidInput(err.to_string()))
}

/// Forgets the saved key of the vault in `vault_dir` on this device (CNTRL-F-283). The
/// vault is not changed. The device then stops saving this key, so entering it again
/// doesn't bring back a copy the owner removed. An error means a copy may be left, and the
/// person must be told.
pub fn forget_saved_key(vault_dir: &Path) -> Result<(), VaultError> {
    let account = vault_account(vault_dir).ok_or_else(|| {
        VaultError::InvalidInput(
            "Central can't tell which saved key belongs to this vault, so none was removed.".into(),
        )
    })?;
    // First, so nothing saves the key again while it is being removed.
    let mut choices = read_choices(vault_dir)?;
    choices.version = 1;
    choices.save_key.insert(account.clone(), false);
    write_choices(vault_dir, &choices)?;
    // The folder older versions used may still have this key too.
    let states = [Some(state_dir(vault_dir)?), old_host_state_dir(vault_dir)];
    let mut result = Ok(());
    for state in states.iter().flatten() {
        result = result.and(forget_vault_key(vault_dir, state, &account));
    }
    result.map_err(|err| {
        VaultError::InvalidInput(format!("Your saved key may still be on this device: {err}"))
    })
}

impl VaultManager {
    /// False when the owner chose not to keep the key on this device.
    pub fn vault_key_saved(&self) -> bool {
        self.crypto().is_none_or(|c| c.session_phrase.is_none())
    }

    /// The key held in memory: because it isn't saved, or because it is kept only under a
    /// PIN or password.
    pub(crate) fn session_phrase(&self) -> Option<&Phrase> {
        self.crypto()
            .and_then(|c| c.session_phrase.as_ref().or_else(|| c.held_phrase.get()))
    }

    /// Keeps the key in memory for this run, once it is kept only under a PIN or password.
    pub fn hold_key_in_memory(&self, words: &str) -> Result<(), VaultError> {
        let phrase = Phrase::parse(words).map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        if let Some(crypto) = self.crypto() {
            let _ = crypto.held_phrase.set(phrase);
        }
        Ok(())
    }

    /// Opens `vault_dir` as the same account as an open vault, whose key may be only in
    /// memory.
    pub(crate) fn open_as(vault_dir: &Path, session: Option<&Phrase>) -> Result<Self, VaultError> {
        match session {
            Some(phrase) => {
                let store = open_secret_store(vault_dir, Some(phrase))?;
                if store.vault_key_is_protected().unwrap_or(false) {
                    return Self::open_protected(vault_dir, phrase, &store);
                }
                Self::init_with_phrase(vault_dir, phrase, &store)
            }
            None => Self::init_or_load(vault_dir),
        }
    }
}
