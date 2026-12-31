//! Central Network registration bridge (`ENG.NET.110.202.COR`).
//!
//! Opt-in identity for marketplace publishing and community hubs. User-facing copy is
//! **Join Central Network** / **Connect to Central Network**, never "log in".
//!
//! Issue #1137 (Join Central Network dialog) should call [`CentralNetworkBridge::join`]
//! and read [`CentralNetworkBridge::status`] before opening the publish flow.

use std::collections::HashMap;
use std::sync::Mutex;

use db_core::vault_name::ACCOUNT_SETTINGS_ID;
use db_core::{PropertyValue, VaultError, VaultManager};
use ed25519_dalek::{Signer, Verifier};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::settings::{ensure_account_settings, SettingsError};

/// Property on `system/account-settings` holding the registered username.
pub const CENTRAL_NETWORK_USERNAME_KEY: &str = "central_network_username";

const REGISTER_MESSAGE_PREFIX: &[u8] = b"central/network/register/v1\0";

/// Whether this vault has joined Central Network.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CentralNetworkStatus {
    NotJoined,
    Joined { username: String },
}

/// JSON body a future Bedrock registry HTTP endpoint will accept (mock-tested today).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CentralNetworkRegisterPayload {
    pub v: u8,
    pub vault_id: String,
    pub username: String,
    pub network_pubkey_hex: String,
    pub issued_at_ms: i64,
    pub signature_hex: String,
}

#[derive(Debug, Error)]
pub enum CentralNetworkError {
    #[error("unlock the vault before joining Central Network")]
    VaultLocked,
    #[error("{0}")]
    InvalidUsername(String),
    #[error("that username is already taken")]
    UsernameTaken,
    #[error("Central Network registry: {0}")]
    Registry(String),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Settings(#[from] SettingsError),
}

/// Remote registry (Bedrock). Production URLs are configured later; tests use [`MockCentralNetworkRegistry`].
pub trait CentralNetworkRegistry: Send + Sync {
    fn username_available(&self, username: &str) -> Result<bool, CentralNetworkError>;
    fn register(&self, payload: &CentralNetworkRegisterPayload) -> Result<(), CentralNetworkError>;
}

/// In-memory registry for tests and offline UI development.
#[derive(Debug, Default)]
pub struct MockCentralNetworkRegistry {
    taken: Mutex<HashMap<String, String>>,
}

impl MockCentralNetworkRegistry {
    pub fn new() -> Self {
        Self::default()
    }
}

impl CentralNetworkRegistry for MockCentralNetworkRegistry {
    fn username_available(&self, username: &str) -> Result<bool, CentralNetworkError> {
        let normalized = normalize_username(username)?;
        let map = self
            .taken
            .lock()
            .map_err(|_| CentralNetworkError::Registry("mock registry lock poisoned".into()))?;
        Ok(!map.contains_key(&normalized))
    }

    fn register(&self, payload: &CentralNetworkRegisterPayload) -> Result<(), CentralNetworkError> {
        verify_register_payload(payload)?;
        let normalized = normalize_username(&payload.username)?;
        let mut map = self
            .taken
            .lock()
            .map_err(|_| CentralNetworkError::Registry("mock registry lock poisoned".into()))?;
        if let Some(owner) = map.get(&normalized) {
            if owner == &payload.vault_id {
                return Ok(());
            }
            return Err(CentralNetworkError::UsernameTaken);
        }
        map.insert(normalized, payload.vault_id.clone());
        Ok(())
    }
}

/// High-level API for the shell and template publish flows (#1137).
pub struct CentralNetworkBridge<R: CentralNetworkRegistry> {
    registry: R,
}

impl<R: CentralNetworkRegistry> CentralNetworkBridge<R> {
    pub fn new(registry: R) -> Self {
        Self { registry }
    }

    pub fn registry(&self) -> &R {
        &self.registry
    }

    /// Read persisted join state from the vault (no network).
    pub fn status(vault: &VaultManager) -> Result<CentralNetworkStatus, CentralNetworkError> {
        ensure_account_settings(vault)?;
        let username = vault.get_object(ACCOUNT_SETTINGS_ID)?.and_then(|doc| {
            doc.public_properties
                .get(CENTRAL_NETWORK_USERNAME_KEY)
                .and_then(PropertyValue::as_text)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        });
        Ok(match username {
            Some(username) => CentralNetworkStatus::Joined { username },
            None => CentralNetworkStatus::NotJoined,
        })
    }

    /// Local vault ID safe to show in the Join dialog (derived from the key, not the phrase).
    pub fn vault_id(vault: &VaultManager) -> Result<String, CentralNetworkError> {
        vault
            .central_network_vault_id()
            .map_err(|_| CentralNetworkError::VaultLocked)
    }

    /// Call before submit: returns false when the registry already has this username.
    pub fn check_username(&self, username: &str) -> Result<bool, CentralNetworkError> {
        self.registry.username_available(username)
    }

