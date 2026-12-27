//! The host state folder of a vault: device keys, app lock, key choice and saved location.
//! It sits outside the vault folder, so it can outlast the vault.

use std::fs;
use std::path::{Path, PathBuf};

use vault_keys::{
    custom_state_dir, default_host_state_dir, derive_account, host_device_secrets_path,
    legacy_sibling_secrets_path, old_host_state_dir, verify_device, MemoryStore,
    PartitionedSecretStore, Phrase, SecretStore,
};

use crate::store::account::{decode_device_cert, DEVICE_CERT_NAME};
use crate::store::crash::map_io;
use crate::store::lock::VaultLock;
use crate::vault::VaultError;
use crate::vault_creation::is_unfinished_vault;
use crate::vault_location::{copy_file, is_unfinished_copy};

/// The state folder of the vault in `vault_dir`. Everything that reads it starts here.
///
/// Older versions dropped the part of a folder name after its last dot, so `Home 1.a` and
/// `Home 1.b` shared one state folder (CNTRL-B-019). A vault from then gets its own copy the
/// first time; the old folder stays, as another vault may use it.
pub fn state_dir(vault_dir: &Path) -> Result<PathBuf, VaultError> {
    let state = default_host_state_dir(vault_dir);
    if let Some(old) = old_host_state_dir(vault_dir) {
        let has_vault = vault_dir.join("vault.sqlite").is_file()
            && !is_unfinished_vault(vault_dir)
            && !is_unfinished_copy(vault_dir);
        if has_vault && !state.exists() && old.is_dir() {
            copy_state(&old, &state)?;
        }
    }
    Ok(state)
}

/// All or nothing: the copy gets its real name only when it is complete.
fn copy_state(old: &Path, state: &Path) -> Result<(), VaultError> {
    let mut tmp = state.as_os_str().to_os_string();
    tmp.push(format!(".tmp-{}", uuid::Uuid::new_v4()));
    let tmp = PathBuf::from(tmp);
    let copied = copy_files(old, &tmp).and_then(|()| fs::rename(&tmp, state).map_err(map_io));
    if copied.is_err() {
        let _ = fs::remove_dir_all(&tmp);
        // Another Central may have made the same copy at the same moment.
        if state.is_dir() {
            return Ok(());
        }
    }
    copied
}

fn copy_files(from: &Path, to: &Path) -> Result<(), VaultError> {
    fs::create_dir(to).map_err(map_io)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            copy_file(&entry.path(), &to.join(entry.file_name()))?;
        }
    }
    Ok(())
}

/// Before a vault is made in `vault_dir`: when a legacy `{vault}.secrets` file is still
/// beside the folder, renames it so its keys are not copied in again (CNTRL-B-020). Never
/// deleted; it may hold the only copy of an old vault key.
///
/// Returns the new path when something was set aside.
pub(crate) fn set_aside_legacy_sibling_secrets(
    vault_dir: &Path,
    phrase: Option<&Phrase>,
) -> Result<Option<PathBuf>, VaultError> {
    let legacy = legacy_sibling_secrets_path(vault_dir);
    let no_vault = !vault_dir.join("vault.sqlite").exists();
    if !no_vault
        || !legacy.is_file()
        || custom_state_dir().is_some()
        || legacy_secrets_match(vault_dir, phrase)?
    {
        return Ok(None);
    }
    fs::create_dir_all(vault_dir)?;
    let _lock = VaultLock::acquire(vault_dir)?;
    if vault_dir.join("vault.sqlite").exists() {
        return Ok(None);
    }
    let aside = (1u32..)
        .map(|n| {
            let mut name = vault_dir.as_os_str().to_os_string();
            name.push(format!(".secrets.old-{n}"));
            PathBuf::from(name)
        })
        .find(|path| !path.exists())
        .ok_or_else(|| VaultError::InvalidInput("no free name for the old secrets file".into()))?;
    fs::rename(&legacy, &aside)?;
    Ok(Some(aside))
}

