#![allow(dead_code)] // Each test program uses only some of these.
//! Copying a test vault's saved key along with the vault (`CNTRL-B-009`).

use std::path::Path;

use db_core::VaultManager;

/// Gives the vault in `to` the saved key of the vault in `from`, as if its owner had
/// entered the key there. Each test vault keeps its key in its own folder.
pub fn share_saved_key(from: &Path, to: &Path) {
    let file = |vault: &Path| vault_keys::default_host_state_dir(vault).join("vault-key.secrets");
    let target = file(to);
    std::fs::create_dir_all(target.parent().expect("state folder")).expect("state folder");
    std::fs::copy(file(from), target).expect("copy saved key");
}

/// Opens a new, empty vault in `to` for the owner of `from`, by entering the key there. A
/// key that is only saved on the device is never used for a new vault (`CNTRL-F-312`).
pub fn open_second_device(from: &VaultManager, to: &Path) -> VaultManager {
    use db_core::key_choice::open_secret_store;
    let saved = open_secret_store(from.data_dir(), None).expect("key store");
    let phrase = vault_keys::reveal_account_phrase(&saved).expect("saved key");
    let store = open_secret_store(to, Some(&phrase)).expect("key store");
    let vault = VaultManager::init_with_phrase(to, &phrase, &store).expect("second device");
    assert_eq!(vault.public_key_hex(), from.public_key_hex());
    vault
}
