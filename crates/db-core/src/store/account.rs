//! Account identity, device certs, and sealed envelopes (sprint 42).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use vault_keys::{
    derive_account, new_device, store_account_phrase, verify_device, DeviceCertificate, Phrase,
    SecretStore, SpaceKeys, ACCOUNT_PHRASE_SECRET_NAME,
};

use crate::key_choice::{account_of, recorded_key_choice, vault_account};
use crate::signed_out::is_signed_out;
use crate::store::at_rest::DbKey;
use crate::store::changes::signature_message;
use crate::store::seal::{account_space_key_id, account_space_read_key};
use crate::vault::{StoredMasterIdentity, VaultError};

pub const ACCOUNT_SPACE_ID: &str = "space-account";
pub const DEVICE_SECRET_NAME: &str = "central.device.secret";
pub const DEVICE_CERT_NAME: &str = "central.device.cert";
pub const LOCAL_SECRETS_PASSPHRASE: &str = "central-local-v1";

/// Wire / export envelope for a sealed change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Envelope {
    pub hash: [u8; 32],
    pub space_id: String,
    pub object_id: String,
    pub deps: Vec<[u8; 32]>,
    pub actor: String,
    pub key_id: [u8; 8],
    pub created_at_ms: i64,
    pub sealed_payload: Vec<u8>,
    pub signature: Vec<u8>,
    /// Actor device certificate (104 bytes) so a peer can verify without a prior sync.
    #[serde(default)]
    pub device_cert: Vec<u8>,
}

/// In-memory crypto for a vault opened with a phrase / secret store.
pub struct VaultCryptoState {
    pub account_signing: SigningKey,
    pub wrap_key: [u8; 32],
    pub device_signing: SigningKey,
    pub device_cert: DeviceCertificate,
    pub space_keys: Mutex<HashMap<String, SpaceKeys>>,
    /// Set when a legacy vault first received a generated phrase (sprint 50 shows it).
    pub generated_phrase_notice: Option<String>,
    /// The key, when the owner chose not to save it on this device. Memory only.
    pub(crate) session_phrase: Option<Phrase>,
    /// The key, held for this run because it is kept only under a PIN or password.
    pub(crate) held_phrase: std::sync::OnceLock<Phrase>,
}

impl VaultCryptoState {
    pub(crate) fn database_key(&self) -> DbKey {
        DbKey::derive(&self.wrap_key)
    }

    pub fn side_file_key(&self) -> crate::store::side_file::SideFileKey {
        crate::store::side_file::SideFileKey::derive(&self.wrap_key)
    }

    pub fn account_public_hex(&self) -> String {
        hex::encode(self.account_signing.verifying_key().to_bytes())
    }

    /// Central Network vault ID (`ENG.NET.110.201.COR`), derived from the wrap key only.
    pub fn central_network_vault_id(&self) -> String {
        vault_keys::derive_network_vault_id_from_wrap_key(&self.wrap_key)
    }

    /// Key that signs Central Network registry requests for this vault.
    pub fn central_network_signing_key(&self) -> ed25519_dalek::SigningKey {
        vault_keys::derive_network_signing_from_wrap_key(&self.wrap_key)
    }

    pub fn device_public_hex(&self) -> String {
        hex::encode(self.device_signing.verifying_key().to_bytes())
    }

    pub fn account_space_keys(&self) -> SpaceKeys {
        SpaceKeys {
            key_id: account_space_key_id(&self.wrap_key),
            read_key: account_space_read_key(&self.wrap_key),
            routing_key: account_space_read_key(&self.wrap_key),
        }
    }

    pub fn read_key_for_space(&self, space_id: &str) -> Option<[u8; 32]> {
        if space_id == ACCOUNT_SPACE_ID {
            return Some(account_space_read_key(&self.wrap_key));
        }
        self.space_keys
            .lock()
            .ok()
            .and_then(|m| m.get(space_id).map(|k| k.read_key))
    }

    pub fn space_keys_for(&self, space_id: &str) -> Option<SpaceKeys> {
        if space_id == ACCOUNT_SPACE_ID {
            return Some(self.account_space_keys());
        }
        self.space_keys
            .lock()
            .ok()
            .and_then(|m| m.get(space_id).cloned())
    }

    pub fn insert_space_keys(&self, space_id: &str, keys: SpaceKeys) {
        if let Ok(mut map) = self.space_keys.lock() {
            map.insert(space_id.to_string(), keys);
        }
    }

