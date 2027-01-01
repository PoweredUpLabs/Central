//! CNTRL-B-018: a new vault opens where another one was, and beside one with a similar name.

use std::fs;
use std::path::{Path, PathBuf};

use db_core::key_choice::{forget_saved_key, open_secret_store};
use db_core::vault_creation::{create_vault, CreateStep, NewVault};
use db_core::vault_location::{save_vault_dir, saved_vault_dir};
use db_core::{ObjectType, QueryCapability, VaultError, VaultManager};
use vault_keys::{default_host_state_dir, Phrase, SecretStore};

fn make(dir: &Path, phrase: &Phrase) -> Result<(), VaultError> {
    let new = NewVault {
        vault_dir: dir,
        default_dir: None,
        phrase,
        save_key: true,
    };
    let fill = |vault: &VaultManager| {
        vault
            .create_object("space-personal-vault", ObjectType::Note, "Seed", None)
            .map(|_| ())
    };
    create_vault(&new, fill, &|_| Ok(())).map(drop)
}

#[test]
fn cntrl_b_018_new_vault_where_a_deleted_one_was() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("Central");
    make(&dir, &Phrase::generate()).expect("first vault");
    fs::remove_dir_all(&dir).unwrap();
    make(&dir, &Phrase::generate()).expect("second vault in the same place");
    VaultManager::init_or_load(&dir).expect("opens by itself");
}

#[test]
fn cntrl_b_018_first_start_where_a_deleted_vault_was() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("Central");
    drop(VaultManager::init_or_load(&dir).expect("first vault"));
    fs::remove_dir_all(&dir).unwrap();
    drop(VaultManager::init_or_load(&dir).expect("second vault in the same place"));
    VaultManager::init_or_load(&dir).expect("opens by itself");
}

#[test]
fn cntrl_b_018_vaults_whose_names_differ_after_the_last_dot() {
    let root = tempfile::tempdir().unwrap();
    let (a, b) = (root.path().join("Home 1.a"), root.path().join("Home 1.b"));
    make(&a, &Phrase::generate()).expect("first vault");
    make(&b, &Phrase::generate()).expect("vault with a similar name");
    VaultManager::init_or_load(&a).expect("first one still opens");
    VaultManager::init_or_load(&b).expect("second one opens");
}

/// Names and contents of the files in a state folder.
fn files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap())
        .map(|entry| {
            let name = entry.file_name().into_string().unwrap();
            (name, fs::read(entry.path()).unwrap())
        })
        .collect();
    files.sort();
    files
}

/// Without contents in the output: they hold sealed secrets.
#[track_caller]
fn assert_same(now: Vec<(String, Vec<u8>)>, before: &[(String, Vec<u8>)]) {
    let names = |files: &[(String, Vec<u8>)]| files.iter().map(|f| f.0.clone()).collect::<Vec<_>>();
    assert_eq!(names(&now), names(before));
    assert!(now == before, "a file changed");
}

/// Makes a vault and moves its state folder to where older versions kept it.
fn make_old(dir: &Path, phrase: &Phrase) -> PathBuf {
    make(dir, phrase).unwrap();
    assert!(has_seed(&VaultManager::init_or_load(dir).unwrap()));
    let old = dir.with_extension("host-state");
    fs::rename(default_host_state_dir(dir), &old).unwrap();
    old
}

fn has_seed(vault: &VaultManager) -> bool {
    let owner = QueryCapability::owner();
    let notes = vault.query_objects(
        "space-personal-vault",
        Some(&ObjectType::Note),
        &[],
        Some(&owner),
    );
    notes.unwrap().iter().any(|note| note.title() == "Seed")
}

#[test]
fn cntrl_b_018_the_old_keys_are_kept_every_time() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("Central");
    let state = default_host_state_dir(&dir);
    let device = || fs::read(state.join("device.secrets")).unwrap();
    make(&dir, &Phrase::generate()).unwrap();
    let first = device();
    let store = open_secret_store(&dir, None).unwrap();
    store.put("central.app.pin.salt", b"pin").unwrap();
    drop(store);
    let first_with_pin = device();
    assert!(first != first_with_pin);
    fs::remove_dir_all(&dir).unwrap();

    make(&dir, &Phrase::generate()).unwrap();
    let second = device();
    let store = open_secret_store(&dir, None).unwrap();
    assert!(store.get("central.app.pin.salt").unwrap().is_none());
    drop(store);
    fs::remove_dir_all(&dir).unwrap();

    make(&dir, &Phrase::generate()).unwrap();
    assert!(fs::read(state.join("device.secrets.old-1")).unwrap() == first_with_pin);
    assert!(fs::read(state.join("device.secrets.old-2")).unwrap() == second);
}

