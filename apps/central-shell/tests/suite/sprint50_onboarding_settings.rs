//! Sprint 50 acceptance — onboarding and vault settings (SHL.ONB / SHL.SET.250 / SHL.SET.260).

use std::time::Duration;

use db_core::VaultManager;
use ui_bridge::{
    advance_idle_for_test, apply_settings_intent, clamp_auto_lock_secs, refresh_from_vault,
    refuses_non_local_dials, vault_exists, NetworkMode, SettingsIntent, SettingsState,
    MIN_AUTO_LOCK_SECS,
};
use vault_keys::{
    default_host_state_dir, host_device_secrets_path, Phrase, SealedFileStore, SecretStore,
};

const DEVICE_SECRETS_PASSPHRASE: &str = "central-host-device-v1";

fn open_device_secrets(data_dir: &std::path::Path) -> SealedFileStore {
    let path = host_device_secrets_path(&default_host_state_dir(data_dir));
    SealedFileStore::open(path, DEVICE_SECRETS_PASSPHRASE).unwrap()
}

/// Dewey: `SHL.ONB.010.201.DSK`
pub fn shl_onb_010_201_create_shows_phrase_once() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = SettingsState::new(dir.path());
    apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: false },
    )
    .unwrap();
    let phrase = state.pending_phrase.clone().expect("pending phrase");
    assert_eq!(phrase.split_whitespace().count(), 12);
    assert!(state.phrase_ack_required);
    assert!(!vault_exists(dir.path()) || !dir.path().join("vault.sqlite").exists());

    apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: true },
    )
    .unwrap();
    assert!(dir.path().join("vault.sqlite").exists());
    assert!(!dir.path().join("master_identity.json").exists());
    assert!(host_device_secrets_path(&default_host_state_dir(dir.path())).exists());
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    assert!(!vault.public_key_hex().is_empty());
    let _ = phrase;
}

/// Dewey: `SHL.ONB.010.202.DSK`
pub fn shl_onb_010_202_restore_opens_same_account() {
    let a = tempfile::tempdir().unwrap();
    let mut state_a = SettingsState::new(a.path());
    apply_settings_intent(
        None,
        &mut state_a,
        &SettingsIntent::CreateVault { phrase_ack: false },
    )
    .unwrap();
    let words = state_a.pending_phrase.clone().unwrap();
    let vault_a = apply_settings_intent(
        None,
        &mut state_a,
        &SettingsIntent::CreateVault { phrase_ack: true },
    )
    .unwrap()
    .expect("vault a");
    let pub_a = vault_a.public_key_hex().to_string();
    drop(vault_a);

    let b = tempfile::tempdir().unwrap();
    let mut state_b = SettingsState::new(b.path());
    let vault_b = apply_settings_intent(
        None,
        &mut state_b,
        &SettingsIntent::RestoreVault {
            words: words.clone(),
        },
    )
    .unwrap()
    .expect("vault b");
    assert_eq!(vault_b.public_key_hex(), pub_a);
}

/// Dewey: `SHL.SET.250.301.DSK`
pub fn shl_set_250_301_reveal_phrase() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = SettingsState::new(dir.path());
    apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: false },
    )
    .unwrap();
    let words = state.pending_phrase.clone().unwrap();
    let vault = apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: true },
    )
    .unwrap()
    .unwrap();
    state.phrase_revealed = None;
    apply_settings_intent(Some(&vault), &mut state, &SettingsIntent::RevealPhrase).unwrap();
    assert_eq!(state.phrase_revealed.as_deref(), Some(words.as_str()));
    apply_settings_intent(Some(&vault), &mut state, &SettingsIntent::CopyPhrase).unwrap();
    assert!(state.phrase_copied);
}

