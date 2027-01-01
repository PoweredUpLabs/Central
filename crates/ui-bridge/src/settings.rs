//! Sprint 50 — onboarding and vault settings intents (`SHL.ONB.*` / `SHL.SET.250` / `SHL.SET.260`).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use db_core::host_state::state_dir;
use db_core::key_choice::{check_no_other_vault, open_secret_store};
use db_core::profile::{check_name, check_profile_picture, MAX_PROFILE_PICTURE_BYTES};
use db_core::vault_creation::{
    check_not_unfinished_vault, create_vault, is_unfinished_vault, CreateStep, NewVault,
};
use db_core::vault_location::{
    check_new_vault_folder, move_vault, save_vault_dir, saved_vault_dir,
};
use db_core::vault_name::ACCOUNT_SETTINGS_ID;
use db_core::{
    ObjectType, PropertyValue, QueryCapability, VaultError, VaultManager, ACCOUNT_SPACE_ID,
};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use vault_keys::{
    host_device_secrets_path, legacy_sibling_secrets_path, pin_verifier, PartitionedSecretStore,
    Phrase, SecretStore,
};

/// Shown for a vault that has no name, or that is not open.
pub const NEUTRAL_VAULT_NAME: &str = "My Vault";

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
    /// Closes the local-only question without changing anything (SHL.SET.240.203).
    CancelLocalOnly,
    /// The vault's own name (CNTRL-F-167). Before the vault exists it is kept and saved
    /// when the vault is made; the same goes for the display name, picture and local-only.
    SetVaultName {
        name: String,
    },
    /// Owner's name on the profile (SHL.SET.220.204).
    SetDisplayName {
        name: String,
    },
    /// Owner's picture, read from a PNG, JPEG or WebP file (SHL.SET.220.204).
    SetProfilePicture {
        path: PathBuf,
    },
    ClearProfilePicture,
    /// Whether the vault about to be created saves its key on this device. On unless set
    /// (CNTRL-F-167).
    SetSaveKey {
        save: bool,
    },
    /// Where the vault about to be created goes (SHL.SET.240.202).
    ChooseVaultFolder {
        path: PathBuf,
    },
    /// Moves the open vault (SHL.SET.240.202). Returns the vault at its new folder; the
    /// caller must switch to it, because the old handle stops taking writes.
    MoveVaultFolder {
        path: PathBuf,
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
    /// Clears a forgotten PIN or password only when `words` matches the open vault's
    /// recovery phrase (`SHL.SET.250.303`, `SHL.SET.250.305`). Leaves the vault and
    /// its saved key unchanged so the user can immediately set a new PIN or password.
    ResetLockWithKey {
        words: String,
    },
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

/// Setup answers given before the vault exists, saved once it does.
#[derive(Clone, PartialEq, Default)]
struct VaultSetup {
    vault_name: Option<String>,
    display_name: Option<String>,
    picture: Option<Vec<u8>>,
    network_mode: Option<NetworkMode>,
    node_config: Option<String>,
}

impl std::fmt::Debug for VaultSetup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VaultSetup")
            .field("vault_name", &self.vault_name)
            .field("display_name", &self.display_name)
            .field("picture_bytes", &self.picture.as_ref().map(Vec::len))
            .field("network_mode", &self.network_mode)
            .field(
                "node_config_bytes",
                &self.node_config.as_ref().map(String::len),
            )
            .finish()
    }
}

