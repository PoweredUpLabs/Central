//! Vault setup answers and vault folder intents (CNTRL-F-167).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Once;

use db_core::signed_out::{is_signed_out, SIGNED_OUT_FILE};
use db_core::VaultManager;
use ui_bridge::vault_entry::Step;
use ui_bridge::{
    apply_settings_intent, refresh_from_vault, sign_out, NetworkMode, SettingsError,
    SettingsIntent, SettingsState, NEUTRAL_VAULT_NAME,
};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\npicture";

/// Keeps the vault key in a file in the temp folder, never in the real credential store.
fn temp_home() -> (tempfile::TempDir, PathBuf) {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| std::env::set_var("CENTRAL_VAULT_KEY_FILE_ONLY", "1"));
    let root = tempfile::tempdir().unwrap();
    let default_dir = root.path().join("home").join("vault");
    (root, default_dir)
}

fn setup(state: &mut SettingsState, intent: SettingsIntent) -> Result<(), String> {
    apply_settings_intent(None, state, &intent)
        .map(|vault| assert!(vault.is_none()))
        .map_err(|err| err.to_string())
}

fn run(
    vault: &VaultManager,
    state: &mut SettingsState,
    intent: SettingsIntent,
) -> Result<Option<VaultManager>, String> {
    apply_settings_intent(Some(vault), state, &intent).map_err(|err| err.to_string())
}

fn create(state: &mut SettingsState) -> VaultManager {
    setup(state, SettingsIntent::CreateVault { phrase_ack: false }).unwrap();
    apply_settings_intent(
        None,
        state,
        &SettingsIntent::CreateVault { phrase_ack: true },
    )
    .unwrap()
    .expect("vault")
}

fn name(name: &str) -> SettingsIntent {
    SettingsIntent::SetVaultName { name: name.into() }
}

fn reopen(default_dir: &Path) -> (VaultManager, SettingsState) {
    let mut state = SettingsState::at_saved_location(default_dir).unwrap();
    let vault = VaultManager::init_or_load(&state.data_dir).unwrap();
    refresh_from_vault(&vault, &mut state).unwrap();
    (vault, state)
}

#[test]
fn cntrl_f_167_setup_answers_are_saved_at_creation() {
    let (root, default_dir) = temp_home();
    let folder = root.path().join("chosen");
    let picture = root.path().join("me.png");
    fs::write(&picture, PNG).unwrap();

    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
    setup(&mut state, name("  Field notes ")).unwrap();
    setup(
        &mut state,
        SettingsIntent::ChooseVaultFolder {
            path: folder.clone(),
        },
    )
    .unwrap();
    setup(
        &mut state,
        SettingsIntent::SetDisplayName { name: "Ada".into() },
    )
    .unwrap();
    setup(
        &mut state,
        SettingsIntent::SetProfilePicture { path: picture },
    )
    .unwrap();
    for confirmed in [false, true] {
        setup(&mut state, SettingsIntent::SetLocalOnly { confirmed }).unwrap();
    }
    assert!(!folder.exists() && !default_dir.exists());

    let vault = create(&mut state);
    assert_eq!(vault.data_dir(), folder);
    assert!(!default_dir.exists());
    assert_eq!(state.vault_name, "Field notes");
    drop(vault);

    // After a restart nothing about the vault shows until it is open.
    let locked = SettingsState::at_saved_location(&default_dir).unwrap();
    assert_eq!(locked.vault_name, "");
    assert!(locked.vault_ready);
    let (vault, state) = reopen(&default_dir);
    assert_eq!(vault.data_dir(), folder);
    assert_eq!(state.vault_name, "Field notes");
    assert_eq!(state.display_name, "Ada");
    assert_eq!(state.network_mode, NetworkMode::LocalOnly);
    assert!(state.profile_picture.is_some());
    assert_eq!(vault.owner_picture_bytes().unwrap().unwrap(), PNG);
}

