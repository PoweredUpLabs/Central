//! A secret wrapped under a PIN or password (CNTRL-B-027).
//!
//! Layout: `CWK1` || m_kib(4) || t(4) || p(4) || salt(16) || sealed secret (AES-256-GCM).
//! The wrapping key comes from Argon2id, so a copied envelope has to be guessed
//! offline: a short PIN is weak, a password is strong. The cost parameters are stored,
//! so they can be raised later and old envelopes still open.
//!
//! Platform stores (Windows Credential Manager, macOS Keychain, Linux Secret Service,
//! and later Android Keystore, iOS Keychain or a passkey) only have to hold these
//! bytes, or the plain key when no PIN is set: they implement [`SecretStore`](crate::SecretStore).

use argon2::{Algorithm, Argon2, Params, Version};
use rand::RngCore;
use zeroize::Zeroizing;

use crate::seal::{open, seal, KeyError};

const MAGIC: &[u8; 4] = b"CWK1";
const AAD: &[u8] = b"central/wrapped-key/v1";
const HEADER_LEN: usize = 4 + 12 + 16;
/// 64 MiB, 3 passes: stronger than the PIN verifier, since this protects the key itself.
const M_KIB: u32 = 64 * 1024;
const T_COST: u32 = 3;
const P_COST: u32 = 1;
/// Refuse parameters from a damaged or hostile envelope that would exhaust memory.
const MAX_M_KIB: u32 = 1024 * 1024;
const MAX_T_COST: u32 = 16;

fn derive(
    password: &str,
    m: u32,
    t: u32,
    p: u32,
    salt: &[u8],
) -> Result<Zeroizing<[u8; 32]>, KeyError> {
    if password.is_empty() {
        return Err(KeyError::InvalidPin);
    }
    let params = Params::new(m, t, p, Some(32)).map_err(|_| KeyError::MalformedSealed)?;
    let mut key = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), salt, key.as_mut())
        .map_err(|_| KeyError::Crypto)?;
    Ok(key)
}

/// Wraps `secret` under `password`.
pub fn wrap_with_password(password: &str, secret: &[u8]) -> Result<Vec<u8>, KeyError> {
    let mut salt = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut salt);
    let key = derive(password, M_KIB, T_COST, P_COST, &salt)?;
    let sealed = seal(&key, AAD, secret);
    let mut out = Vec::with_capacity(HEADER_LEN + sealed.len());
    out.extend_from_slice(MAGIC);
    for n in [M_KIB, T_COST, P_COST] {
        out.extend_from_slice(&n.to_le_bytes());
    }
    out.extend_from_slice(&salt);
    out.extend_from_slice(&sealed);
    Ok(out)
}

/// True when `bytes` is an envelope made by [`wrap_with_password`].
pub fn is_password_wrapped(bytes: &[u8]) -> bool {
    bytes.len() > HEADER_LEN && bytes.starts_with(MAGIC)
}

/// Opens an envelope. A wrong password gives [`KeyError::AuthFailed`].
pub fn unwrap_with_password(
    password: &str,
    wrapped: &[u8],
) -> Result<Zeroizing<Vec<u8>>, KeyError> {
    if !is_password_wrapped(wrapped) {
        return Err(KeyError::MalformedSealed);
    }
    let word = |i: usize| u32::from_le_bytes(wrapped[4 + 4 * i..8 + 4 * i].try_into().unwrap());
    let (m, t, p) = (word(0), word(1), word(2));
    if m > MAX_M_KIB || t > MAX_T_COST || m < 8 || t == 0 || p == 0 || p > 16 {
        return Err(KeyError::MalformedSealed);
    }
    let key = derive(password, m, t, p, &wrapped[16..32])?;
    open(&key, AAD, &wrapped[HEADER_LEN..]).map(Zeroizing::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_rejects_a_wrong_password() {
        let wrapped = wrap_with_password("correct horse", b"vault key words").unwrap();
        assert!(is_password_wrapped(&wrapped));
        assert!(!wrapped.windows(5).any(|w| w == b"vault"));
        let plain = unwrap_with_password("correct horse", &wrapped).unwrap();
        assert_eq!(plain.as_slice(), b"vault key words");
        assert!(matches!(
            unwrap_with_password("wrong", &wrapped),
            Err(KeyError::AuthFailed)
        ));
    }

    #[test]
    fn refuses_empty_passwords_and_hostile_parameters() {
        assert!(wrap_with_password("", b"x").is_err());
        let mut wrapped = wrap_with_password("pw", b"x").unwrap();
        wrapped[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(unwrap_with_password("pw", &wrapped).is_err());
        assert!(unwrap_with_password("pw", b"CWK1").is_err());
    }
}
