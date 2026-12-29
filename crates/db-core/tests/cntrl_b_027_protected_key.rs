//! CNTRL-B-027: a vault key kept only under a PIN or password opens only with it.

use db_core::key_choice::open_secret_store;
use db_core::vault::VaultError;
use db_core::VaultManager;

#[test]
fn a_protected_key_opens_the_vault_only_with_the_password() {
    let dir = tempfile::tempdir().unwrap();
    let vault_dir = dir.path().join("vault");
    let vault = VaultManager::init_or_load(&vault_dir).unwrap();
    let account = vault.public_key_hex().to_string();
    drop(vault);

    open_secret_store(&vault_dir, None)
        .unwrap()
        .protect_vault_key("correct horse")
        .unwrap();

    // Without the password the vault stays shut and says why.
    assert!(matches!(
        VaultManager::init_or_load(&vault_dir),
        Err(VaultError::KeyLocked)
    ));
    assert!(matches!(
        VaultManager::unlock_with_password(&vault_dir, "wrong"),
        Err(VaultError::WrongPassword)
    ));
    let vault = VaultManager::unlock_with_password(&vault_dir, "correct horse").unwrap();
    assert_eq!(vault.public_key_hex(), account);
    // The unlocked vault still knows its key (for Settings), and counts it as saved.
    let words = vault.recovery_phrase_words().unwrap();
    assert_eq!(words.split_whitespace().count(), 12);
    assert!(vault.vault_key_saved());
    drop(vault);

    // Opening with the password wrote no plain key back.
    assert!(matches!(
        VaultManager::init_or_load(&vault_dir),
        Err(VaultError::KeyLocked)
    ));
}

#[test]
fn entering_the_vault_key_replaces_the_protection() {
    let dir = tempfile::tempdir().unwrap();
    let vault_dir = dir.path().join("vault");
    drop(VaultManager::init_or_load(&vault_dir).unwrap());
    let store = open_secret_store(&vault_dir, None).unwrap();
    let words = vault_keys::reveal_account_phrase(&store).unwrap();
    store.protect_vault_key("correct horse").unwrap();

    // The owner types the 12 words: the key is saved plain again.
    let store = open_secret_store(&vault_dir, Some(&words)).unwrap();
    drop(VaultManager::init_with_phrase(&vault_dir, &words, &store).unwrap());
    assert!(!store.vault_key_is_protected().unwrap());
    drop(VaultManager::init_or_load(&vault_dir).unwrap());
}