/// Before a vault is made in `vault_dir`: when the device keys there belong to another
/// account, renames their file so the new vault starts with none (CNTRL-B-018). It is never
/// deleted: that vault may live on in another folder, and only this file may have its space
/// keys. `phrase` is the key of the new vault; `None` means a new key will be made.
///
/// Returns the new name when something was set aside.
pub(crate) fn set_aside_other_keys(
    vault_dir: &Path,
    phrase: Option<&Phrase>,
) -> Result<Option<PathBuf>, VaultError> {
    let state = default_host_state_dir(vault_dir);
    let file = host_device_secrets_path(&state);
    let no_vault = || !vault_dir.join("vault.sqlite").exists();
    if !no_vault()
        || !file.is_file()
        // Chosen by hand, so a living vault may share it.
        || custom_state_dir().is_some()
        || !belongs_to_other(vault_dir, &state, phrase)?
    {
        return Ok(None);
    }
    // No other Central may be making a vault here at the same moment.
    fs::create_dir_all(vault_dir)?;
    let _lock = VaultLock::acquire(vault_dir)?;
    if !no_vault() {
        return Ok(None);
    }
    // A vault beside this one may still use this folder under the old naming.
    if let Some(parent) = vault_dir.parent().filter(|p| p.is_dir()) {
        for entry in fs::read_dir(parent)? {
            let beside = entry?.path();
            if old_host_state_dir(&beside).as_ref() == Some(&state) {
                state_dir(&beside)?;
            }
        }
    }
    let aside = (1u32..)
        .map(|n| state.join(format!("device.secrets.old-{n}")))
        .find(|path| !path.exists())
        .ok_or_else(|| VaultError::InvalidInput("no free name for the old device keys".into()))?;
    fs::rename(&file, &aside)?;
    Ok(Some(aside))
}

/// Same, for callers that open or make a vault: a folder that will be refused stays as it is.
pub(crate) fn make_room_for_new_vault(
    vault_dir: &Path,
    phrase: Option<&Phrase>,
) -> Result<(), VaultError> {
    if !is_unfinished_vault(vault_dir) && !is_unfinished_copy(vault_dir) {
        set_aside_legacy_sibling_secrets(vault_dir, phrase)?;
        set_aside_other_keys(vault_dir, phrase)?;
    }
    Ok(())
}

/// Whether the device certificate in `state` is another account's. Without one there is
/// nothing a new vault would trip over.
fn legacy_secrets_match(vault_dir: &Path, phrase: Option<&Phrase>) -> Result<bool, VaultError> {
    let Some(phrase) = phrase else {
        return Ok(false);
    };
    let legacy = legacy_sibling_secrets_path(vault_dir);
    if !legacy.is_file() {
        return Ok(false);
    }
    let legacy_store =
        vault_keys::SealedFileStore::open(&legacy, crate::store::account::LOCAL_SECRETS_PASSPHRASE)
            .map_err(|err| VaultError::InvalidInput(err.to_string()))?;
    let Some(cert) = legacy_store
        .get(DEVICE_CERT_NAME)
        .map_err(|err| VaultError::InvalidInput(err.to_string()))?
    else {
        return Ok(false);
    };
    let account = derive_account(phrase).signing.verifying_key();
    Ok(decode_device_cert(&cert).is_ok_and(|cert| verify_device(&account, &cert).is_ok()))
}

fn belongs_to_other(
    vault_dir: &Path,
    state: &Path,
    phrase: Option<&Phrase>,
) -> Result<bool, VaultError> {
    let store =
        PartitionedSecretStore::open_with_vault_key(vault_dir, state, Box::new(MemoryStore::new()))
            .map_err(|err| VaultError::InvalidInput(err.to_string()))?;
    let cert = store
        .get(DEVICE_CERT_NAME)
        .map_err(|err| VaultError::InvalidInput(err.to_string()))?;
    let Some(cert) = cert else {
        return Ok(false);
    };
    let own = phrase.is_some_and(|phrase| {
        let account = derive_account(phrase).signing.verifying_key();
        decode_device_cert(&cert).is_ok_and(|cert| verify_device(&account, &cert).is_ok())
    });
    Ok(!own)
}
