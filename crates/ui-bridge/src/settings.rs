//! Sprint 50 — onboarding and vault settings intents (`SHL.ONB.*` / `SHL.SET.250` / `SHL.SET.260`).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use db_core::{
    ObjectType, PropertyValue, QueryCapability, VaultError, VaultManager, ACCOUNT_SPACE_ID,
};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use vault_keys::{
    default_host_state_dir, host_device_secrets_path, legacy_sibling_secrets_path, pin_verifier,
    store_account_phrase, PartitionedSecretStore, Phrase, SecretStore,
};

const ACCOUNT_SETTINGS_ID: &str = "account-settings";

/// Default loopback port for the local API (matches `local_api::DEFAULT_PORT`).
pub const LOCAL_API_DEFAULT_PORT: u16 = 47231;

/// A saved port, if it is a whole number in 1024–65535.
pub fn valid_local_api_port(raw: f64) -> Option<u16> {
    (raw.fract() == 0.0 && (1024.0..=65535.0).contains(&raw)).then_some(raw as u16)
}
const PIN_SALT_SECRET: &str = "central.app.pin.salt";
const PIN_VERIFIER_SECRET: &str = "central.app.pin.verifier";
/// Which secret unlocks the app lock: `pin` or `password` (SHL.SET.250.202).
const LOCK_KIND_SECRET: &str = "central.app.lock.kind";
/// Shortest app-lock password (SHL.SET.250.305).
pub const MIN_LOCK_PASSWORD_CHARS: usize = 8;
/// SHL.SET.250.304 — shortest auto-lock the app accepts. Anything shorter (the old
/// settings button set 1 second) locks the app constantly while someone is using it.
pub const MIN_AUTO_LOCK_SECS: u64 = 60;

/// SHL.SET.250.304 — 0 keeps auto-lock off; any other value is raised to at least
/// [`MIN_AUTO_LOCK_SECS`]. Applied when the value is set and when it is read back,
/// so a vault that already stored 1 second is fixed on the next launch.
pub fn clamp_auto_lock_secs(secs: u64) -> u64 {
    if secs == 0 {
        0
    } else {
        secs.max(MIN_AUTO_LOCK_SECS)
    }
}

/// Network connectivity mode persisted on `system/account-settings`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NetworkMode {
    #[default]
    DefaultRelay,
    SelfHosted,
    LocalOnly,
}

impl NetworkMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DefaultRelay => "default_relay",
            Self::SelfHosted => "self_hosted",
            Self::LocalOnly => "local_only",
        }
    }

    pub fn parse(token: &str) -> Self {
        match token {
            "self_hosted" | "self-hosted" => Self::SelfHosted,
            "local_only" | "local-only" => Self::LocalOnly,
            _ => Self::DefaultRelay,
        }
    }
}

/// Settings / onboarding intents from the shell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "settings_intent", rename_all = "snake_case")]
pub enum SettingsIntent {
    CreateVault {
        phrase_ack: bool,
    },
    RestoreVault {
        words: String,
    },
    RevealPhrase,
    CopyPhrase,
    AcknowledgeGeneratedPhrase,
    SetNetworkMode {
        mode: NetworkMode,
    },
    ImportNodeConfig {
        toml: String,
    },
    SetLocalOnly {
        confirmed: bool,
    },
    ListDevices,
    RevokeDevice {
        device_pub: String,
    },
    RenameDevice {
        device_pub: String,
        name: String,
    },
    SetPin {
        pin: String,
    },
    /// App lock with a password instead of a PIN (SHL.SET.250.305).
    SetPassword {
        password: String,
    },
    ClearPin,
    Unlock {
        pin: String,
    },
    Lock,
    SetAutoLockSecs {
        secs: u64,
    },
    TickIdle {
        elapsed_ms: u64,
    },
    NoteActivity,
    /// Sprint 56 — local API enablement and lifecycle.
    SetLocalApiEnabled {
        enabled: bool,
    },
    /// `ENG.SRV.050.205.SVR` / `SHL.SET.230.203.DSK`: loopback port (1024–65535),
    /// used on the next start of the local API.
    SetLocalApiPort {
        port: u16,
    },
    StartLocalApi,
    StopLocalApi,
    RefreshLocalApiChallenge,
    RevokeLocalApiKey {
        key_id: String,
    },
}