#[test]
fn cntrl_b_018_the_same_key_sets_nothing_aside() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("Central");
    let state = default_host_state_dir(&dir);
    let phrase = Phrase::generate();
    make(&dir, &phrase).unwrap();
    let before = fs::read(state.join("device.secrets")).unwrap();
    fs::remove_dir_all(&dir).unwrap();
    // As the restore screen does.
    let store = open_secret_store(&dir, Some(&phrase)).unwrap();
    assert!(!state.join("device.secrets.old-1").exists());
    assert!(fs::read(state.join("device.secrets")).unwrap() == before);
    drop(VaultManager::init_with_phrase(&dir, &phrase, &store).unwrap());
    drop(store);

    // Restoring with another key works too, and keeps the first one's file.
    let before = fs::read(state.join("device.secrets")).unwrap();
    fs::remove_dir_all(&dir).unwrap();
    let other = Phrase::generate();
    let store = open_secret_store(&dir, Some(&other)).unwrap();
    drop(VaultManager::init_with_phrase(&dir, &other, &store).unwrap());
    assert!(fs::read(state.join("device.secrets.old-1")).unwrap() == before);
}

#[test]
fn cntrl_b_018_a_wrong_key_changes_nothing_in_a_living_vault() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("Central");
    make(&dir, &Phrase::generate()).unwrap();
    let before = files(&default_host_state_dir(&dir));
    let wrong = Phrase::generate();
    let store = open_secret_store(&dir, Some(&wrong)).unwrap();
    assert!(VaultManager::init_with_phrase(&dir, &wrong, &store).is_err());
    assert_same(files(&default_host_state_dir(&dir)), &before);
}

#[test]
fn cntrl_b_018_a_failure_puts_the_old_keys_back() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("Central");
    make(&dir, &Phrase::generate()).unwrap();
    fs::remove_dir_all(&dir).unwrap();
    let state = default_host_state_dir(&dir);
    let before = files(&state);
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
        assert_same(files(&state), &before);
        assert!(!dir.exists(), "{stop:?}");
    }
    make(&dir, &phrase).unwrap();
}

#[test]
fn cntrl_b_019_an_older_vault_with_a_dot_keeps_working() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("Home 1.a");
    let old = make_old(&dir, &Phrase::generate());
    let before = files(&old);
    for _ in 0..2 {
        assert!(has_seed(&VaultManager::init_or_load(&dir).unwrap()));
        assert_same(files(&old), &before);
    }
    let names: Vec<_> = fs::read_dir(root.path()).unwrap().collect();
    assert_eq!(names.len(), 3, "the vault and two state folders");

    // A new vault with a similar name copies nothing, and both open.
    let other = root.path().join("Home 1.b");
    make(&other, &Phrase::generate()).unwrap();
    assert!(!default_host_state_dir(&other)
        .join("device.secrets.old-1")
        .exists());
    VaultManager::init_or_load(&other).unwrap();
    assert!(has_seed(&VaultManager::init_or_load(&dir).unwrap()));
    assert_same(files(&old), &before);
}

#[test]
fn cntrl_b_019_forgetting_the_key_clears_the_old_folder_too() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("Home 1.a");
    let phrase = Phrase::generate();
    let old = make_old(&dir, &phrase);
    drop(VaultManager::init_or_load(&dir).unwrap());
    forget_saved_key(&dir).unwrap();
    let account = {
        let store = open_secret_store(&dir, Some(&phrase)).unwrap();
        let vault = VaultManager::init_with_phrase(&dir, &phrase, &store).unwrap();
        vault.public_key_hex().to_string()
    };
    for state in [old, default_host_state_dir(&dir)] {
        let found = vault_keys::vault_key_location(&state, Some(&account)).unwrap();
        assert_eq!(found.0, vault_keys::VaultKeyLocation::NotSaved);
    }
}

/// `Home 1` uses the folder that an older version gave to `Home 1.a`.
#[test]
fn cntrl_b_019_a_new_vault_beside_an_older_one_with_a_dot() {
    let root = tempfile::tempdir().unwrap();
    let (dotted, plain) = (root.path().join("Home 1.a"), root.path().join("Home 1"));
    make_old(&dotted, &Phrase::generate());
    make(&plain, &Phrase::generate()).unwrap();
    VaultManager::init_or_load(&plain).unwrap();
    assert!(has_seed(&VaultManager::init_or_load(&dotted).unwrap()));
}

#[test]
fn cntrl_b_019_the_saved_location_is_still_found() {
    let root = tempfile::tempdir().unwrap();
    let (default_dir, folder) = (root.path().join("Main.data"), root.path().join("Moved"));
    make(&folder, &Phrase::generate()).unwrap();
    save_vault_dir(&default_dir, &folder).unwrap();
    let state = default_host_state_dir(&default_dir);
    let old = default_dir.with_extension("host-state");
    fs::rename(&state, &old).unwrap();

    assert_eq!(saved_vault_dir(&default_dir).unwrap(), folder);
    assert!(!state.exists(), "looking changes nothing");
    save_vault_dir(&default_dir, &default_dir).unwrap();
    assert_eq!(saved_vault_dir(&default_dir).unwrap(), default_dir);

    // With an older vault left in the default folder, saving copies its keys first.
    let default_dir = root.path().join("Other.data");
    let old = make_old(&default_dir, &Phrase::generate());
    save_vault_dir(&default_dir, &folder).unwrap();
    assert_eq!(saved_vault_dir(&default_dir).unwrap(), folder);
    assert!(!old.join("vault-location.json").exists());
    assert!(has_seed(&VaultManager::init_or_load(&default_dir).unwrap()));
}
