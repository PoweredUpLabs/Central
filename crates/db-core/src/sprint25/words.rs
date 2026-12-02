//! Recovery words for `SHL.SET.220.202.DSK` — BIP-39 via `vault_keys::Phrase` (D3).

use vault_keys::Phrase;

use crate::vault::VaultError;

/// Encode a 32-byte secret as a 12-word BIP-39 phrase.
///
/// Only the first 16 bytes are used as BIP-39 entropy (128-bit / 12 words).
/// Sprint 42 account identity uses the phrase → seed → HKDF path; this helper
/// remains for the sprint-25 recovery proof surface that still starts from a
/// device secret on disk during migration.
pub(crate) fn phrase_for_secret(secret: &[u8; 32]) -> String {
    let mut entropy = [0u8; 16];
    entropy.copy_from_slice(&secret[..16]);
    let mnemonic = bip39::Mnemonic::from_entropy_in(bip39::Language::English, &entropy)
        .expect("16-byte entropy yields a valid BIP-39 mnemonic");
    mnemonic.to_string()
}

/// Decode a BIP-39 phrase back to a 32-byte secret (entropy padded with zeros).
pub(crate) fn secret_for_phrase(phrase: &str) -> Result<[u8; 32], VaultError> {
    let parsed = Phrase::parse(phrase).map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let mnemonic = bip39::Mnemonic::parse_in_normalized(bip39::Language::English, &parsed.words())
        .map_err(|_| VaultError::InvalidInput("invalid recovery phrase".into()))?;
    let entropy = mnemonic.to_entropy();
    if entropy.len() != 16 {
        return Err(VaultError::InvalidInput(
            "recovery phrase must be 12 words (128-bit)".into(),
        ));
    }
    let mut secret = [0u8; 32];
    secret[..16].copy_from_slice(&entropy);
    Ok(secret)
}

pub(crate) fn word_count(phrase: &str) -> usize {
    phrase.split_whitespace().count()
}