#[test]
fn cntrl_f_167_names_can_change_and_bad_ones_are_refused() {
    let (_root, default_dir) = temp_home();
    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
    let vault = create(&mut state);
    assert_eq!(vault.data_dir(), default_dir);
    assert_eq!(state.vault_name, "");

    run(&vault, &mut state, name("One")).unwrap();
    run(&vault, &mut state, name("Two")).unwrap();
    for bad in ["  ", "a\nb", "x".repeat(101).as_str()] {
        assert!(run(&vault, &mut state, name(bad)).is_err());
        let bad = SettingsIntent::SetDisplayName { name: bad.into() };
        assert!(run(&vault, &mut state, bad).is_err());
    }
    // The vault's name is its own: the Personal Space keeps its name.
    assert_eq!(vault.list_spaces().unwrap()[0].name, "Personal Space");
    drop(vault);
    assert_eq!(reopen(&default_dir).1.vault_name, "Two");
}

/// Dewey: `SHL.SET.220.204.DSK`
#[test]
fn shl_set_220_204_profile_name_and_picture_survive_restart() {
    let (root, default_dir) = temp_home();
    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
    let vault = create(&mut state);
    let picture = |file: &str, bytes: &[u8]| {
        let path = root.path().join(file);
        fs::write(&path, bytes).unwrap();
        SettingsIntent::SetProfilePicture { path }
    };

    // A picture alone doesn't make up a name.
    run(&vault, &mut state, picture("a.png", PNG)).unwrap();
    assert_eq!(vault.owner_profile().unwrap().display_name, "");
    let ada = SettingsIntent::SetDisplayName { name: "Ada".into() };
    run(&vault, &mut state, ada).unwrap();
    assert!(run(&vault, &mut state, picture("b.png", b"not a picture")).is_err());
    let mut huge = PNG.to_vec();
    huge.resize(5 * 1024 * 1024 + 1, 0);
    assert!(run(&vault, &mut state, picture("c.png", &huge)).is_err());
    drop(vault);

    let (vault, mut state) = reopen(&default_dir);
    assert_eq!(state.display_name, "Ada");
    assert_eq!(vault.owner_picture_bytes().unwrap().unwrap(), PNG);
    run(&vault, &mut state, SettingsIntent::ClearProfilePicture).unwrap();
    drop(vault);
    let (vault, state) = reopen(&default_dir);
    assert_eq!(state.profile_picture, None);
    assert_eq!(vault.owner_picture_bytes().unwrap(), None);
    assert_eq!(state.display_name, "Ada");
}

/// Dewey: `SHL.SET.240.203.DSK`
#[test]
fn shl_set_240_203_local_only_needs_confirmation_and_is_saved() {
    let (_root, default_dir) = temp_home();
    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
    let vault = create(&mut state);
    let ask = |confirmed| SettingsIntent::SetLocalOnly { confirmed };

    run(&vault, &mut state, ask(false)).unwrap();
    assert!(state.local_only_confirm_pending);
    assert_eq!(state.network_mode, NetworkMode::DefaultRelay);
    run(&vault, &mut state, SettingsIntent::CancelLocalOnly).unwrap();
    // After a cancel, one "yes" only asks again.
    run(&vault, &mut state, ask(true)).unwrap();
    assert_eq!(state.network_mode, NetworkMode::DefaultRelay);
    run(&vault, &mut state, ask(true)).unwrap();
    assert_eq!(state.network_mode, NetworkMode::LocalOnly);
    assert!(!state.local_only_enforced());
    drop(vault);
    assert_eq!(reopen(&default_dir).1.network_mode, NetworkMode::LocalOnly);
}

/// Dewey: `SHL.SET.240.202.DSK`
/// Reopens a vault whose saved key is kept under its PIN or password, as launch does.
fn open_locked(dir: &Path, secret: &str) -> VaultManager {
    assert!(matches!(
        VaultManager::init_or_load(dir),
        Err(db_core::VaultError::KeyLocked)
    ));
    VaultManager::unlock_with_password(dir, secret).unwrap()
}

#[test]
fn shl_set_240_202_move_intent_switches_vault_and_keeps_pin() {
    let (root, default_dir) = temp_home();
    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
    let vault = create(&mut state);
    let pin = SettingsIntent::SetPin { pin: "2468".into() };
    run(&vault, &mut state, pin).unwrap();
    let to = |folder: &str| SettingsIntent::MoveVaultFolder {
        path: root.path().join(folder),
    };

    assert!(run(&vault, &mut state, to("home/vault/inner")).is_err());
    assert_eq!(state.data_dir, default_dir);
    let moved = run(&vault, &mut state, to("moved")).unwrap().unwrap();
    assert_eq!(state.data_dir, moved.data_dir());
    assert!(!state.pin_locked);
    drop((vault, moved));

    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
    let vault = open_locked(&state.data_dir, "2468");
    refresh_from_vault(&vault, &mut state).unwrap();
    assert_eq!(vault.data_dir(), root.path().join("moved"));
    assert!(state.pin_set && state.pin_locked);
    let unlock = |pin: &str| SettingsIntent::Unlock { pin: pin.into() };
    assert!(run(&vault, &mut state, unlock("1111")).is_err());
    run(&vault, &mut state, unlock("2468")).unwrap();

    // Without a known default folder the move can't be remembered, so it is refused.
    let mut unwired = SettingsState::new(vault.data_dir());
    assert!(run(&vault, &mut unwired, to("nowhere")).is_err());
    assert!(!root.path().join("nowhere").exists());
}