/// Dewey: `SHL.SET.250.302.DSK`
pub fn shl_set_250_302_revoke_device() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = SettingsState::new(dir.path());
    let vault = apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: false },
    )
    .ok();
    let _ = vault;
    apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: false },
    )
    .unwrap();
    let vault = apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: true },
    )
    .unwrap()
    .unwrap();

    // Register a peer device certificate object.
    let peer_pub = "aa".repeat(32);
    vault
        .create_object_with_id(
            "device-peer-test",
            db_core::ACCOUNT_SPACE_ID,
            db_core::ObjectType::Custom("system/device".into()),
            "Peer phone",
            None,
        )
        .unwrap();
    vault
        .set_property_value(
            "device-peer-test",
            "public_key",
            db_core::PropertyValue::Text(peer_pub.clone()),
            true,
        )
        .unwrap();
    vault
        .set_property_value(
            "device-peer-test",
            "revoked",
            db_core::PropertyValue::Boolean(false),
            true,
        )
        .unwrap();

    apply_settings_intent(Some(&vault), &mut state, &SettingsIntent::ListDevices).unwrap();
    assert!(state.devices.iter().any(|d| d.device_pub == peer_pub));
    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::RevokeDevice {
            device_pub: peer_pub.clone(),
        },
    )
    .unwrap();
    assert!(state
        .devices
        .iter()
        .any(|d| d.device_pub == peer_pub && d.revoked));
}

/// Dewey: `SHL.SET.260.201.DSK`
pub fn shl_set_260_201_import_node_config() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = SettingsState::new(dir.path());
    apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: false },
    )
    .unwrap();
    let vault = apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: true },
    )
    .unwrap()
    .unwrap();
    let toml = r#"
node_id = "abc123"
public_key = "deadbeef"
addresses = ["127.0.0.1:7000"]
"#;
    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::ImportNodeConfig { toml: toml.into() },
    )
    .unwrap();
    assert_eq!(state.network_mode, NetworkMode::SelfHosted);
    assert!(state.node_config_toml.contains("node_id"));
}

/// Dewey: `SHL.SET.260.202.DSK`
pub fn shl_set_260_202_local_only_confirmation() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = SettingsState::new(dir.path());
    apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: false },
    )
    .unwrap();
    let vault = apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: true },
    )
    .unwrap()
    .unwrap();
    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::SetLocalOnly { confirmed: false },
    )
    .unwrap();
    assert!(state.local_only_confirm_pending);
    assert_ne!(state.network_mode, NetworkMode::LocalOnly);
    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::SetLocalOnly { confirmed: true },
    )
    .unwrap();
    assert_eq!(state.network_mode, NetworkMode::LocalOnly);
    assert!(refuses_non_local_dials(state.network_mode));
}

/// Dewey: `SHL.SET.250.303.DSK`
pub fn shl_set_250_303_pin_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = SettingsState::new(dir.path());
    apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: false },
    )
    .unwrap();
    let vault = apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: true },
    )
    .unwrap()
    .unwrap();
    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::SetPin { pin: "4242".into() },
    )
    .unwrap();
    assert!(state.pin_set);
    // Ensure PIN bytes are not stored as plaintext in the sealed store.
    let store = open_device_secrets(dir.path());
    let verifier = store.get("central.app.pin.verifier").unwrap().unwrap();
    assert_ne!(verifier.as_slice(), b"4242");
    apply_settings_intent(Some(&vault), &mut state, &SettingsIntent::Lock).unwrap();
    assert!(state.pin_locked);
    assert!(apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::Unlock { pin: "0000".into() },
    )
    .is_err());
    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::Unlock { pin: "4242".into() },
    )
    .unwrap();
    assert!(!state.pin_locked);
}

