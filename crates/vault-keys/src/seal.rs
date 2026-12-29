//! AES-256-GCM sealing and shared key errors.
//!
//! Several devices share a key, so one AES-GCM key with random 96-bit nonces could
//! repeat a nonce. Each message therefore gets its own key, derived from the shared
//! key and a random 192-bit nonce: XAES-256-GCM (<https://c2sp.org/XAES-256-GCM>).
//! Data sealed earlier with XChaCha20-Poly1305 still opens.

use aes::cipher::{BlockEncrypt, KeyInit as _};
use aes::Aes256;
use aes_gcm::{Aes256Gcm, Nonce};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use rand::RngCore;
use thiserror::Error;
use zeroize::Zeroize;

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
    #[error("the vault key is protected by a PIN or password")]
    Locked,
}

/// Start of a payload sealed with AES-256-GCM. Older payloads start with a random nonce.
const AES_MAGIC: &[u8; 4] = b"CAE1";
const NONCE_LEN: usize = 24;
const TAG_LEN: usize = 16;

/// Seal `plaintext` under `key` with associated data `aad`.
///
/// Output layout: `CAE1` || 24-byte random nonce || ciphertext||tag.
pub fn seal(key: &[u8; 32], aad: &[u8], plaintext: &[u8]) -> Vec<u8> {
    let mut nonce = [0u8; NONCE_LEN];
    rand::rngs::OsRng.fill_bytes(&mut nonce);
    let ciphertext = xaes_encrypt(key, &nonce, aad, plaintext);
    let mut out = Vec::with_capacity(AES_MAGIC.len() + NONCE_LEN + ciphertext.len());
    out.extend_from_slice(AES_MAGIC);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ciphertext);
    out
}

/// Open a payload produced by [`seal`], or by the XChaCha20-Poly1305 `seal` before it.
pub fn open(key: &[u8; 32], aad: &[u8], sealed: &[u8]) -> Result<Vec<u8>, KeyError> {
    if let Some(body) = sealed.strip_prefix(AES_MAGIC.as_slice()) {
        if body.len() >= NONCE_LEN + TAG_LEN {
            let (nonce, ciphertext) = body.split_at(NONCE_LEN);
            let nonce = nonce.try_into().map_err(|_| KeyError::MalformedSealed)?;
            if let Ok(plain) = xaes_decrypt(key, nonce, aad, ciphertext) {
                return Ok(plain);
            }
        }
    }
    // An old nonce is random, so it could by chance start like the marker.
    open_xchacha(key, aad, sealed)
}

/// True for a payload [`seal`] made, not one from before AES-256-GCM.
pub fn is_aes_sealed(sealed: &[u8]) -> bool {
    sealed.len() >= AES_MAGIC.len() + NONCE_LEN + TAG_LEN && sealed.starts_with(AES_MAGIC)
}

/// Seals the way Central did before AES-256-GCM. For tests of old data only.
#[doc(hidden)]
pub fn seal_legacy_for_test(key: &[u8; 32], aad: &[u8], plaintext: &[u8]) -> Vec<u8> {
    let mut nonce = [0u8; NONCE_LEN];
    rand::rngs::OsRng.fill_bytes(&mut nonce);
    let ct = XChaCha20Poly1305::new(key.into())
        .encrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: plaintext,
                aad,
            },
        )
        .expect("encrypt");
    let mut out = nonce.to_vec();
    out.extend_from_slice(&ct);
    out
}

fn open_xchacha(key: &[u8; 32], aad: &[u8], sealed: &[u8]) -> Result<Vec<u8>, KeyError> {
    if sealed.len() < NONCE_LEN + TAG_LEN {
        return Err(KeyError::MalformedSealed);
    }
    let (nonce, ciphertext) = sealed.split_at(NONCE_LEN);
    XChaCha20Poly1305::new(key.into())
        .decrypt(
            XNonce::from_slice(nonce),
            Payload {
                msg: ciphertext,
                aad,
            },
        )
        .map_err(|_| KeyError::AuthFailed)
}