/// Every file under `root`, by name and contents.
fn all_files(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            out.extend(all_files(&path));
        } else {
            // The lock file of an open vault can't be read on Windows; it is empty.
            let bytes = fs::read(&path).unwrap_or_default();
            out.push((path, bytes));
        }
    }
    out
}

/// No plain key text anywhere, and none of the files that could hold it sealed.
fn assert_key_not_on_disk(root: &Path, words: &str) {
    let needles: Vec<String> = {
        let words: Vec<&str> = words.split_whitespace().collect();
        words.windows(3).map(|part| part.join(" ")).collect()
    };
    for (path, bytes) in all_files(root) {
        let name = path.file_name().unwrap().to_str().unwrap().to_string();
        assert_ne!(name, "vault-key.secrets", "{}", path.display());
        assert!(!name.ends_with(".secrets") || name == "device.secrets");
        for needle in &needles {
            let found = bytes.windows(needle.len()).any(|w| w == needle.as_bytes());
            assert!(!found, "key text in {}", path.display());
        }
    }
    // The one sealed store there is holds other secrets, not the key.
    for (path, _) in all_files(root) {
        if path.ends_with("device.secrets") {
            let store = vault_keys::SealedFileStore::open(&path, "central-host-device-v1").unwrap();
            let key = vault_keys::SecretStore::get(&store, vault_keys::ACCOUNT_PHRASE_SECRET_NAME);
            assert_eq!(key.unwrap(), None);
        }
    }
}

fn create_with_key(state: &mut SettingsState, save: Option<bool>) -> (VaultManager, String) {
    if let Some(save) = save {
        setup(state, SettingsIntent::SetSaveKey { save }).unwrap();
    }
    setup(state, SettingsIntent::CreateVault { phrase_ack: false }).unwrap();
    let words = state.pending_phrase.clone().unwrap();
    (create(state), words)
}

fn enter_key(state: &mut SettingsState, words: &str) -> Result<VaultManager, String> {
    let intent = SettingsIntent::RestoreVault {
        words: words.into(),
    };
    apply_settings_intent(None, state, &intent)
        .map(|vault| vault.expect("vault"))
        .map_err(|err| err.to_string())
}

fn needs_key(vault_dir: &Path) -> bool {
    matches!(
        VaultManager::init_or_load(vault_dir),
        Err(db_core::VaultError::MissingVaultKey)
    )
}

#[test]
fn cntrl_f_167_key_is_saved_when_on_or_unset() {
    for choice in [None, Some(true)] {
        let (_root, default_dir) = temp_home();
        let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
        assert!(state.save_key);
        let (vault, words) = create_with_key(&mut state, choice);
        drop(vault);
        let (vault, state) = reopen(&default_dir);
        assert!(state.save_key);
        assert_eq!(vault.recovery_phrase_words().unwrap(), words);
    }
    // A vault from before the choice existed.
    let (_root, default_dir) = temp_home();
    drop(VaultManager::init_or_load(&default_dir).unwrap());
    assert!(reopen(&default_dir).1.save_key);
}