    pub fn account_keys(&self) -> vault_keys::AccountKeys {
        vault_keys::AccountKeys {
            signing: self.account_signing.clone(),
            wrap_key: self.wrap_key,
        }
    }
}

pub fn encode_device_cert(cert: &DeviceCertificate) -> Vec<u8> {
    let mut out = Vec::with_capacity(104);
    out.extend_from_slice(&cert.device_public);
    out.extend_from_slice(&cert.created_at_ms.to_le_bytes());
    out.extend_from_slice(&cert.signature);
    out
}

pub fn decode_device_cert(bytes: &[u8]) -> Result<DeviceCertificate, VaultError> {
    if bytes.len() != 104 {
        return Err(VaultError::InvalidInput(
            "device certificate must be 104 bytes".into(),
        ));
    }
    let mut device_public = [0u8; 32];
    device_public.copy_from_slice(&bytes[..32]);
    let created_at_ms = i64::from_le_bytes(bytes[32..40].try_into().unwrap());
    let mut signature = [0u8; 64];
    signature.copy_from_slice(&bytes[40..104]);
    Ok(DeviceCertificate {
        device_public,
        created_at_ms,
        signature,
    })
}

pub fn default_secrets_path(data_dir: &Path) -> PathBuf {
    let mut p = data_dir.as_os_str().to_os_string();
    p.push(".secrets");
    PathBuf::from(p)
}

/// Copy the sibling sealed secret store so a relocated vault can reopen with the
/// same phrase and space keys (sealed change payloads stay readable).
pub fn copy_vault_secrets(src_data_dir: &Path, dest_data_dir: &Path) -> Result<(), VaultError> {
    let src_host = crate::host_state::state_dir(src_data_dir)?;
    let dest_host = vault_keys::default_host_state_dir(dest_data_dir);
    let src = vault_keys::host_device_secrets_path(&src_host);
    let dest = vault_keys::host_device_secrets_path(&dest_host);
    if src.is_file() {
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(&src, &dest)?;
        return Ok(());
    }
    // Legacy sibling store (device keys only after CNTRL-F-080); phrase stays in the OS credential manager.
    let legacy = default_secrets_path(src_data_dir);
    if legacy.is_file() {
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(&legacy, &dest)?;
        return Ok(());
    }
    Err(VaultError::InvalidInput(format!(
        "host device secrets missing at {}",
        src.display()
    )))
}

