//! Dewey: `ENG.SYN.240.205.COR` — existing vault without a saved vault key.

use std::fs;

use db_core::{VaultError, VaultManager};

#[test]
fn eng_syn_240_205_missing_vault_key_when_sqlite_exists() {
    let dir = tempfile::tempdir().unwrap();
    let vault_dir = dir.path().join("vault");
    fs::create_dir_all(vault_dir.join("automerge")).unwrap();
    fs::write(vault_dir.join("vault.sqlite"), b"sqlite").unwrap();
    match VaultManager::init_or_load(&vault_dir) {
        Err(VaultError::MissingVaultKey) => {}
        Err(_) => panic!("expected MissingVaultKey"),
        Ok(_) => panic!("expected MissingVaultKey error"),
    }
}
