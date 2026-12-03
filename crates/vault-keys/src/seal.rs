//! XChaCha20-Poly1305 sealing and shared key errors.

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use rand::RngCore;
use thiserror::Error;

/// Errors from phrase, derivation, sealing, or secret stores.
#[derive(Debug, Error)]
pub enum KeyError {
    #[error("invalid recovery phrase")]
    InvalidPhrase,
    #[error("cryptographic operation failed")]
    Crypto,
    #[error("sealed payload is truncated or malformed")]
    MalformedSealed,
    #[error("authentication failed (wrong key, AAD, or tampered ciphertext)")]
    AuthFailed,
    #[error("secret store error: {0}")]
    Store(String),
    #[error("secret not found")]
    NotFound,
    #[error("invalid PIN")]
    InvalidPin,
}

/// Seal `plaintext` under `key` with associated data `aad`.
///
/// Output layout: 24-byte random nonce || ciphertext||tag.
pub fn seal(key: &[u8; 32], aad: &[u8], plaintext: &[u8]) -> Vec<u8> {
    let cipher = XChaCha20Poly1305::new(key.into());
    let mut nonce_bytes = [0u8; 24];
    rand::rngs::OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = XNonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(
            nonce,
            Payload {
                msg: plaintext,
                aad,
            },
        )
        .expect("XChaCha20-Poly1305 encrypt is infallible with valid lengths");
    let mut out = Vec::with_capacity(24 + ciphertext.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    out
}

/// Open a payload produced by [`seal`].
pub fn open(key: &[u8; 32], aad: &[u8], sealed: &[u8]) -> Result<Vec<u8>, KeyError> {
    if sealed.len() < 24 + 16 {
        return Err(KeyError::MalformedSealed);
    }
    let (nonce_bytes, ciphertext) = sealed.split_at(24);
    let cipher = XChaCha20Poly1305::new(key.into());
    let nonce = XNonce::from_slice(nonce_bytes);
    cipher
        .decrypt(
            nonce,
            Payload {
                msg: ciphertext,
                aad,
            },
        )
        .map_err(|_| KeyError::AuthFailed)
}
