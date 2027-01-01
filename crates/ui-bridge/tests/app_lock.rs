//! Component tests for app lock on start, reopen, and idle timeout (`CNTRL-F-279`, `#591`).

use db_core::VaultManager;
use tempfile::TempDir;
use ui_bridge::settings::{
    apply_settings_intent, is_vault_key, lock_for_startup, refresh_from_vault, SettingsIntent,
    SettingsState,
};

fn open_temp_vault() -> (TempDir, VaultManager, SettingsState) {
    std::env::set_var("CENTRAL_VAULT_KEY_FILE_ONLY", "1");
    let dir = TempDir::new().expect("tempdir");
    let mut state = SettingsState::new(dir.path().to_path_buf());
    apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: true },
    )
    .expect("create vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("open vault");
    (dir, vault, state)
}

#[test]
fn cntrl_f_279_pin_locks_on_restart_and_idle() {
    let (_dir, vault, mut state) = open_temp_vault();

    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::SetPin { pin: "1234".into() },
    )
    .expect("set pin");
    assert!(state.pin_set);
    assert!(!state.pin_locked);

    // Simulated restart: fresh SettingsState hydrated from vault locks immediately.
    let mut restarted = SettingsState::new(vault.data_dir().to_path_buf());
    refresh_from_vault(&vault, &mut restarted).expect("refresh after restart");
    assert!(restarted.pin_set);
    assert!(restarted.pin_locked);

    // Wrong PIN stays locked.
    assert!(apply_settings_intent(
        Some(&vault),
        &mut restarted,
        &SettingsIntent::Unlock { pin: "9999".into() },
    )
    .is_err());
    assert!(restarted.pin_locked);

    // Correct PIN unlocks.
    apply_settings_intent(
        Some(&vault),
        &mut restarted,
        &SettingsIntent::Unlock { pin: "1234".into() },
    )
    .expect("unlock with correct pin");
    assert!(!restarted.pin_locked);

    // Idle auto-lock locks again after the configured duration.
    apply_settings_intent(
        Some(&vault),
        &mut restarted,
        &SettingsIntent::SetAutoLockSecs { secs: 60 },
    )
    .expect("set auto-lock");
    apply_settings_intent(
        Some(&vault),
        &mut restarted,
        &SettingsIntent::TickIdle { elapsed_ms: 59_000 },
    )
    .expect("tick before limit");
    assert!(!restarted.pin_locked);
    apply_settings_intent(
        Some(&vault),
        &mut restarted,
        &SettingsIntent::TickIdle { elapsed_ms: 1_000 },
    )
    .expect("tick at limit");
    assert!(restarted.pin_locked);
}

#[test]
fn cntrl_f_279_password_locks_on_reopen() {
    let (_dir, vault, mut state) = open_temp_vault();

    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::SetPassword {
            password: "correct-horse-battery".into(),
        },
    )
    .expect("set password");
    assert!(state.pin_set);
    assert_eq!(state.lock_kind, "password");
    assert!(!state.pin_locked);

    // Reopened window: fresh SettingsState locks with password kind preserved.
    let mut reopened = SettingsState::new(vault.data_dir().to_path_buf());
    refresh_from_vault(&vault, &mut reopened).expect("refresh on reopen");
    assert!(reopened.pin_set);
    assert_eq!(reopened.lock_kind, "password");
    assert!(reopened.pin_locked);

    // Correct password unlocks.
    apply_settings_intent(
        Some(&vault),
        &mut reopened,
        &SettingsIntent::Unlock {
            pin: "correct-horse-battery".into(),
        },
    )
    .expect("unlock with password");
    assert!(!reopened.pin_locked);
}

#[test]
fn cntrl_f_279_startup_lock_and_the_vault_key_check() {
    let (_dir, vault, mut state) = open_temp_vault();

    // No lock set: the app opens as before.
    let mut opened = SettingsState::new(vault.data_dir().to_path_buf());
    lock_for_startup(&mut opened);
    assert!(!opened.pin_set && !opened.pin_locked);

    let set = SettingsIntent::SetPin { pin: "1234".into() };
    apply_settings_intent(Some(&vault), &mut state, &set).expect("set pin");
    let mut opened = SettingsState::new(vault.data_dir().to_path_buf());
    lock_for_startup(&mut opened);
    assert!(opened.pin_set && opened.pin_locked);

    let words = vault.recovery_phrase_words().expect("words");
    let spaced = format!("  {}\n", words.replace(' ', "   "));
    assert!(is_vault_key(&vault, &spaced).expect("check"));
    assert!(!is_vault_key(&vault, "").expect("check"));
    assert!(!is_vault_key(&vault, "not the key").expect("check"));
}

#[test]
fn cntrl_b_027_the_lock_keeps_the_vault_key_under_it() {
    let (dir, vault, mut state) = open_temp_vault();
    let words = vault.recovery_phrase_words().expect("words");
    let set = SettingsIntent::SetPassword {
        password: "correct-horse-battery".into(),
    };
    apply_settings_intent(Some(&vault), &mut state, &set).expect("set password");
    // The open vault still shows its key; a fresh start needs the password.
    assert_eq!(vault.recovery_phrase_words().expect("held"), words);
    drop(vault);
    assert!(matches!(
        VaultManager::init_or_load(dir.path()),
        Err(db_core::vault::VaultError::KeyLocked)
    ));

    // Changing the password re-wraps the key; the old one stops working.
    let vault =
        VaultManager::unlock_with_password(dir.path(), "correct-horse-battery").expect("unlock");
    let again = SettingsIntent::SetPassword {
        password: "another-long-password".into(),
    };
    apply_settings_intent(Some(&vault), &mut state, &again).expect("change password");
    drop(vault);
    assert!(VaultManager::unlock_with_password(dir.path(), "correct-horse-battery").is_err());
    let vault = VaultManager::unlock_with_password(dir.path(), "another-long-password")
        .expect("unlock with the new password");

    // Turning the lock off saves the key plain again.
    apply_settings_intent(Some(&vault), &mut state, &SettingsIntent::ClearPin).expect("clear");
    drop(vault);
    let vault = VaultManager::init_or_load(dir.path()).expect("opens without a password");
    assert_eq!(vault.recovery_phrase_words().expect("words"), words);
}
