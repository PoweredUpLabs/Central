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