/// Dewey: `SHL.SET.250.305.DSK` — app lock with a password instead of a PIN.
pub fn shl_set_250_305_password_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = SettingsState::new(dir.path());
    apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: false },
    )
    .unwrap();
    let vault = apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: true },
    )
    .unwrap()
    .unwrap();
    // Too short is refused and nothing is stored.
    assert!(apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::SetPassword {
            password: "short7!".into(),
        },
    )
    .is_err());
    assert!(!state.pin_set);

    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::SetPassword {
            password: "maple canyon".into(),
        },
    )
    .unwrap();
    assert!(state.pin_set);
    assert_eq!(state.lock_kind, "password");
    let store = open_device_secrets(dir.path());
    let verifier = store.get("central.app.pin.verifier").unwrap().unwrap();
    assert_ne!(verifier.as_slice(), b"maple canyon");

    apply_settings_intent(Some(&vault), &mut state, &SettingsIntent::Lock).unwrap();
    let Err(err) = apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::Unlock {
            pin: "maple canyoN".into(),
        },
    ) else {
        panic!("a wrong password must not unlock");
    };
    assert_eq!(err.to_string(), "incorrect password");
    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::Unlock {
            pin: "maple canyon".into(),
        },
    )
    .unwrap();
    assert!(!state.pin_locked);

    // The kind survives a restart: a fresh state reads it back and asks for the password.
    let mut fresh = SettingsState::new(dir.path());
    refresh_from_vault(&vault, &mut fresh).unwrap();
    assert!(fresh.pin_set && fresh.pin_locked);
    assert_eq!(fresh.lock_kind, "password");

    // Switching back to a PIN replaces the password.
    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::SetPin {
            pin: "424242".into(),
        },
    )
    .unwrap();
    assert_eq!(state.lock_kind, "pin");
    apply_settings_intent(Some(&vault), &mut state, &SettingsIntent::Lock).unwrap();
    assert!(apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::Unlock {
            pin: "maple canyon".into(),
        },
    )
    .is_err());

    // Turning the lock off forgets the kind too.
    apply_settings_intent(Some(&vault), &mut state, &SettingsIntent::ClearPin).unwrap();
    assert!(!state.pin_set);
    assert_eq!(state.lock_kind, "pin");
    let store = open_device_secrets(dir.path());
    assert!(store.get("central.app.lock.kind").unwrap().is_none());
}

/// Dewey: `SHL.SET.250.304.DSK`
pub fn shl_set_250_304_autolock_fires() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = SettingsState::new(dir.path());
    apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: false },
    )
    .unwrap();
    let vault = apply_settings_intent(
        None,
        &mut state,
        &SettingsIntent::CreateVault { phrase_ack: true },
    )
    .unwrap()
    .unwrap();
    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::SetPin { pin: "9999".into() },
    )
    .unwrap();
    // Regression: the settings button used to store 1 second, which locked the app
    // constantly. Short values are raised to the one-minute floor.
    apply_settings_intent(
        Some(&vault),
        &mut state,
        &SettingsIntent::SetAutoLockSecs { secs: 1 },
    )
    .unwrap();
    assert_eq!(state.auto_lock_secs, MIN_AUTO_LOCK_SECS);
    assert!(!state.pin_locked);
    advance_idle_for_test(&mut state, Duration::from_millis(1000));
    assert!(!state.pin_locked, "locked after one second");

    // User activity resets the idle clock, so someone working never gets locked out.
    advance_idle_for_test(&mut state, Duration::from_secs(MIN_AUTO_LOCK_SECS - 2));
    apply_settings_intent(Some(&vault), &mut state, &SettingsIntent::NoteActivity).unwrap();
    advance_idle_for_test(&mut state, Duration::from_secs(MIN_AUTO_LOCK_SECS - 1));
    assert!(!state.pin_locked, "activity did not reset the idle clock");

    // A full idle period still locks.
    advance_idle_for_test(&mut state, Duration::from_secs(1));
    assert!(state.pin_locked);

    // The stored value is read back clamped, so a vault that saved 1 second is fixed.
    let mut reread = SettingsState::new(dir.path());
    refresh_from_vault(&vault, &mut reread).unwrap();
    assert_eq!(reread.auto_lock_secs, MIN_AUTO_LOCK_SECS);
    assert_eq!(clamp_auto_lock_secs(0), 0, "0 keeps auto-lock off");
}

/// Source check: shell sources no longer open vaults under sprintNN dirs (sprint 59).
pub fn shl_set_sprint50_no_separate_sprint_vault_dirs() {
    use std::fs;
    use std::path::PathBuf;
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut hits = Vec::new();
    for entry in fs::read_dir(&src).expect("src") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap_or_default();
        if text.contains("join(\"sprint") {
            hits.push(path.display().to_string());
        }
    }
    assert!(
        hits.is_empty(),
        "shell still opens sprintNN vault dirs in {hits:?}"
    );
    let _ = Phrase::generate();
}
