//! Dewey: `ENG.SYN.240.205.COR`: every vault keeps its own saved key (CNTRL-F-312), and
//! one can be forgotten (CNTRL-F-283).

use std::path::Path;

use db_core::key_choice::{
    forget_saved_key, open_secret_store, record_key_choice, recorded_key_choice, saved_key_location,
};
use db_core::{VaultError, VaultManager};
use vault_keys::{Phrase, VaultKeyLocation};

fn create(vault_dir: &Path) -> Phrase {
    let phrase = Phrase::generate();
    let store = open_secret_store(vault_dir, Some(&phrase)).unwrap();
    VaultManager::init_with_phrase(vault_dir, &phrase, &store).unwrap();
    phrase
}

#[test]
fn cntrl_f_283_forgotten_key_is_asked_for_again() {
    let dir = tempfile::tempdir().unwrap();
    let vault_dir = dir.path().join("vault");
    let phrase = create(&vault_dir);
    let id = {
        let vault = VaultManager::init_or_load(&vault_dir).unwrap();
        vault
            .create_object(
                "space-personal-vault",
                db_core::ObjectType::Note,
                "Kept",
                None,
            )
            .unwrap()
            .id
    };

    forget_saved_key(&vault_dir).unwrap();
    assert_eq!(
        saved_key_location(&vault_dir).unwrap().0,
        VaultKeyLocation::NotSaved
    );
    // Twice does no harm.
    forget_saved_key(&vault_dir).unwrap();
    assert!(matches!(
        VaultManager::init_or_load(&vault_dir),
        Err(VaultError::MissingVaultKey)
    ));

    // Entering the key opens the unchanged vault and doesn't save the key again.
    let store = open_secret_store(&vault_dir, Some(&phrase)).unwrap();
    let vault = VaultManager::init_with_phrase(&vault_dir, &phrase, &store).unwrap();
    assert_eq!(vault.get_object(&id).unwrap().unwrap().title(), "Kept");
    drop(vault);
    assert_eq!(
        saved_key_location(&vault_dir).unwrap().0,
        VaultKeyLocation::NotSaved
    );

    // Choosing to save it again works.
    record_key_choice(&vault_dir, &phrase, true).unwrap();
    let store = open_secret_store(&vault_dir, Some(&phrase)).unwrap();
    VaultManager::init_with_phrase(&vault_dir, &phrase, &store).unwrap();
    VaultManager::init_or_load(&vault_dir).unwrap();
}

#[test]
fn cntrl_f_283_no_vault_means_nothing_is_removed() {
    let dir = tempfile::tempdir().unwrap();
    assert!(forget_saved_key(&dir.path().join("vault")).is_err());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    assert_eq!(
        recorded_key_choice(&dir.path().join("vault"), "none").unwrap(),
        None
    );
}