#[test]
fn cntrl_f_167_unsaved_key_is_asked_for_and_never_written() {
    let (root, default_dir) = temp_home();
    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
    let (vault, words) = create_with_key(&mut state, Some(false));
    assert!(!state.save_key);
    assert!(run(
        &vault,
        &mut state,
        SettingsIntent::SetSaveKey { save: true }
    )
    .is_err());
    vault
        .create_object_with_id(
            "kept",
            "space-personal-vault",
            db_core::ObjectType::Note,
            "Kept",
            None,
        )
        .unwrap();
    // Settings can show the key while the vault is open, and an app lock can be set.
    run(&vault, &mut state, SettingsIntent::RevealPhrase).unwrap();
    assert_eq!(state.phrase_revealed.as_deref(), Some(words.as_str()));
    let pin = SettingsIntent::SetPin { pin: "2468".into() };
    run(&vault, &mut state, pin).unwrap();
    assert_key_not_on_disk(root.path(), &words);
    let owner = vault.public_key_hex().to_string();
    let device = vault.crypto().unwrap().device_public_hex();
    drop(vault);

    for _ in 0..2 {
        // Asking again and again changes nothing on disk.
        let before = fs::read(default_dir.join("vault.sqlite")).unwrap();
        assert!(needs_key(&default_dir));
        assert!(needs_key(&default_dir));
        assert_eq!(fs::read(default_dir.join("vault.sqlite")).unwrap(), before);

        let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
        assert!(state.vault_ready);
        assert!(setup(&mut state, SettingsIntent::RevealPhrase).is_err());

        // Neither a new vault nor another valid key can take this one's place.
        let refused = setup(
            &mut state,
            SettingsIntent::CreateVault { phrase_ack: false },
        );
        assert!(refused.unwrap_err().contains("already a vault"));
        let refused = setup(&mut state, SettingsIntent::CreateVault { phrase_ack: true });
        assert!(refused.is_err());
        let other = vault_keys::Phrase::generate().words();
        let refused = enter_key(&mut state, &other).map(|_| ());
        assert!(refused.unwrap_err().contains("doesn't open this vault"));
        assert_eq!(fs::read(default_dir.join("vault.sqlite")).unwrap(), before);

        let vault = enter_key(&mut state, &words).unwrap();
        assert_eq!(vault.public_key_hex(), owner);
        assert_eq!(vault.crypto().unwrap().device_public_hex(), device);
        assert_eq!(vault.get_object("kept").unwrap().unwrap().title(), "Kept");
        assert!(!state.save_key);
        // The key was just entered, so the app lock is open; it still works after that.
        assert!(state.pin_set && !state.pin_locked);
        run(&vault, &mut state, SettingsIntent::Lock).unwrap();
        let pin = SettingsIntent::Unlock { pin: "2468".into() };
        run(&vault, &mut state, pin).unwrap();
        run(&vault, &mut state, SettingsIntent::RevealPhrase).unwrap();
        assert_eq!(state.phrase_revealed.as_deref(), Some(words.as_str()));
        assert_key_not_on_disk(root.path(), &words);
    }
}

#[test]
fn cntrl_f_167_unsaved_key_stays_unsaved_after_move_and_reset() {
    let (root, default_dir) = temp_home();
    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
    let (vault, words) = create_with_key(&mut state, Some(false));
    let owner = vault.public_key_hex().to_string();
    let folder = root.path().join("moved");
    let to = SettingsIntent::MoveVaultFolder {
        path: folder.clone(),
    };
    let mut moved = run(&vault, &mut state, to).unwrap().unwrap();
    assert!(!state.save_key);
    assert_eq!(moved.recovery_phrase_words().unwrap(), words);
    assert_key_not_on_disk(root.path(), &words);

    moved.reset_vault().unwrap();
    assert_eq!(moved.public_key_hex(), owner);
    assert_eq!(moved.recovery_phrase_words().unwrap(), words);
    drop((vault, moved));
    assert!(needs_key(&folder));
    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
    drop(enter_key(&mut state, &words).unwrap());
    assert!(needs_key(&folder));
    assert_key_not_on_disk(root.path(), &words);
}

/// Entering a key on a device with no record of the vault saves it, as before.
#[test]
fn cntrl_f_167_key_entered_without_a_record_is_saved() {
    let (_root, default_dir) = temp_home();
    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
    let words = vault_keys::Phrase::generate().words();
    drop(enter_key(&mut state, &words).unwrap());
    let (vault, state) = reopen(&default_dir);
    assert!(state.save_key);
    assert_eq!(vault.recovery_phrase_words().unwrap(), words);
}

