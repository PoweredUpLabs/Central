//! Account, device, and space key derivation.

use std::fmt;

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use hkdf::Hkdf;
use rand::RngCore;
use sha2::Sha256;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::phrase::Phrase;
use crate::seal::{open, seal, KeyError};

const ACCOUNT_INFO: &[u8] = b"central/account/v1";
const WRAP_INFO: &[u8] = b"central/wrap/v1";
const SPACE_WRAP_AAD: &[u8] = b"central/space-keys/v1";

/// Account signing key plus symmetric wrap key derived from a phrase.
pub struct AccountKeys {
    pub signing: SigningKey,
    pub wrap_key: [u8; 32],
}

impl Drop for AccountKeys {
    fn drop(&mut self) {
        self.wrap_key.zeroize();
        // SigningKey zeroizes on drop via ed25519-dalek.
    }
}

impl fmt::Debug for AccountKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<redacted>")
    }
}

/// Device Ed25519 key certified by the account.
pub struct DeviceKey {
    pub signing: SigningKey,
    pub certificate: DeviceCertificate,
}

impl fmt::Debug for DeviceKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<redacted>")
    }
}

/// Account signature over `device_pub || created_at_ms` (LE i64).
#[derive(Clone)]
pub struct DeviceCertificate {
    pub device_public: [u8; 32],
    pub created_at_ms: i64,
    pub signature: [u8; 64],
}

impl fmt::Debug for DeviceCertificate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<redacted>")
    }
}

/// Per-space read and routing keys. `key_id` is the rotation hook (D2).
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct SpaceKeys {
    pub key_id: [u8; 8],
    pub read_key: [u8; 32],
    pub routing_key: [u8; 32],
}

impl fmt::Debug for SpaceKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<redacted>")
    }
}

/// Derive account identity and wrap key from a BIP-39 phrase (empty passphrase).
pub fn derive_account(phrase: &Phrase) -> AccountKeys {
    let mnemonic = phrase
        .mnemonic()
        .expect("Phrase values are checksum-validated");
    let mut seed = mnemonic.to_seed("");
    let account_secret = hkdf_32(&seed, ACCOUNT_INFO);
    let wrap_key = hkdf_32(&seed, WRAP_INFO);
    seed.zeroize();
    let signing = SigningKey::from_bytes(&account_secret);
    AccountKeys { signing, wrap_key }
}

/// Create a new device key and certify it with the account.
pub fn new_device(account: &AccountKeys, now_ms: i64) -> DeviceKey {
    let mut sk_bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut sk_bytes);
    let signing = SigningKey::from_bytes(&sk_bytes);
    sk_bytes.zeroize();
    let device_public = signing.verifying_key().to_bytes();
    let message = device_cert_message(&device_public, now_ms);
    let signature = account.signing.sign(&message).to_bytes();
    DeviceKey {
        signing,
        certificate: DeviceCertificate {
            device_public,
            created_at_ms: now_ms,
            signature,
        },
    }
}

/// Verify a device certificate against an account public key.
pub fn verify_device(
    account_public: &VerifyingKey,
    cert: &DeviceCertificate,
) -> Result<(), KeyError> {
    let message = device_cert_message(&cert.device_public, cert.created_at_ms);
    let signature = Signature::from_bytes(&cert.signature);
    account_public
        .verify(&message, &signature)
        .map_err(|_| KeyError::AuthFailed)
}

/// Mint random space read/routing keys with a BLAKE3 `key_id`.
pub fn new_space_keys() -> SpaceKeys {
    let mut read_key = [0u8; 32];
    let mut routing_key = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut read_key);
    rand::rngs::OsRng.fill_bytes(&mut routing_key);
    let key_id = space_key_id(&read_key, &routing_key);
    SpaceKeys {
        key_id,
        read_key,
        routing_key,
    }
}

/// Derive stable space keys from the account wrap key and space id.
///
/// Same phrase + space ⇒ same keys on every device, so sealed envelopes open
/// before the account-space space-record has been replicated.
pub fn derive_space_keys(account: &AccountKeys, space_id: &str) -> SpaceKeys {
    let mut read_info = b"central/space-read/v1/".to_vec();
    read_info.extend_from_slice(space_id.as_bytes());
    let mut routing_info = b"central/space-routing/v1/".to_vec();
    routing_info.extend_from_slice(space_id.as_bytes());
    let read_key = hkdf_32(&account.wrap_key, &read_info);
    let routing_key = hkdf_32(&account.wrap_key, &routing_info);
    let key_id = space_key_id(&read_key, &routing_key);
    SpaceKeys {
        key_id,
        read_key,
        routing_key,
    }
}

/// Reserved rotation hook (decision D2): mint a fresh space key set.
///
/// Callers wrap the result with [`wrap_space_keys`] and replace the stored blob.
/// Seals under the previous `key_id` remain bound to the old keys.
pub fn rotate_space_keys() -> SpaceKeys {
    new_space_keys()
}

/// Wrap space keys under the account wrap key.
pub fn wrap_space_keys(account: &AccountKeys, keys: &SpaceKeys) -> Vec<u8> {
    let mut plain = [0u8; 72];
    plain[..8].copy_from_slice(&keys.key_id);
    plain[8..40].copy_from_slice(&keys.read_key);
    plain[40..72].copy_from_slice(&keys.routing_key);
    let sealed = seal(&account.wrap_key, SPACE_WRAP_AAD, &plain);
    plain.zeroize();
    sealed
}

/// Unwrap space keys with the account wrap key.
pub fn unwrap_space_keys(account: &AccountKeys, wrapped: &[u8]) -> Result<SpaceKeys, KeyError> {
    let mut plain = open(&account.wrap_key, SPACE_WRAP_AAD, wrapped)?;
    if plain.len() != 72 {
        plain.zeroize();
        return Err(KeyError::MalformedSealed);
    }
    let mut key_id = [0u8; 8];
    let mut read_key = [0u8; 32];
    let mut routing_key = [0u8; 32];
    key_id.copy_from_slice(&plain[..8]);
    read_key.copy_from_slice(&plain[8..40]);
    routing_key.copy_from_slice(&plain[40..72]);
    plain.zeroize();
    let expected = space_key_id(&read_key, &routing_key);
    if expected != key_id {
        read_key.zeroize();
        routing_key.zeroize();
        return Err(KeyError::AuthFailed);
    }
    Ok(SpaceKeys {
        key_id,
        read_key,
        routing_key,
    })
}

pub(crate) fn hkdf_32(ikm: &[u8], info: &[u8]) -> [u8; 32] {
    let hk = Hkdf::<Sha256>::new(None, ikm);
    let mut okm = [0u8; 32];
    hk.expand(info, &mut okm)
        .expect("HKDF-SHA256 expand to 32 bytes");
    okm
}

fn device_cert_message(device_public: &[u8; 32], created_at_ms: i64) -> Vec<u8> {
    let mut message = Vec::with_capacity(40);
    message.extend_from_slice(device_public);
    message.extend_from_slice(&created_at_ms.to_le_bytes());
    message
}

fn space_key_id(read_key: &[u8; 32], routing_key: &[u8; 32]) -> [u8; 8] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(read_key);
    hasher.update(routing_key);
    let hash = hasher.finalize();
    let mut key_id = [0u8; 8];
    key_id.copy_from_slice(&hash.as_bytes()[..8]);
    key_id
}