/// The AES-256-GCM key of one message, from the shared key and the first 12 nonce bytes:
/// a NIST SP 800-108 counter-mode KDF over AES-CMAC.
fn xaes_message_key(key: &[u8; 32], nonce: &[u8; NONCE_LEN]) -> [u8; 32] {
    let aes = Aes256::new(key.into());
    let mut l = [0u8; 16];
    aes.encrypt_block((&mut l).into());
    let doubled = u128::from_be_bytes(l) << 1;
    let k1 = if l[0] & 0x80 == 0 {
        doubled
    } else {
        doubled ^ 0x87
    };
    let mut out = [0u8; 32];
    for (counter, half) in (1u8..).zip(out.chunks_exact_mut(16)) {
        let mut block = [0u8; 16];
        block[..4].copy_from_slice(&[0, counter, b'X', 0]);
        block[4..].copy_from_slice(&nonce[..12]);
        let mut block = (u128::from_be_bytes(block) ^ k1).to_be_bytes();
        aes.encrypt_block((&mut block).into());
        half.copy_from_slice(&block);
    }
    out
}

fn xaes_encrypt(key: &[u8; 32], nonce: &[u8; NONCE_LEN], aad: &[u8], msg: &[u8]) -> Vec<u8> {
    let mut message_key = xaes_message_key(key, nonce);
    let cipher = Aes256Gcm::new((&message_key).into());
    message_key.zeroize();
    cipher
        .encrypt(Nonce::from_slice(&nonce[12..]), Payload { msg, aad })
        .expect("AES-256-GCM encrypt is infallible with valid lengths")
}

fn xaes_decrypt(
    key: &[u8; 32],
    nonce: &[u8; NONCE_LEN],
    aad: &[u8],
    msg: &[u8],
) -> Result<Vec<u8>, KeyError> {
    let mut message_key = xaes_message_key(key, nonce);
    let cipher = Aes256Gcm::new((&message_key).into());
    message_key.zeroize();
    cipher
        .decrypt(Nonce::from_slice(&nonce[12..]), Payload { msg, aad })
        .map_err(|_| KeyError::AuthFailed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The test vectors of <https://c2sp.org/XAES-256-GCM>.
    #[test]
    fn xaes_256_gcm_matches_the_published_vectors() {
        let nonce = b"ABCDEFGHIJKLMNOPQRSTUVWX";
        for (key, aad, expected) in [
            (
                [1u8; 32],
                &b""[..],
                "ce546ef63c9cc60765923609b33a9a1974e96e52daf2fcf7075e2271",
            ),
            (
                [3u8; 32],
                &b"c2sp.org/XAES-256-GCM"[..],
                "986ec1832593df5443a179437fd083bf3fdb41abd740a21f71eb769d",
            ),
        ] {
            let sealed = xaes_encrypt(&key, nonce, aad, b"XAES-256-GCM");
            assert_eq!(hex::encode(sealed), expected);
        }
    }

    #[test]
    fn opens_new_and_old_payloads_and_refuses_tampering() {
        let key = [7u8; 32];
        let sealed = seal(&key, b"aad", b"words");
        assert!(is_aes_sealed(&sealed));
        assert_eq!(open(&key, b"aad", &sealed).unwrap(), b"words");
        assert!(open(&key, b"other", &sealed).is_err());
        assert!(open(&[8u8; 32], b"aad", &sealed).is_err());
        let mut tampered = sealed.clone();
        *tampered.last_mut().unwrap() ^= 1;
        assert!(open(&key, b"aad", &tampered).is_err());

        // As the XChaCha20-Poly1305 `seal` wrote it.
        let nonce = [9u8; NONCE_LEN];
        let mut old = nonce.to_vec();
        old.extend(
            XChaCha20Poly1305::new((&key).into())
                .encrypt(
                    XNonce::from_slice(&nonce),
                    Payload {
                        msg: b"words",
                        aad: b"aad",
                    },
                )
                .unwrap(),
        );
        assert!(!is_aes_sealed(&old));
        assert_eq!(open(&key, b"aad", &old).unwrap(), b"words");
    }
}
