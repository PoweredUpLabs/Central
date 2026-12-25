//! Dewey: `SHL.SET.240.202.DSK`: a move with `CENTRAL_STATE_DIR` set, where both folders
//! share one key folder. Alone in its file because the variable is process-wide.

use db_core::vault_location::{move_vault, saved_vault_dir};
use db_core::VaultManager;

#[test]
fn shl_set_240_202_move_with_shared_state_dir() {
    let root = tempfile::tempdir().unwrap();
    std::env::set_var("CENTRAL_VAULT_KEY_FILE_ONLY", "1");
    std::env::set_var("CENTRAL_STATE_DIR", root.path().join("keys"));
    let default_dir = root.path().join("vault");
    let folder = root.path().join("moved");
    let vault = VaultManager::init_or_load(&default_dir).unwrap();
    let words = vault.recovery_phrase_words().unwrap();
    let moved = move_vault(&vault, &folder, &default_dir).unwrap();
    assert_eq!(moved.recovery_phrase_words().unwrap(), words);
    assert_eq!(
        moved.crypto().unwrap().device_public_hex(),
        vault.crypto().unwrap().device_public_hex()
    );
    assert_eq!(saved_vault_dir(&default_dir).unwrap(), folder);
}
