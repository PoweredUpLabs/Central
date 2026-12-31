//! Central Network identity derived from the vault key (`ENG.NET.110.201.COR`).
//!
//! The vault ID and network signing key are HKDF labels over the phrase-derived wrap key.
//! The recovery phrase and wrap key never leave the device; only the vault ID and
//! signatures over registration payloads go to the registry.

use ed25519_dalek::SigningKey;
use zeroize::Zeroize;

use crate::derive::derive_account;
use crate::derive::hkdf_32;
use crate::phrase::Phrase;

const NETWORK_VAULT_ID_INFO: &[u8] = b"central/network/vault-id/v1";
const NETWORK_SIGNING_INFO: &[u8] = b"central/network/signing/v1";

/// One-way vault ID for Central Network (hex-encoded 32 bytes).
pub fn derive_network_vault_id_from_wrap_key(wrap_key: &[u8; 32]) -> String {
    hex::encode(hkdf_32(wrap_key, NETWORK_VAULT_ID_INFO))
}

/// Ed25519 key used only to sign Central Network registration and publish requests.
pub fn derive_network_signing_from_wrap_key(wrap_key: &[u8; 32]) -> SigningKey {
    let mut secret = hkdf_32(wrap_key, NETWORK_SIGNING_INFO);
    let signing = SigningKey::from_bytes(&secret);
    secret.zeroize();
    signing
}

/// Derive the network vault ID from a recovery phrase (tests and tooling).
pub fn derive_network_vault_id(phrase: &Phrase) -> String {
    let account = derive_account(phrase);
    derive_network_vault_id_from_wrap_key(&account.wrap_key)
}

/// Derive the network signing key from a recovery phrase (tests and tooling).
pub fn derive_network_signing_key(phrase: &Phrase) -> SigningKey {
    let account = derive_account(phrase);
    derive_network_signing_from_wrap_key(&account.wrap_key)
}