/// One certified device row from the account space.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct DeviceRow {
    pub device_pub: String,
    pub name: String,
    pub revoked: bool,
    pub is_this_device: bool,
}

/// Mutable settings surface state (PIN lock, phrase reveal, network confirm).
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsState {
    pub data_dir: PathBuf,
    pub pending_phrase: Option<String>,
    pub phrase_ack_required: bool,
    pub phrase_revealed: Option<String>,
    pub phrase_copied: bool,
    pub generated_phrase_notice: Option<String>,
    pub generated_phrase_acked: bool,
    pub network_mode: NetworkMode,
    pub local_only_confirm_pending: bool,
    pub node_config_toml: String,
    pub devices: Vec<DeviceRow>,
    pub account_pub_truncated: String,
    pub pin_set: bool,
    pub pin_locked: bool,
    /// `pin` or `password`: what the app lock asks for.
    pub lock_kind: String,
    pub auto_lock_secs: u64,
    pub idle_ms: u64,
    pub last_error: String,
    pub vault_ready: bool,
    pub install_warning: String,
    pub local_api_enabled: bool,
    pub local_api_running: bool,
    pub local_api_challenge: String,
    pub local_api_port: u16,
}

impl SettingsState {
    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        let data_dir = data_dir.into();
        // An on-disk vault means the shell is past first-run create/restore, even
        // when the live VaultManager handle is not yet mirrored into the slot
        // (main wires onboarding after init with an empty Option).
        let vault_ready = vault_exists(&data_dir);
        Self {
            data_dir,
            pending_phrase: None,
            phrase_ack_required: false,
            phrase_revealed: None,
            phrase_copied: false,
            generated_phrase_notice: None,
            generated_phrase_acked: false,
            network_mode: NetworkMode::DefaultRelay,
            local_only_confirm_pending: false,
            node_config_toml: String::new(),
            devices: Vec::new(),
            account_pub_truncated: String::new(),
            pin_set: false,
            pin_locked: false,
            lock_kind: "pin".into(),
            auto_lock_secs: 300,
            idle_ms: 0,
            last_error: String::new(),
            vault_ready,
            install_warning: "Do not keep the vault inside a cloud-synced folder (Drive, Dropbox, iCloud). Use a local path.".into(),
            local_api_enabled: false,
            local_api_running: false,
            local_api_challenge: "0000".into(),
            local_api_port: LOCAL_API_DEFAULT_PORT,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("{0}")]
    Message(String),
    #[error(transparent)]
    Vault(#[from] VaultError),
}

impl From<vault_keys::KeyError> for SettingsError {
    fn from(value: vault_keys::KeyError) -> Self {
        Self::Message(value.to_string())
    }
}

/// True when a vault database or legacy secrets store already exists at `data_dir`.
pub fn vault_exists(data_dir: &Path) -> bool {
    data_dir.join("vault.sqlite").exists() || legacy_sibling_secrets_path(data_dir).exists()
}

fn host_state_dir_for(data_dir: &Path) -> PathBuf {
    default_host_state_dir(data_dir)
}

fn open_store(data_dir: &Path) -> Result<PartitionedSecretStore, SettingsError> {
    let host = host_state_dir_for(data_dir);
    PartitionedSecretStore::open(data_dir, &host).map_err(|e| SettingsError::Message(e.to_string()))
}

fn truncate_pub(hex_key: &str) -> String {
    if hex_key.len() <= 16 {
        return hex_key.to_string();
    }
    format!("{}…{}", &hex_key[..8], &hex_key[hex_key.len() - 8..])
}

fn ensure_account_settings(vault: &VaultManager) -> Result<(), SettingsError> {
    if vault.get_object(ACCOUNT_SETTINGS_ID)?.is_none() {
        vault.create_object_with_id(
            ACCOUNT_SETTINGS_ID,
            ACCOUNT_SPACE_ID,
            ObjectType::Custom("system/account-settings".into()),
            "Account settings",
            None,
        )?;
        vault.set_property_value(
            ACCOUNT_SETTINGS_ID,
            "network_mode",
            PropertyValue::Text(NetworkMode::DefaultRelay.as_str().into()),
            true,
        )?;
        vault.set_property_value(
            ACCOUNT_SETTINGS_ID,
            "auto_lock_secs",
            PropertyValue::Number(300.0),
            true,
        )?;
        vault.set_property_value(
            ACCOUNT_SETTINGS_ID,
            "node_config",
            PropertyValue::Text(String::new()),
            true,
        )?;
    }
    Ok(())
}

fn read_account_settings(
    vault: &VaultManager,
    state: &mut SettingsState,
) -> Result<(), SettingsError> {
    ensure_account_settings(vault)?;
    if let Some(doc) = vault.get_object(ACCOUNT_SETTINGS_ID)? {
        if let Some(mode) = doc
            .public_properties
            .get("network_mode")
            .and_then(PropertyValue::as_text)
        {
            state.network_mode = NetworkMode::parse(mode);
        }
        if let Some(secs) = doc
            .public_properties
            .get("auto_lock_secs")
            .and_then(|v| match v {
                PropertyValue::Number(n) => Some(*n as u64),
                _ => None,
            })
        {
            state.auto_lock_secs = clamp_auto_lock_secs(secs);
        }
        if let Some(toml) = doc
            .public_properties
            .get("node_config")
            .and_then(PropertyValue::as_text)
        {
            state.node_config_toml = toml.to_string();
        }
        if let Some(enabled) = doc
            .public_properties
            .get("local_api_enabled")
            .and_then(PropertyValue::as_bool)
        {
            state.local_api_enabled = enabled;
        }
        if let Some(PropertyValue::Number(port)) = doc.public_properties.get("local_api_port") {
            if let Some(port) = valid_local_api_port(*port) {
                state.local_api_port = port;
            }
        }
    }
    Ok(())
}

fn load_devices(vault: &VaultManager, state: &mut SettingsState) -> Result<(), SettingsError> {
    let this = vault
        .crypto()
        .map(|c| c.device_public_hex())
        .unwrap_or_default();
    let docs = vault.query_objects(
        ACCOUNT_SPACE_ID,
        Some(&ObjectType::Custom("system/device".into())),
        &[],
        Some(&QueryCapability::owner()),
    )?;
    let mut rows = Vec::new();
    for doc in docs {
        let device_pub = doc
            .public_properties
            .get("public_key")
            .and_then(PropertyValue::as_text)
            .unwrap_or("")
            .to_string();
        if device_pub.is_empty() {
            continue;
        }
        let revoked = matches!(
            doc.public_properties.get("revoked"),
            Some(PropertyValue::Boolean(true))
        );
        rows.push(DeviceRow {
            is_this_device: device_pub == this,
            name: doc.title().to_string(),
            device_pub,
            revoked,
        });
    }
    rows.sort_by(|a, b| a.name.cmp(&b.name));
    state.devices = rows;
    Ok(())
}

/// Store the app-lock verifier (Argon2id, never the secret itself) and its kind.
fn store_lock_secret(
    state: &mut SettingsState,
    secret: &str,
    kind: &str,
) -> Result<(), SettingsError> {
    let store = open_store(&state.data_dir)?;
    let mut salt = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut salt);
    let verifier = pin_verifier(secret, &salt);
    store
        .put(PIN_SALT_SECRET, &salt)
        .map_err(|e| SettingsError::Message(e.to_string()))?;
    store
        .put(PIN_VERIFIER_SECRET, &verifier)
        .map_err(|e| SettingsError::Message(e.to_string()))?;
    store
        .put(LOCK_KIND_SECRET, kind.as_bytes())
        .map_err(|e| SettingsError::Message(e.to_string()))?;
    state.pin_set = true;
    state.pin_locked = false;
    state.lock_kind = kind.into();
    state.idle_ms = 0;
    Ok(())
}

