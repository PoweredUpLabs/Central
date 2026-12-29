//! Component tests for resetting a forgotten PIN/password with the vault key (`CNTRL-F-281`, `#593`).

use db_core::VaultManager;
use tempfile::TempDir;
use ui_bridge::settings::{apply_settings_intent, SettingsIntent, SettingsState};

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
fn cntrl_f_281_wrong_key_keeps_lock_intact() {
    let (_dir, vault, mut state) = open_temp_vault();
    let saved_before = vault.vault_key_saved();
    let pub_before = vault.public_key_hex().to_string();

    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::SetPin { pin: "1111".into() },
    )
    .expect("set pin");
    apply_settings_intent(Some(&vault), &mut state, &SettingsIntent::Lock).expect("lock");
    assert!(state.pin_locked);

    assert!(apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::ResetLockWithKey {
            words: "wrong words not the vault key".into(),
        },
    )
    .is_err());

    assert!(state.pin_set);
    assert!(state.pin_locked);
    assert_eq!(vault.vault_key_saved(), saved_before);
    assert_eq!(vault.public_key_hex(), pub_before);
}

#[test]
fn cntrl_f_281_right_key_resets_lock_without_changing_vault() {
    let (_dir, vault, mut state) = open_temp_vault();
    let saved_before = vault.vault_key_saved();
    let pub_before = vault.public_key_hex().to_string();
    let words = vault.recovery_phrase_words().expect("recovery phrase");

    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::SetPassword {
            password: "old-secret-password".into(),
        },
    )
    .expect("set password");
    apply_settings_intent(Some(&vault), &mut state, &SettingsIntent::Lock).expect("lock");

    // Reset with matching vault key clears old password without touching vault or saved key.
    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::ResetLockWithKey { words },
    )
    .expect("reset lock with key");
    assert!(!state.pin_set);
    assert!(!state.pin_locked);
    assert_eq!(vault.vault_key_saved(), saved_before);
    assert_eq!(vault.public_key_hex(), pub_before);

    // Old password no longer works.
    assert!(apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::Unlock {
            pin: "old-secret-password".into(),
        },
    )
    .is_err());

    // User can set a new PIN via the same SetPin step.
    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::SetPin { pin: "5678".into() },
    )
    .expect("set new pin");
    assert!(state.pin_set);
}
