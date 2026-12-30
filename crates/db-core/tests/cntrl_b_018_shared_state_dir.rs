//! CNTRL-B-018 with `CENTRAL_STATE_DIR` set: a living vault may share that folder, so nothing
//! in it is set aside. Alone in its file because the variable is process-wide.

use std::fs;

use db_core::VaultManager;

#[test]
fn cntrl_b_018_a_shared_state_folder_is_left_alone() {
    let root = tempfile::tempdir().unwrap();
    let state = root.path().join("keys");
    std::env::set_var("CENTRAL_VAULT_KEY_FILE_ONLY", "1");
    std::env::set_var("CENTRAL_STATE_DIR", &state);
    let first = root.path().join("First.a");
    drop(VaultManager::init_or_load(&first).unwrap());
    assert!(VaultManager::init_or_load(root.path().join("Second")).is_err());
    // The file is sealed, and sealing again gives other bytes (a fresh nonce), so what
    // matters is that it is still there, not set aside, and still opens the first vault.
    assert!(state.join("device.secrets").is_file());
    assert!(!state.join("device.secrets.old-1").exists());
    VaultManager::init_or_load(&first).expect("the first vault still opens");
}