fn read_lock_kind(store: &PartitionedSecretStore) -> Result<String, SettingsError> {
    let kind = store
        .get(LOCK_KIND_SECRET)
        .map_err(|e| SettingsError::Message(e.to_string()))?;
    Ok(match kind.as_deref() {
        Some(b"password") => "password".into(),
        _ => "pin".into(),
    })
}

fn refresh_pin_flags(data_dir: &Path, state: &mut SettingsState) -> Result<(), SettingsError> {
    let host = host_state_dir_for(data_dir);
    if !host_device_secrets_path(&host).exists() && !legacy_sibling_secrets_path(data_dir).exists()
    {
        state.pin_set = false;
        return Ok(());
    }
    let store = open_store(data_dir)?;
    state.pin_set = store
        .get(PIN_VERIFIER_SECRET)
        .map_err(|e| SettingsError::Message(e.to_string()))?
        .is_some();
    state.lock_kind = read_lock_kind(&store)?;
    Ok(())
}

/// Load settings projection from an open vault into `state`.
pub fn refresh_from_vault(
    vault: &VaultManager,
    state: &mut SettingsState,
) -> Result<(), SettingsError> {
    state.vault_ready = true;
    state.data_dir = vault.data_dir().to_path_buf();
    state.account_pub_truncated = truncate_pub(vault.public_key_hex());
    if let Ok(words) = vault.recovery_phrase_words() {
        if vault
            .crypto()
            .and_then(|c| c.generated_phrase_notice.clone())
            .is_some()
            && !state.generated_phrase_acked
        {
            state.generated_phrase_notice = Some(words);
            state.phrase_ack_required = true;
        }
    }
    read_account_settings(vault, state)?;
    load_devices(vault, state)?;
    refresh_pin_flags(vault.data_dir(), state)?;
    if state.pin_set && !state.pin_locked {
        // Existing PIN requires unlock after open / reboot (screen lock only).
        state.pin_locked = true;
    }
    Ok(())
}