    /// Register `username` for this vault and persist it locally.
    pub fn join(
        &self,
        vault: &VaultManager,
        username: &str,
        issued_at_ms: i64,
    ) -> Result<CentralNetworkStatus, CentralNetworkError> {
        let crypto = vault.crypto().ok_or(CentralNetworkError::VaultLocked)?;
        let vault_id = crypto.central_network_vault_id();
        let signing = crypto.central_network_signing_key();
        let normalized = normalize_username(username)?;
        if !self.registry.username_available(&normalized)? {
            return Err(CentralNetworkError::UsernameTaken);
        }
        let payload = build_register_payload(&vault_id, &normalized, &signing, issued_at_ms)?;
        self.registry.register(&payload)?;
        persist_username(vault, &normalized)?;
        Ok(CentralNetworkStatus::Joined {
            username: normalized,
        })
    }
}

pub fn normalize_username(raw: &str) -> Result<String, CentralNetworkError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CentralNetworkError::InvalidUsername(
            "choose a username".into(),
        ));
    }
    if trimmed.len() > 32 {
        return Err(CentralNetworkError::InvalidUsername(
            "use 32 characters or fewer".into(),
        ));
    }
    let normalized: String = trimmed.chars().map(|c| c.to_ascii_lowercase()).collect();
    if normalized.len() < 3 {
        return Err(CentralNetworkError::InvalidUsername(
            "use at least 3 characters".into(),
        ));
    }
    let mut chars = normalized.chars();
    let first = chars.next().unwrap();
    if !first.is_ascii_alphanumeric() {
        return Err(CentralNetworkError::InvalidUsername(
            "start with a letter or number".into(),
        ));
    }
    for c in chars {
        if !(c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            return Err(CentralNetworkError::InvalidUsername(
                "use only letters, numbers, underscores and hyphens".into(),
            ));
        }
    }
    Ok(normalized)
}

fn register_message(
    vault_id: &str,
    username: &str,
    network_pubkey_hex: &str,
    issued_at_ms: i64,
) -> Vec<u8> {
    let mut message = REGISTER_MESSAGE_PREFIX.to_vec();
    message.extend_from_slice(vault_id.as_bytes());
    message.push(b'\n');
    message.extend_from_slice(username.as_bytes());
    message.push(b'\n');
    message.extend_from_slice(network_pubkey_hex.as_bytes());
    message.push(b'\n');
    message.extend_from_slice(&issued_at_ms.to_le_bytes());
    message
}

pub fn build_register_payload(
    vault_id: &str,
    username: &str,
    signing: &ed25519_dalek::SigningKey,
    issued_at_ms: i64,
) -> Result<CentralNetworkRegisterPayload, CentralNetworkError> {
    let network_pubkey_hex = hex::encode(signing.verifying_key().to_bytes());
    let message = register_message(vault_id, username, &network_pubkey_hex, issued_at_ms);
    let signature = signing.sign(&message);
    Ok(CentralNetworkRegisterPayload {
        v: 1,
        vault_id: vault_id.to_string(),
        username: username.to_string(),
        network_pubkey_hex,
        issued_at_ms,
        signature_hex: hex::encode(signature.to_bytes()),
    })
}

pub fn verify_register_payload(
    payload: &CentralNetworkRegisterPayload,
) -> Result<(), CentralNetworkError> {
    if payload.v != 1 {
        return Err(CentralNetworkError::Registry(
            "unsupported payload version".into(),
        ));
    }
    normalize_username(&payload.username)?;
    let signature_bytes = hex::decode(&payload.signature_hex)
        .map_err(|_| CentralNetworkError::Registry("signature is not valid hex".into()))?;
    if signature_bytes.len() != 64 {
        return Err(CentralNetworkError::Registry(
            "signature has wrong length".into(),
        ));
    }
    let mut sig_array = [0u8; 64];
    sig_array.copy_from_slice(&signature_bytes);
    let signature = ed25519_dalek::Signature::from_bytes(&sig_array);
    let pubkey_bytes = hex::decode(&payload.network_pubkey_hex)
        .map_err(|_| CentralNetworkError::Registry("network public key is not valid hex".into()))?;
    if pubkey_bytes.len() != 32 {
        return Err(CentralNetworkError::Registry(
            "network public key has wrong length".into(),
        ));
    }
    let mut pk = [0u8; 32];
    pk.copy_from_slice(&pubkey_bytes);
    let verifying = ed25519_dalek::VerifyingKey::from_bytes(&pk)
        .map_err(|_| CentralNetworkError::Registry("network public key is invalid".into()))?;
    let message = register_message(
        &payload.vault_id,
        &payload.username,
        &payload.network_pubkey_hex,
        payload.issued_at_ms,
    );
    verifying
        .verify(&message, &signature)
        .map_err(|_| CentralNetworkError::Registry("signature verification failed".into()))
}

fn persist_username(vault: &VaultManager, username: &str) -> Result<(), CentralNetworkError> {
    ensure_account_settings(vault)?;
    vault.set_property_value(
        ACCOUNT_SETTINGS_ID,
        CENTRAL_NETWORK_USERNAME_KEY,
        PropertyValue::Text(username.to_string()),
        true,
    )?;
    Ok(())
}