/// The app lock and the saved key are separate: no lock change touches the key.
#[test]
fn cntrl_f_167_app_lock_does_not_change_key_saving() {
    for save in [true, false] {
        let (root, default_dir) = temp_home();
        let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
        let (mut vault, words) = create_with_key(&mut state, Some(save));
        for (intent, lock) in [
            (SettingsIntent::SetPin { pin: "2468".into() }, Some("2468")),
            (
                SettingsIntent::SetPassword {
                    password: "long enough".into(),
                },
                Some("long enough"),
            ),
            (SettingsIntent::ClearPin, None),
        ] {
            run(&vault, &mut state, intent).unwrap();
            assert_eq!(state.save_key, save);
            drop(vault);
            assert_eq!(needs_key(&default_dir), !save);
            state = SettingsState::at_saved_location(&default_dir).unwrap();
            vault = if save {
                let vault = match lock {
                    Some(secret) => open_locked(&default_dir, secret),
                    None => VaultManager::init_or_load(&default_dir).unwrap(),
                };
                refresh_from_vault(&vault, &mut state).unwrap();
                vault
            } else {
                assert_key_not_on_disk(root.path(), &words);
                enter_key(&mut state, &words).unwrap()
            };
            assert_eq!(state.save_key, save);
        }
    }
}

#[test]
fn cntrl_f_274_name_shows_only_after_the_key_is_accepted() {
    let (_root, default_dir) = temp_home();
    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
    setup(&mut state, name("Secret plans")).unwrap();
    let ada = SettingsIntent::SetDisplayName { name: "Ada".into() };
    setup(&mut state, ada).unwrap();
    let (vault, words) = create_with_key(&mut state, Some(false));
    assert_eq!(state.shown_vault_name(), "Secret plans");
    let owner = vault.public_key_hex().to_string();
    drop(vault);

    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
    let untouched = state.clone();
    assert_eq!(state.shown_vault_name(), NEUTRAL_VAULT_NAME);
    let other_key = vault_keys::Phrase::generate().words();
    for wrong in [other_key.as_str(), "not a key", ""] {
        let err = enter_key(&mut state, wrong).map(|_| ()).unwrap_err();
        for secret in ["Secret plans", "Ada", owner.as_str(), &owner[..8]] {
            assert!(!err.contains(secret), "{err}");
        }
        assert!(!err.contains(default_dir.to_str().unwrap()), "{err}");
        assert!(state == untouched, "a wrong key changed what screens show");
        assert_eq!(state.shown_vault_name(), NEUTRAL_VAULT_NAME);
    }

    let vault = enter_key(&mut state, &words).unwrap();
    assert_eq!(state.shown_vault_name(), "Secret plans");
    assert_eq!(vault.vault_name().unwrap().unwrap(), "Secret plans");
}

#[test]
fn cntrl_f_274_a_vault_without_a_name_gets_the_neutral_one() {
    let (_root, default_dir) = temp_home();
    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
    drop(create(&mut state));
    assert_eq!(state.shown_vault_name(), "My Vault");
}

fn write_note(vault: &VaultManager, id: &str) -> Result<(), SettingsError> {
    let note = db_core::ObjectType::Note;
    vault.create_object_with_id(id, "space-personal-vault", note, "Typed last", None)?;
    Ok(())
}

fn key_is_saved(vault_dir: &Path, words: &str) -> bool {
    let store = db_core::key_choice::open_secret_store(vault_dir, None).unwrap();
    let key = vault_keys::SecretStore::get(&store, vault_keys::ACCOUNT_PHRASE_SECRET_NAME);
    key.unwrap().as_deref() == Some(words.as_bytes())
}