fn write_network_mode(vault: &VaultManager, mode: NetworkMode) -> Result<(), SettingsError> {
    ensure_account_settings(vault)?;
    vault.set_property_value(
        ACCOUNT_SETTINGS_ID,
        "network_mode",
        PropertyValue::Text(mode.as_str().into()),
        true,
    )?;
    Ok(())
}

fn write_auto_lock(vault: &VaultManager, secs: u64) -> Result<(), SettingsError> {
    ensure_account_settings(vault)?;
    vault.set_property_value(
        ACCOUNT_SETTINGS_ID,
        "auto_lock_secs",
        PropertyValue::Number(secs as f64),
        true,
    )?;
    Ok(())
}

fn write_node_config(vault: &VaultManager, toml: &str) -> Result<(), SettingsError> {
    ensure_account_settings(vault)?;
    vault.set_property_value(
        ACCOUNT_SETTINGS_ID,
        "node_config",
        PropertyValue::Text(toml.to_string()),
        true,
    )?;
    Ok(())
}

fn find_device_id(vault: &VaultManager, device_pub: &str) -> Result<Option<String>, SettingsError> {
    let docs = vault.query_objects(
        ACCOUNT_SPACE_ID,
        Some(&ObjectType::Custom("system/device".into())),
        &[],
        Some(&QueryCapability::owner()),
    )?;
    for doc in docs {
        let pk = doc
            .public_properties
            .get("public_key")
            .and_then(PropertyValue::as_text)
            .unwrap_or("");
        if pk == device_pub {
            return Ok(Some(doc.id.clone()));
        }
    }
    Ok(None)
}

