//! Component tests for immediate manual app lock (`CNTRL-F-280`, `#592`).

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
fn cntrl_f_280_lock_now_without_pin_is_noop() {
    let (_dir, vault, mut state) = open_temp_vault();
    assert!(!state.pin_set);

    apply_settings_intent(Some(&vault), &mut state, &SettingsIntent::Lock).expect("lock noop");
    assert!(!state.pin_locked);
}

#[test]
fn cntrl_f_280_lock_now_locks_and_requires_secret() {
    let (_dir, vault, mut state) = open_temp_vault();

    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::SetPin { pin: "4321".into() },
    )
    .expect("set pin");
    assert!(!state.pin_locked);

    apply_settings_intent(Some(&vault), &mut state, &SettingsIntent::Lock).expect("lock now");
    assert!(state.pin_locked);

    // Calling Lock again stays locked.
    apply_settings_intent(Some(&vault), &mut state, &SettingsIntent::Lock).expect("lock twice");
    assert!(state.pin_locked);

    // Wrong PIN stays locked.
    assert!(apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::Unlock { pin: "0000".into() },
    )
    .is_err());
    assert!(state.pin_locked);

    // Correct PIN unlocks.
    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::Unlock { pin: "4321".into() },
    )
    .expect("unlock");
    assert!(!state.pin_locked);
}