#[test]
fn cntrl_f_282_sign_out_saves_closes_and_asks_for_the_key_again() {
    for save in [true, false] {
        let (root, default_dir) = temp_home();
        let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
        setup(&mut state, name("Secret plans")).unwrap();
        let path = root.path().join("chosen");
        let choose = SettingsIntent::ChooseVaultFolder { path: path.clone() };
        setup(&mut state, choose).unwrap();
        let (vault, words) = create_with_key(&mut state, Some(save));
        let owner = vault.public_key_hex().to_string();
        run(&vault, &mut state, SettingsIntent::RevealPhrase).unwrap();
        let mut open = Some(vault);

        let done = sign_out(&mut open, &mut state, |v| write_note(v, "last"), false).unwrap();
        assert!(open.is_none());
        assert_eq!(done.entry.step(), Step::EnterKey);
        assert_eq!(done.forget_key_error, None);
        assert_eq!(state.shown_vault_name(), NEUTRAL_VAULT_NAME);
        assert_eq!(state.phrase_revealed, None);
        // Kept beside the vault, not in it.
        assert!(is_signed_out(&path, &owner).unwrap());
        let inside = all_files(&path);
        assert!(!inside
            .iter()
            .any(|(file, _)| file.ends_with(SIGNED_OUT_FILE)));

        // Restarting, again and again, still asks; a wrong key doesn't sign in.
        for _ in 0..2 {
            state = SettingsState::at_saved_location(&default_dir).unwrap();
            assert_eq!(state.data_dir, path);
            assert!(needs_key(&path));
            assert_eq!(key_is_saved(&path, &words), save);
            let other = vault_keys::Phrase::generate().words();
            for wrong in [other.as_str(), "not a key"] {
                assert!(enter_key(&mut state, wrong).is_err());
                assert!(is_signed_out(&path, &owner).unwrap());
                assert!(needs_key(&path));
            }
        }

        let vault = enter_key(&mut state, &words).unwrap();
        assert!(vault.get_object("last").unwrap().is_some());
        assert_eq!(state.shown_vault_name(), "Secret plans");
        assert!(!is_signed_out(&path, &owner).unwrap());
        drop(vault);
        // Signed in again: a restart asks only if the key isn't saved.
        assert_eq!(needs_key(&path), !save);
    }
}

#[test]
fn cntrl_f_282_a_failed_sign_out_keeps_the_vault_open() {
    let (_root, default_dir) = temp_home();
    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
    setup(&mut state, name("Mine")).unwrap();
    let mut open = Some(create(&mut state));
    let owner = open.as_ref().unwrap().public_key_hex().to_string();

    let cant_save = |_: &VaultManager| Err(SettingsError::Message("disk full".into()));
    assert!(sign_out(&mut open, &mut state, cant_save, false).is_err());
    assert!(!is_signed_out(&default_dir, &owner).unwrap());

    // The sign-out can't be recorded: something else has its place.
    let record = vault_keys::default_host_state_dir(&default_dir).join(SIGNED_OUT_FILE);
    fs::create_dir(&record).unwrap();
    assert!(sign_out(&mut open, &mut state, |_| Ok(()), false).is_err());
    fs::remove_dir(&record).unwrap();

    assert_eq!(state.shown_vault_name(), "Mine");
    write_note(open.as_ref().expect("still open"), "after").unwrap();
    drop(open);
    assert!(!needs_key(&default_dir));

    let mut none = None;
    assert!(sign_out(&mut none, &mut state, |_| Ok(()), false).is_err());
}

/// Until #595 is connected the person is told that the key was not removed.
#[test]
fn cntrl_f_282_forget_key_removes_it_and_keeps_the_vault() {
    let (_root, default_dir) = temp_home();
    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
    let (vault, words) = create_with_key(&mut state, None);
    write_note(&vault, "kept").unwrap();
    assert!(key_is_saved(&default_dir, &words));
    let mut open = Some(vault);
    let done = sign_out(&mut open, &mut state, |_| Ok(()), true).unwrap();
    assert_eq!(done.forget_key_error, None);
    assert!(!key_is_saved(&default_dir, &words));
    assert!(needs_key(&default_dir));

    // The right key still opens it, and is not saved again.
    let vault = enter_key(&mut state, &words).unwrap();
    assert!(vault.get_object("kept").unwrap().is_some());
    drop(vault);
    assert!(!key_is_saved(&default_dir, &words));
}

#[test]
fn preferences_server_file_chosen_before_the_vault_is_saved_with_it() {
    let (_root, default_dir) = temp_home();
    let mut state = SettingsState::at_saved_location(&default_dir).unwrap();

    let bad = SettingsIntent::ImportNodeConfig {
        toml: "name = \"x\"".into(),
    };
    assert!(setup(&mut state, bad).is_err());
    assert_eq!(state.network_mode, NetworkMode::DefaultRelay);

    let toml = "node_id = \"abc\"".to_string();
    setup(
        &mut state,
        SettingsIntent::ImportNodeConfig { toml: toml.clone() },
    )
    .unwrap();
    assert_eq!(state.network_mode, NetworkMode::SelfHosted);

    drop(create(&mut state));
    let (_vault, saved) = reopen(&default_dir);
    assert_eq!(saved.network_mode, NetworkMode::SelfHosted);
    assert_eq!(saved.node_config_toml, toml);
}