/// Apply a settings intent. Returns a newly created vault for create/restore.
pub fn apply_settings_intent(
    vault: Option<&VaultManager>,
    state: &mut SettingsState,
    intent: &SettingsIntent,
) -> Result<Option<VaultManager>, SettingsError> {
    state.last_error.clear();
    match intent {
        SettingsIntent::CreateVault { phrase_ack } => {
            if state.pending_phrase.is_none() {
                let phrase = Phrase::generate();
                state.pending_phrase = Some(phrase.words());
                state.phrase_ack_required = true;
            }
            if !*phrase_ack {
                return Ok(None);
            }
            let words = state
                .pending_phrase
                .clone()
                .ok_or_else(|| SettingsError::Message("no pending phrase".into()))?;
            let phrase = Phrase::parse(&words)?;
            std::fs::create_dir_all(&state.data_dir)
                .map_err(|e| SettingsError::Message(e.to_string()))?;
            let store = open_store(&state.data_dir)?;
            store_account_phrase(&store, &phrase)?;
            let created = VaultManager::init_with_phrase(&state.data_dir, &phrase, &store)?;
            state.pending_phrase = None;
            state.phrase_ack_required = false;
            state.vault_ready = true;
            refresh_from_vault(&created, state)?;
            // Fresh create should not start locked.
            state.pin_locked = false;
            Ok(Some(created))
        }
        SettingsIntent::RestoreVault { words } => {
            let phrase = Phrase::parse(words)?;
            std::fs::create_dir_all(&state.data_dir)
                .map_err(|e| SettingsError::Message(e.to_string()))?;
            let store = open_store(&state.data_dir)?;
            store_account_phrase(&store, &phrase)?;
            let created = VaultManager::init_with_phrase(&state.data_dir, &phrase, &store)?;
            state.vault_ready = true;
            refresh_from_vault(&created, state)?;
            state.pin_locked = false;
            Ok(Some(created))
        }
        SettingsIntent::RevealPhrase => {
            let vault = vault.ok_or_else(|| SettingsError::Message("vault not open".into()))?;
            let words = vault.recovery_phrase_words()?;
            state.phrase_revealed = Some(words);
            Ok(None)
        }
        SettingsIntent::CopyPhrase => {
            let words = if let Some(w) = state.phrase_revealed.clone() {
                w
            } else {
                let vault = vault.ok_or_else(|| SettingsError::Message("vault not open".into()))?;
                vault.recovery_phrase_words()?
            };
            state.phrase_revealed = Some(words.clone());
            state.phrase_copied = true;
            let _ = words;
            Ok(None)
        }
        SettingsIntent::AcknowledgeGeneratedPhrase => {
            state.generated_phrase_acked = true;
            state.generated_phrase_notice = None;
            state.phrase_ack_required = false;
            Ok(None)
        }
        SettingsIntent::SetNetworkMode { mode } => {
            let vault = vault.ok_or_else(|| SettingsError::Message("vault not open".into()))?;
            if *mode == NetworkMode::LocalOnly && !state.local_only_confirm_pending {
                // Require confirmation path via SetLocalOnly.
                state.local_only_confirm_pending = true;
                return Ok(None);
            }
            if *mode != NetworkMode::LocalOnly {
                state.local_only_confirm_pending = false;
            }
            state.network_mode = *mode;
            write_network_mode(vault, *mode)?;
            Ok(None)
        }
        SettingsIntent::ImportNodeConfig { toml } => {
            let vault = vault.ok_or_else(|| SettingsError::Message("vault not open".into()))?;
            validate_node_config_toml(toml)?;
            state.node_config_toml = toml.clone();
            state.network_mode = NetworkMode::SelfHosted;
            write_node_config(vault, toml)?;
            write_network_mode(vault, NetworkMode::SelfHosted)?;
            Ok(None)
        }
        SettingsIntent::SetLocalOnly { confirmed } => {
            let vault = vault.ok_or_else(|| SettingsError::Message("vault not open".into()))?;
            if !*confirmed {
                state.local_only_confirm_pending = true;
                return Ok(None);
            }
            if !state.local_only_confirm_pending {
                state.local_only_confirm_pending = true;
                return Ok(None);
            }
            state.local_only_confirm_pending = false;
            state.network_mode = NetworkMode::LocalOnly;
            write_network_mode(vault, NetworkMode::LocalOnly)?;
            Ok(None)
        }
        SettingsIntent::ListDevices => {
            let vault = vault.ok_or_else(|| SettingsError::Message("vault not open".into()))?;
            load_devices(vault, state)?;
            Ok(None)
        }
        SettingsIntent::RevokeDevice { device_pub } => {
            let vault = vault.ok_or_else(|| SettingsError::Message("vault not open".into()))?;
            let this = vault
                .crypto()
                .map(|c| c.device_public_hex())
                .unwrap_or_default();
            if *device_pub == this {
                return Err(SettingsError::Message(
                    "cannot revoke the device in use".into(),
                ));
            }
            let Some(id) = find_device_id(vault, device_pub)? else {
                return Err(SettingsError::Message("device not found".into()));
            };
            vault.set_property_value(&id, "revoked", PropertyValue::Boolean(true), true)?;
            load_devices(vault, state)?;
            Ok(None)
        }
        SettingsIntent::RenameDevice { device_pub, name } => {
            let vault = vault.ok_or_else(|| SettingsError::Message("vault not open".into()))?;
            let Some(id) = find_device_id(vault, device_pub)? else {
                return Err(SettingsError::Message("device not found".into()));
            };
            rename_device_title(vault, &id, name)?;
            load_devices(vault, state)?;
            Ok(None)
        }
        SettingsIntent::SetPin { pin } => {
            if pin.len() < 4 || !pin.chars().all(|c| c.is_ascii_digit()) {
                return Err(SettingsError::Message(
                    "PIN must be at least 4 digits".into(),
                ));
            }
            store_lock_secret(state, pin, "pin")?;
            Ok(None)
        }
        SettingsIntent::SetPassword { password } => {
            if password.chars().count() < MIN_LOCK_PASSWORD_CHARS {
                return Err(SettingsError::Message(format!(
                    "Password must be at least {MIN_LOCK_PASSWORD_CHARS} characters"
                )));
            }
            store_lock_secret(state, password, "password")?;
            Ok(None)
        }
        SettingsIntent::ClearPin => {
            let store = open_store(&state.data_dir)?;
            let _ = store.delete(PIN_SALT_SECRET);
            let _ = store.delete(PIN_VERIFIER_SECRET);
            let _ = store.delete(LOCK_KIND_SECRET);
            state.pin_set = false;
            state.pin_locked = false;
            state.lock_kind = "pin".into();
            Ok(None)
        }
        SettingsIntent::Unlock { pin } => {
            let store = open_store(&state.data_dir)?;
            let salt = store
                .get(PIN_SALT_SECRET)
                .map_err(|e| SettingsError::Message(e.to_string()))?
                .ok_or_else(|| SettingsError::Message("PIN not set".into()))?;
            let expected = store
                .get(PIN_VERIFIER_SECRET)
                .map_err(|e| SettingsError::Message(e.to_string()))?
                .ok_or_else(|| SettingsError::Message("PIN not set".into()))?;
            let salt_arr: [u8; 16] = salt
                .as_slice()
                .try_into()
                .map_err(|_| SettingsError::Message("bad PIN salt".into()))?;
            let got = pin_verifier(pin, &salt_arr);
            if got.as_slice() != expected.as_slice() {
                return Err(SettingsError::Message(if state.lock_kind == "password" {
                    "incorrect password".into()
                } else {
                    "incorrect PIN".into()
                }));
            }
            // Never keep the PIN itself — verifier comparison only.
            state.pin_locked = false;
            state.idle_ms = 0;
            Ok(None)
        }
        SettingsIntent::Lock => {
            if state.pin_set {
                state.pin_locked = true;
            }
            Ok(None)
        }
        SettingsIntent::SetAutoLockSecs { secs } => {
            let secs = clamp_auto_lock_secs(*secs);
            state.auto_lock_secs = secs;
            state.idle_ms = 0;
            if let Some(vault) = vault {
                write_auto_lock(vault, secs)?;
            }
            Ok(None)
        }
        SettingsIntent::TickIdle { elapsed_ms } => {
            if state.pin_set && !state.pin_locked && state.auto_lock_secs > 0 {
                state.idle_ms = state.idle_ms.saturating_add(*elapsed_ms);
                if state.idle_ms >= state.auto_lock_secs.saturating_mul(1000) {
                    state.pin_locked = true;
                    state.idle_ms = 0;
                }
            }
            Ok(None)
        }
        SettingsIntent::NoteActivity => {
            state.idle_ms = 0;
            Ok(None)
        }
        SettingsIntent::SetLocalApiEnabled { enabled } => {
            state.local_api_enabled = *enabled;
            if let Some(vault) = vault {
                ensure_account_settings(vault)?;
                vault.set_property_value(
                    ACCOUNT_SETTINGS_ID,
                    "local_api_enabled",
                    PropertyValue::Boolean(*enabled),
                    true,
                )?;
            }
            Ok(None)
        }
        SettingsIntent::SetLocalApiPort { port } => {
            let Some(port) = valid_local_api_port(f64::from(*port)) else {
                return Err(SettingsError::Message(format!(
                    "port must be between 1024 and 65535 (got {port})"
                )));
            };
            state.local_api_port = port;
            if let Some(vault) = vault {
                ensure_account_settings(vault)?;
                vault.set_property_value(
                    ACCOUNT_SETTINGS_ID,
                    "local_api_port",
                    PropertyValue::Number(f64::from(port)),
                    true,
                )?;
            }
            Ok(None)
        }
        SettingsIntent::StartLocalApi => {
            state.local_api_running = true;
            state.local_api_enabled = true;
            Ok(None)
        }
        SettingsIntent::StopLocalApi => {
            state.local_api_running = false;
            Ok(None)
        }
        SettingsIntent::RefreshLocalApiChallenge => {
            // Host refreshes the live challenge; state keeps the last shown value.
            Ok(None)
        }
        SettingsIntent::RevokeLocalApiKey { key_id } => {
            if let Some(vault) = vault {
                let _ = vault.revoke_local_api_key(key_id);
            }
            Ok(None)
        }
    }
}