pub fn load_or_create_crypto(
    data_dir: &Path,
    phrase: Option<&Phrase>,
    store: &dyn SecretStore,
) -> Result<VaultCryptoState, VaultError> {
    let identity_path = data_dir.join("master_identity.json");
    let now_ms = chrono::Utc::now().timestamp_millis();
    let mut generated_phrase_notice = None;

    // Entering another vault's key must change nothing, here or in the key store.
    let owner = vault_account(data_dir);
    let given = phrase.map(account_of);
    if given.is_some() && owner.is_some() && given != owner {
        return Err(VaultError::WrongVaultKey);
    }
    let save_key = match given.as_ref().or(owner.as_ref()) {
        Some(account) => recorded_key_choice(data_dir, account)?.unwrap_or(true),
        None => true,
    };

    let account = if let Some(p) = phrase {
        derive_account(p)
    } else if !save_key {
        return Err(VaultError::MissingVaultKey);
    } else if let Err(vault_keys::KeyError::Locked) = store.get(ACCOUNT_PHRASE_SECRET_NAME) {
        // Kept only under a PIN or password. A vault the owner signed out of asks for the
        // key itself, not the password.
        return Err(match owner.as_deref().map(|a| is_signed_out(data_dir, a)) {
            Some(Ok(true)) => VaultError::MissingVaultKey,
            _ => VaultError::KeyLocked,
        });
    } else if let Ok(Some(bytes)) = store.get(ACCOUNT_PHRASE_SECRET_NAME) {
        let words = String::from_utf8(bytes)
            .map_err(|_| VaultError::InvalidInput("stored phrase is not utf-8".into()))?;
        let p = Phrase::parse(&words).map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        if owner.is_some_and(|owner| owner != account_of(&p)) {
            // The saved key that was found belongs to another vault.
            return Err(VaultError::MissingVaultKey);
        }
        if is_signed_out(data_dir, &account_of(&p))? {
            // The key is still saved, but the owner signed out: they enter it again.
            return Err(VaultError::MissingVaultKey);
        }
        derive_account(&p)
    } else if data_dir.join("vault.sqlite").exists() {
        return Err(VaultError::MissingVaultKey);
    } else {
        let p = Phrase::generate();
        store_account_phrase(store, &p).map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        generated_phrase_notice = Some(p.words());
        derive_account(&p)
    };

    let (device_signing, device_cert) = if let (Ok(Some(sk)), Ok(Some(cert_bytes))) =
        (store.get(DEVICE_SECRET_NAME), store.get(DEVICE_CERT_NAME))
    {
        let sk_arr: [u8; 32] = sk
            .as_slice()
            .try_into()
            .map_err(|_| VaultError::InvalidInput("device secret must be 32 bytes".into()))?;
        let signing = SigningKey::from_bytes(&sk_arr);
        let cert = decode_device_cert(&cert_bytes)?;
        verify_device(&account.signing.verifying_key(), &cert)
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        (signing, cert)
    } else if identity_path.exists() {
        let key = crate::store::side_file::SideFileKey::derive(&account.wrap_key);
        let raw = key.open("identity", &fs::read(&identity_path)?)?;
        let stored: StoredMasterIdentity = serde_json::from_slice(&raw)?;
        let secret_bytes = hex::decode(&stored.secret_key_hex)?;
        let secret_arr: [u8; 32] = secret_bytes.try_into().map_err(|_| {
            VaultError::InvalidInput(
                "malformed master identity key: expected 32-byte secret".into(),
            )
        })?;
        let signing = SigningKey::from_bytes(&secret_arr);
        let device_public = signing.verifying_key().to_bytes();
        let mut message = Vec::with_capacity(40);
        message.extend_from_slice(&device_public);
        message.extend_from_slice(&now_ms.to_le_bytes());
        let signature = account.signing.sign(&message).to_bytes();
        let cert = DeviceCertificate {
            device_public,
            created_at_ms: now_ms,
            signature,
        };
        store
            .put(DEVICE_SECRET_NAME, &secret_arr)
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        store
            .put(DEVICE_CERT_NAME, &encode_device_cert(&cert))
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let _ = fs::remove_file(&identity_path);
        (signing, cert)
    } else {
        let device = new_device(&account, now_ms);
        store
            .put(DEVICE_SECRET_NAME, &device.signing.to_bytes())
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        store
            .put(DEVICE_CERT_NAME, &encode_device_cert(&device.certificate))
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        (device.signing, device.certificate)
    };

    if let Some(p) = phrase.filter(|_| save_key) {
        store_account_phrase(store, p).map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    }

    Ok(VaultCryptoState {
        account_signing: account.signing.clone(),
        wrap_key: account.wrap_key,
        device_signing,
        device_cert,
        space_keys: Mutex::new(HashMap::new()),
        generated_phrase_notice,
        session_phrase: phrase.filter(|_| !save_key).cloned(),
        held_phrase: std::sync::OnceLock::new(),
    })
}

pub fn heads_digest(heads: &[[u8; 32]]) -> [u8; 32] {
    let mut sorted = heads.to_vec();
    sorted.sort();
    let mut hasher = blake3::Hasher::new();
    for h in &sorted {
        hasher.update(h);
    }
    *hasher.finalize().as_bytes()
}

pub fn verify_envelope_signature(env: &Envelope) -> Result<(), VaultError> {
    let pk_bytes = hex::decode(&env.actor)
        .map_err(|e| VaultError::InvalidInput(format!("bad actor hex: {e}")))?;
    let pk_arr: [u8; 32] = pk_bytes
        .try_into()
        .map_err(|_| VaultError::InvalidInput("actor public key must be 32 bytes".into()))?;
    let verifying = VerifyingKey::from_bytes(&pk_arr)
        .map_err(|e| VaultError::InvalidInput(format!("bad verifying key: {e}")))?;
    let sig_arr: [u8; 64] = env
        .signature
        .as_slice()
        .try_into()
        .map_err(|_| VaultError::InvalidInput("signature must be 64 bytes".into()))?;
    let sig = Signature::from_bytes(&sig_arr);
    let msg = signature_message(&env.hash, &env.space_id, &env.object_id);
    verifying
        .verify(&msg, &sig)
        .map_err(|_| VaultError::InvalidInput("envelope signature verification failed".into()))
}
