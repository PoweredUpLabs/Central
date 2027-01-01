//! Sign out: save, close the vault and go back to vault entry (CNTRL-F-282).

use db_core::key_choice::forget_saved_key;
use db_core::VaultManager;

use crate::settings::{SettingsError, SettingsState};
use crate::vault_entry::VaultEntry;

/// What the screens show after signing out.
#[derive(Debug)]
pub struct SignedOut {
    /// Starts on "Enter your key".
    pub entry: VaultEntry,
    /// Set when "Forget key on this device" was ticked and the key was not removed. The
    /// person must be told; they are signed out all the same.
    pub forget_key_error: Option<String>,
}

/// Signs out of a vault that stays open in the caller, which then closes or restarts the app
/// (the shell holds its vault for as long as it runs). Saves, marks the vault signed out so
/// the next start asks for the key, and removes the saved key when `forget_key` is set.
/// Returns the key-removal error, if any, which the person must be told about.
pub fn sign_out_in_place(
    vault: &VaultManager,
    forget_key: bool,
) -> Result<Option<String>, SettingsError> {
    vault.checkpoint_wal()?;
    vault.mark_signed_out()?;
    if forget_key {
        Ok(forget_saved_key(vault.data_dir())
            .err()
            .map(|e| e.to_string()))
    } else {
        Ok(None)
    }
}

/// Signs out of the vault in `open` and closes it. The vault opens again only after
/// `RestoreVault` with the right key. The saved key stays on the device unless `forget_key`
/// is set; then it is removed, and not saved again when the key is next entered.
///
/// `save_work` writes what only the screens still hold, such as text being typed. If saving
/// or signing out fails, the vault stays open in `open` and nothing has changed.
pub fn sign_out(
    open: &mut Option<VaultManager>,
    state: &mut SettingsState,
    save_work: impl FnOnce(&VaultManager) -> Result<(), SettingsError>,
    forget_key: bool,
) -> Result<SignedOut, SettingsError> {
    let vault = open
        .as_ref()
        .ok_or_else(|| SettingsError::Message("vault not open".into()))?;
    save_work(vault)?;
    vault.checkpoint_wal()?;
    vault.mark_signed_out()?;
    let vault_dir = vault.data_dir().to_path_buf();
    *open = None;

    // A fresh state, so no name, profile or shown key stays behind.
    let default_data_dir = state.default_data_dir.take();
    *state = SettingsState::new(&vault_dir);
    state.default_data_dir = default_data_dir;
    let forgotten = if forget_key {
        forget_saved_key(&vault_dir)
    } else {
        Ok(())
    };
    Ok(SignedOut {
        entry: VaultEntry::locked_vault(),
        forget_key_error: forgotten.err().map(|err| err.to_string()),
    })
}

#[cfg(test)]
mod in_place_tests {
    use super::*;

    #[test]
    fn signing_out_in_place_marks_the_vault_and_keeps_the_key_by_default() {
        let dir = tempfile::tempdir().expect("temp dir");
        let vault = VaultManager::init_or_load(dir.path()).expect("vault");
        let account = vault.public_key_hex().to_string();
        let err = sign_out_in_place(&vault, false).expect("sign out");
        assert!(err.is_none());
        assert!(db_core::signed_out::is_signed_out(dir.path(), &account).expect("read"));
        // Opening again now asks for the key.
        drop(vault);
        assert!(VaultManager::init_or_load(dir.path()).is_err());
    }
}