fn rename_device_title(vault: &VaultManager, id: &str, name: &str) -> Result<(), SettingsError> {
    vault.update_object_title(id, name)?;
    let _ = vault.set_property_value(id, "name", PropertyValue::Text(name.to_string()), true);
    Ok(())
}

fn validate_node_config_toml(toml_text: &str) -> Result<(), SettingsError> {
    let value: toml::Value = toml::from_str(toml_text)
        .map_err(|e| SettingsError::Message(format!("invalid node config: {e}")))?;
    let table = value
        .as_table()
        .ok_or_else(|| SettingsError::Message("node config must be a table".into()))?;
    if !table.contains_key("node_id") && !table.contains_key("public_key") {
        return Err(SettingsError::Message(
            "node config needs node_id or public_key".into(),
        ));
    }
    Ok(())
}

/// Whether non-local dials must be refused for the current mode.
pub fn refuses_non_local_dials(mode: NetworkMode) -> bool {
    matches!(mode, NetworkMode::LocalOnly)
}

/// Test helper: advance idle clock by a wall duration.
pub fn advance_idle_for_test(state: &mut SettingsState, idle: Duration) {
    let _now = Instant::now();
    let _ = apply_settings_intent(
        None,
        state,
        &SettingsIntent::TickIdle {
            elapsed_ms: idle.as_millis() as u64,
        },
    );
}
