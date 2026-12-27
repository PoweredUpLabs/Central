//! CNTRL-B-020: a new vault opens when only an old `{vault}.secrets` file is left.

use std::fs;
use std::path::Path;

use db_core::key_choice::open_secret_store;
use db_core::store::account::{DEVICE_CERT_NAME, DEVICE_SECRET_NAME, LOCAL_SECRETS_PASSPHRASE};
use db_core::vault_creation::{create_vault, CreateStep, NewVault};
use db_core::{VaultError, VaultManager};
use vault_keys::{
    default_host_state_dir, legacy_sibling_secrets_path, Phrase, SealedFileStore, SecretStore,
};

fn make(dir: &Path, phrase: &Phrase) -> Result<(), VaultError> {
    let new = NewVault {
        vault_dir: dir,
        default_dir: None,
        phrase,
        save_key: true,
    };
    create_vault(&new, |_| Ok(()), &|_| Ok(())).map(drop)
}

fn legacy_aside(dir: &Path, n: u32) -> std::path::PathBuf {
    let mut name = dir.as_os_str().to_os_string();
    name.push(format!(".secrets.old-{n}"));
    std::path::PathBuf::from(name)
}

/// Deletes a vault folder but leaves a legacy `{vault}.secrets` file, as older Central did.
fn leave_legacy_secrets_only(dir: &Path, phrase: &Phrase) -> Vec<u8> {
    make(dir, phrase).unwrap();
    let store = open_secret_store(dir, None).unwrap();
    let legacy = legacy_sibling_secrets_path(dir);
    let legacy_store = SealedFileStore::open(&legacy, LOCAL_SECRETS_PASSPHRASE).unwrap();
    for name in [DEVICE_SECRET_NAME, DEVICE_CERT_NAME] {
        if let Some(bytes) = store.get(name).unwrap() {
            legacy_store.put(name, &bytes).unwrap();
        }
    }
    let bytes = fs::read(&legacy).unwrap();
    fs::remove_dir_all(dir).unwrap();
    let _ = fs::remove_dir_all(default_host_state_dir(dir));
    assert!(legacy.is_file(), "legacy secrets stay beside the folder");
    bytes
}

#[test]
fn cntrl_b_020_new_vault_where_only_legacy_secrets_remain() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("Central");
    let legacy = legacy_sibling_secrets_path(&dir);
    let legacy_bytes = leave_legacy_secrets_only(&dir, &Phrase::generate());

    make(&dir, &Phrase::generate()).expect("second vault in the same place");
    assert!(!legacy.exists());
    assert_eq!(fs::read(legacy_aside(&dir, 1)).unwrap(), legacy_bytes);
    VaultManager::init_or_load(&dir).expect("opens on first start");
}

#[test]
fn cntrl_b_020_first_start_where_only_legacy_secrets_remain() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("Central");
    let legacy_bytes = leave_legacy_secrets_only(&dir, &Phrase::generate());

    drop(VaultManager::init_or_load(&dir).expect("second vault in the same place"));
    assert_eq!(fs::read(legacy_aside(&dir, 1)).unwrap(), legacy_bytes);
    VaultManager::init_or_load(&dir).expect("opens on its own");
}

#[test]
fn cntrl_b_020_a_failure_puts_the_legacy_file_back() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("Central");
    let legacy = legacy_sibling_secrets_path(&dir);
    let before = leave_legacy_secrets_only(&dir, &Phrase::generate());
    let phrase = Phrase::generate();
    for stop in CreateStep::ALL {
        let new = NewVault {
            vault_dir: &dir,
            default_dir: None,
            phrase: &phrase,
            save_key: true,
        };
        let at = |step| match step == stop {
            true => Err(VaultError::InvalidInput("stopped by the test".into())),
            false => Ok(()),
        };
        assert!(create_vault(&new, |_| Ok(()), &at).is_err());
        assert_eq!(fs::read(&legacy).unwrap(), before);
        assert!(!legacy_aside(&dir, 1).exists());
        assert!(
            !dir.exists() || !dir.join("vault.sqlite").exists(),
            "{stop:?}"
        );
    }
    make(&dir, &phrase).unwrap();
}

#[test]
fn cntrl_b_020_living_vault_keeps_legacy_secrets() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("Central");
    make(&dir, &Phrase::generate()).unwrap();
    let legacy = legacy_sibling_secrets_path(&dir);
    let store = open_secret_store(&dir, None).unwrap();
    let legacy_store = SealedFileStore::open(&legacy, LOCAL_SECRETS_PASSPHRASE).unwrap();
    for name in [DEVICE_SECRET_NAME, DEVICE_CERT_NAME] {
        if let Some(bytes) = store.get(name).unwrap() {
            legacy_store.put(name, &bytes).unwrap();
        }
    }
    let before = fs::read(&legacy).unwrap();
    VaultManager::init_or_load(&dir).unwrap();
    assert_eq!(fs::read(&legacy).unwrap(), before);
    assert!(!legacy_aside(&dir, 1).exists());
}