/// Mutable settings surface state (PIN lock, phrase reveal, network confirm).
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsState {
    pub data_dir: PathBuf,
    /// Folder used when none was chosen; the saved location is kept beside it. `None`
    /// (from [`SettingsState::new`]) means the folder can't be chosen or changed.
    pub default_data_dir: Option<PathBuf>,
    /// Vault name, empty when it has none or its key was not accepted yet. Screens show
    /// [`SettingsState::shown_vault_name`].
    pub vault_name: String,
    pub display_name: String,
    /// Content id of the saved picture; bytes come from `VaultManager::owner_picture_bytes`.
    pub profile_picture: Option<String>,
    /// While creating: the "save the key on this device" switch. After that: whether the
    /// open vault's key is saved.
    pub save_key: bool,
    setup: VaultSetup,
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
            default_data_dir: None,
            vault_name: String::new(),
            display_name: String::new(),
            profile_picture: None,
            save_key: true,
            setup: VaultSetup::default(),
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

    /// State for the vault at its saved location, or `default_dir` when none was saved
    /// (SHL.SET.240.202). Fails when the saved folder is missing: show that, don't offer
    /// to create a vault.
    pub fn at_saved_location(default_dir: impl Into<PathBuf>) -> Result<Self, SettingsError> {
        let default_dir = default_dir.into();
        let mut state = Self::new(saved_vault_dir(&default_dir)?);
        state.default_data_dir = Some(default_dir);
        Ok(state)
    }

    /// The name for "Verifying your key" and "Open vault": the opened vault's own name, or
    /// [`NEUTRAL_VAULT_NAME`] until its key was accepted (CNTRL-F-274).
    pub fn shown_vault_name(&self) -> &str {
        if self.vault_name.is_empty() {
            NEUTRAL_VAULT_NAME
        } else {
            &self.vault_name
        }
    }

    /// Local-only is saved, but nothing enforces it yet: `db-sync` never reads the saved
    /// mode. Screens must not say the vault syncs only locally while this is false
    /// (SHL.SET.240.203).
    pub fn local_only_enforced(&self) -> bool {
        false
    }

    fn folder_root(&self) -> Result<&Path, SettingsError> {
        self.default_data_dir
            .as_deref()
            .ok_or_else(|| SettingsError::Message("the vault folder can't be changed here".into()))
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

/// True when a vault database or legacy secrets store already exists at `data_dir`. A vault
/// whose creation never finished doesn't count.
pub fn vault_exists(data_dir: &Path) -> bool {
    (data_dir.join("vault.sqlite").exists() && !is_unfinished_vault(data_dir))
        || legacy_sibling_secrets_path(data_dir).exists()
}

fn open_store(data_dir: &Path) -> Result<PartitionedSecretStore, SettingsError> {
    Ok(open_secret_store(data_dir, None)?)
}

fn truncate_pub(hex_key: &str) -> String {
    if hex_key.len() <= 16 {
        return hex_key.to_string();
    }
    format!("{}…{}", &hex_key[..8], &hex_key[hex_key.len() - 8..])
}

pub(crate) fn ensure_account_settings(vault: &VaultManager) -> Result<(), SettingsError> {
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

/// Keeps the vault key saved on this device only under the new PIN or password. A key
/// that is not saved on this device has nothing to protect. While the key is already
/// protected, it is in the open vault's memory and is wrapped again under the new secret.
fn protect_saved_key(
    store: &PartitionedSecretStore,
    vault: Option<&VaultManager>,
    secret: &str,
) -> Result<(), SettingsError> {
    let fail = |why: String| {
        SettingsError::Message(format!(
            "Your lock is on, but Central couldn't protect the vault key with it: {why}"
        ))
    };
    // The open vault keeps the key in memory from here on: the saved copy goes under the lock.
    if let Some(vault) = vault {
        vault.hold_key_in_memory(&vault.recovery_phrase_words()?)?;
    }
    if store.vault_key_is_protected().unwrap_or(false) {
        let vault = vault.ok_or_else(|| fail("the vault is not open".into()))?;
        let words = vault.recovery_phrase_words()?;
        store
            .put(vault_keys::ACCOUNT_PHRASE_SECRET_NAME, words.as_bytes())
            .map_err(|e| fail(e.to_string()))?;
    }
    match store.protect_vault_key(secret) {
        Ok(()) | Err(vault_keys::KeyError::NotFound) => Ok(()),
        Err(err) => Err(fail(err.to_string())),
    }
}

/// Saves the vault key plain again when the lock is turned off. A key that is not
/// protected is left as it is.
fn release_key_protection(
    state: &SettingsState,
    vault: Option<&VaultManager>,
) -> Result<(), SettingsError> {
    let store = open_store(&state.data_dir)?;
    if !store.vault_key_is_protected().unwrap_or(false) {
        return Ok(());
    }
    let vault = vault.ok_or_else(|| {
        SettingsError::Message(
            "Open the vault to turn the lock off: its key is under the lock.".into(),
        )
    })?;
    let words = vault.recovery_phrase_words()?;
    store
        .put(vault_keys::ACCOUNT_PHRASE_SECRET_NAME, words.as_bytes())
        .map_err(|e| SettingsError::Message(e.to_string()))
}

/// Store the app-lock verifier (Argon2id, never the secret itself) and its kind.
fn store_lock_secret(
    state: &mut SettingsState,
    vault: Option<&VaultManager>,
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
    protect_saved_key(&store, vault, secret)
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
    let host = state_dir(data_dir)?;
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

/// Puts the app lock as it stands when the app opens: locked when a PIN or password is set.
/// A lock that cannot be read counts as set, so a fault never opens the app.
pub fn lock_for_startup(state: &mut SettingsState) {
    let data_dir = state.data_dir.clone();
    if let Err(err) = refresh_pin_flags(&data_dir, state) {
        state.pin_set = true;
        state.last_error = err.to_string();
    }
    state.pin_locked = state.pin_set;
    // The owner already typed the PIN or password to open the vault: not twice.
    if UNLOCKED_AT_LAUNCH.swap(false, std::sync::atomic::Ordering::SeqCst) {
        state.pin_locked = false;
    }
}

static UNLOCKED_AT_LAUNCH: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Call once the vault was opened with the owner's PIN or password at launch.
pub fn mark_unlocked_at_launch() {
    UNLOCKED_AT_LAUNCH.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Whether `words` are the open vault's key. Spacing between the words does not matter.
pub fn is_vault_key(vault: &VaultManager, words: &str) -> Result<bool, SettingsError> {
    let expected = vault.recovery_phrase_words()?;
    let entered = words.split_whitespace();
    Ok(words.split_whitespace().next().is_some() && entered.eq(expected.split_whitespace()))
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
    state.save_key = vault.vault_key_saved();
    state.vault_name = vault.vault_name()?.unwrap_or_default();
    read_profile(vault, state)?;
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

fn read_profile(vault: &VaultManager, state: &mut SettingsState) -> Result<(), SettingsError> {
    let profile = vault.owner_profile()?;
    state.display_name = profile.display_name;
    state.profile_picture = profile.picture.map(|cid| cid.to_string());
    Ok(())
}

/// Saves the mode, or keeps it for the vault about to be created.
fn save_network_mode(
    vault: Option<&VaultManager>,
    state: &mut SettingsState,
    mode: NetworkMode,
) -> Result<(), SettingsError> {
    match vault {
        Some(vault) => write_network_mode(vault, mode)?,
        None if state.vault_ready => {
            return Err(SettingsError::Message("vault not open".into()));
        }
        None => state.setup.network_mode = Some(mode),
    }
    state.network_mode = mode;
    Ok(())
}

/// The open vault, or `None` while one is being set up.
fn vault_or_setup<'a>(
    vault: Option<&'a VaultManager>,
    state: &SettingsState,
) -> Result<Option<&'a VaultManager>, SettingsError> {
    if vault.is_none() && state.vault_ready {
        return Err(SettingsError::Message("vault not open".into()));
    }
    Ok(vault)
}

fn read_picture(path: &Path) -> Result<Vec<u8>, SettingsError> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|file| {
            // One byte over the limit is enough to refuse a file of any size.
            file.take(MAX_PROFILE_PICTURE_BYTES as u64 + 1)
                .read_to_end(&mut bytes)
        })
        .map_err(|err| SettingsError::Message(format!("Central can't read that picture: {err}")))?;
    check_profile_picture(&bytes)?;
    Ok(bytes)
}

/// Makes the vault from the key that was shown, the setup answers and `fill`. On an error
/// nothing is left of it, and the same key and answers can be tried again.
pub(crate) fn make_vault(
    state: &mut SettingsState,
    fill: impl FnOnce(&VaultManager) -> Result<(), SettingsError>,
    at: &dyn Fn(CreateStep) -> Result<(), SettingsError>,
) -> Result<VaultManager, SettingsError> {
    let words = state
        .pending_phrase
        .as_deref()
        .ok_or_else(|| SettingsError::Message("Show the vault key first.".into()))?;
    let phrase = Phrase::parse(words)?;
    let setup = &state.setup;
    let created = create_vault(
        &NewVault {
            vault_dir: &state.data_dir,
            default_dir: state.default_data_dir.as_deref(),
            phrase: &phrase,
            save_key: state.save_key,
        },
        |vault| {
            save_setup(vault, setup)?;
            fill(vault)
        },
        at,
    )?;
    state.setup = VaultSetup::default();
    state.pending_phrase = None;
    state.phrase_ack_required = false;
    state.vault_ready = true;
    // The vault is made whatever happens here, so the caller must get it.
    if let Err(err) = refresh_from_vault(&created, state) {
        state.last_error = err.to_string();
    }
    // Fresh create should not start locked.
    state.pin_locked = false;
    Ok(created)
}

/// Saves the folder and the setup answers for a restored vault. Safe to repeat: the answers
/// are dropped only once all of them are saved.
fn finish_setup(vault: &VaultManager, state: &mut SettingsState) -> Result<(), SettingsError> {
    if let Some(default_dir) = &state.default_data_dir {
        if saved_vault_dir(default_dir).ok().as_ref() != Some(&state.data_dir) {
            save_vault_dir(default_dir, &state.data_dir)?;
        }
    }
    save_setup(vault, &state.setup)?;
    state.setup = VaultSetup::default();
    Ok(())
}

fn save_setup(vault: &VaultManager, setup: &VaultSetup) -> Result<(), SettingsError> {
    if let Some(name) = &setup.vault_name {
        ensure_account_settings(vault)?;
        vault.set_vault_name(name)?;
    }
    if let Some(name) = &setup.display_name {
        vault.set_owner_display_name(name)?;
    }
    if let Some(picture) = &setup.picture {
        vault.set_owner_picture(picture)?;
    }
    if let Some(mode) = setup.network_mode {
        // A server file imported and then left for another network is not kept.
        if let (NetworkMode::SelfHosted, Some(toml)) = (mode, &setup.node_config) {
            ensure_account_settings(vault)?;
            write_node_config(vault, toml)?;
        }
        write_network_mode(vault, mode)?;
    }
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

/// Apply a settings intent. Returns the vault to switch to after create, restore or move.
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
                // Before the new key is shown, not after it was written down.
                check_no_other_vault(&state.data_dir, &phrase)?;
                state.pending_phrase = Some(phrase.words());
                state.phrase_ack_required = true;
            }
            if !*phrase_ack {
                return Ok(None);
            }
            make_vault(state, |_| Ok(()), &|_| Ok(())).map(Some)
        }
        SettingsIntent::RestoreVault { words } => {
            let phrase = Phrase::parse(words)?;
            std::fs::create_dir_all(&state.data_dir)
                .map_err(|e| SettingsError::Message(e.to_string()))?;
            // Saves the key unless this device was told not to when the vault was created.
            let store = open_secret_store(&state.data_dir, Some(&phrase))?;
            let created = VaultManager::init_with_phrase(&state.data_dir, &phrase, &store)?;
            finish_setup(&created, state)?;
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
            let vault = vault_or_setup(vault, state)?;
            if *mode == NetworkMode::LocalOnly && !state.local_only_confirm_pending {
                // Require confirmation path via SetLocalOnly.
                state.local_only_confirm_pending = true;
                return Ok(None);
            }
            if *mode != NetworkMode::LocalOnly {
                state.local_only_confirm_pending = false;
            }
            save_network_mode(vault, state, *mode)?;
            Ok(None)
        }
        SettingsIntent::ImportNodeConfig { toml } => {
            let vault = vault_or_setup(vault, state)?;
            validate_node_config_toml(toml)?;
            if let Some(vault) = vault {
                write_node_config(vault, toml)?;
            } else {
                // Before the vault exists, the file is saved with it.
                state.setup.node_config = Some(toml.clone());
            }
            state.node_config_toml = toml.clone();
            save_network_mode(vault, state, NetworkMode::SelfHosted)?;
            Ok(None)
        }
        SettingsIntent::SetLocalOnly { confirmed } => {
            let vault = vault_or_setup(vault, state)?;
            if !*confirmed {
                state.local_only_confirm_pending = true;
                return Ok(None);
            }
            if !state.local_only_confirm_pending {
                state.local_only_confirm_pending = true;
                return Ok(None);
            }
            save_network_mode(vault, state, NetworkMode::LocalOnly)?;
            state.local_only_confirm_pending = false;
            Ok(None)
        }
        SettingsIntent::CancelLocalOnly => {
            state.local_only_confirm_pending = false;
            Ok(None)
        }
        SettingsIntent::SetVaultName { name } => {
            let name = check_name(name)?.to_string();
            match vault_or_setup(vault, state)? {
                Some(vault) => {
                    ensure_account_settings(vault)?;
                    vault.set_vault_name(&name)?;
                }
                None => state.setup.vault_name = Some(name.clone()),
            }
            state.vault_name = name;
            Ok(None)
        }
        SettingsIntent::SetDisplayName { name } => {
            let name = check_name(name)?.to_string();
            match vault_or_setup(vault, state)? {
                Some(vault) => vault.set_owner_display_name(&name)?,
                None => state.setup.display_name = Some(name.clone()),
            }
            state.display_name = name;
            Ok(None)
        }
        SettingsIntent::SetProfilePicture { path } => {
            let vault = vault_or_setup(vault, state)?;
            let bytes = read_picture(path)?;
            match vault {
                Some(vault) => {
                    state.profile_picture = Some(vault.set_owner_picture(&bytes)?.to_string());
                }
                None => state.setup.picture = Some(bytes),
            }
            Ok(None)
        }
        SettingsIntent::ClearProfilePicture => {
            if let Some(vault) = vault_or_setup(vault, state)? {
                vault.clear_owner_picture()?;
            }
            state.setup.picture = None;
            state.profile_picture = None;
            Ok(None)
        }
        SettingsIntent::SetSaveKey { save } => {
            if vault.is_some() || state.vault_ready {
                return Err(SettingsError::Message(
                    "Saving the key is chosen when a vault is created.".into(),
                ));
            }
            state.save_key = *save;
            Ok(None)
        }
        SettingsIntent::ChooseVaultFolder { path } => {
            if vault.is_some() || state.vault_ready {
                return Err(SettingsError::Message(
                    "The vault already exists. Move it instead.".into(),
                ));
            }
            let default_dir = state.folder_root()?;
            check_not_unfinished_vault(path)?;
            if path != default_dir {
                check_new_vault_folder(default_dir, path)?;
            }
            state.data_dir = path.clone();
            Ok(None)
        }
        SettingsIntent::MoveVaultFolder { path } => {
            let vault = vault.ok_or_else(|| SettingsError::Message("vault not open".into()))?;
            let moved = move_vault(vault, path, state.folder_root()?)?;
            let pin_locked = state.pin_locked;
            state.data_dir = path.clone();
            // The vault has moved whatever happens here, so the caller must get it.
            if let Err(err) = refresh_from_vault(&moved, state) {
                state.last_error = err.to_string();
            }
            state.pin_locked = pin_locked;
            Ok(Some(moved))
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
            store_lock_secret(state, vault, pin, "pin")?;
            Ok(None)
        }
        SettingsIntent::SetPassword { password } => {
            if password.chars().count() < MIN_LOCK_PASSWORD_CHARS {
                return Err(SettingsError::Message(format!(
                    "Password must be at least {MIN_LOCK_PASSWORD_CHARS} characters"
                )));
            }
            store_lock_secret(state, vault, password, "password")?;
            Ok(None)
        }
        SettingsIntent::ClearPin => {
            release_key_protection(state, vault)?;
            let store = open_store(&state.data_dir)?;
            let _ = store.delete(PIN_SALT_SECRET);
            let _ = store.delete(PIN_VERIFIER_SECRET);
            let _ = store.delete(LOCK_KIND_SECRET);
            state.pin_set = false;
            state.pin_locked = false;
            state.lock_kind = "pin".into();
            Ok(None)
        }
        SettingsIntent::ResetLockWithKey { words } => {
            let vault = vault.ok_or_else(|| SettingsError::Message("vault not open".into()))?;
            if !is_vault_key(vault, words)? {
                return Err(SettingsError::Message("incorrect vault key".into()));
            }
            release_key_protection(state, Some(vault))?;
            let store = open_store(&state.data_dir)?;
            let _ = store.delete(PIN_SALT_SECRET);
            let _ = store.delete(PIN_VERIFIER_SECRET);
            let _ = store.delete(LOCK_KIND_SECRET);
            state.pin_set = false;
            state.pin_locked = false;
            state.lock_kind = "pin".into();
            state.idle_ms = 0;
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
