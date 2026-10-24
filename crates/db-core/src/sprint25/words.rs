//! Recovery words for `SHL.SET.220.202.DSK`.
//!
//! 256 words, each a head plus a tail, so one word encodes one secret byte.
//! The 33rd word is a BLAKE3 checksum. The list is original to Central.

use crate::vault::VaultError;

const HEADS: [&str; 16] = [
    "al", "be", "co", "da", "el", "fa", "go", "ha", "in", "jo", "ka", "lu", "mo", "na", "or", "pi",
];
const TAILS: [&str; 16] = [
    "ba", "ce", "di", "fo", "gu", "he", "ix", "ja", "ke", "lo", "mu", "ne", "ox", "pa", "ri", "so",
];

pub(crate) fn word(index: u8) -> String {
    let index = usize::from(index);
    format!("{}{}", HEADS[index / 16], TAILS[index % 16])
}

pub(crate) fn index_of(token: &str) -> Option<u8> {
    (0..=u8::MAX).find(|index| word(*index) == token)
}

pub(crate) fn phrase_for_secret(secret: &[u8; 32]) -> String {
    let mut words = Vec::with_capacity(33);
    for byte in secret {
        words.push(word(*byte));
    }
    let checksum = blake3::hash(secret).as_bytes()[0];
    words.push(word(checksum));
    words.join(" ")
}

pub(crate) fn secret_for_phrase(phrase: &str) -> Result<[u8; 32], VaultError> {
    let parts: Vec<&str> = phrase.split_whitespace().collect();
    if parts.len() != 33 {
        return Err(VaultError::InvalidInput(
            "recovery phrase must be 33 words".into(),
        ));
    }
    let mut secret = [0u8; 32];
    for (offset, token) in parts[..32].iter().enumerate() {
        secret[offset] = index_of(token)
            .ok_or_else(|| VaultError::InvalidInput(format!("unknown recovery word {token}")))?;
    }
    let checksum = blake3::hash(&secret).as_bytes()[0];
    let given = index_of(parts[32])
        .ok_or_else(|| VaultError::InvalidInput("unknown recovery checksum word".into()))?;
    if given != checksum {
        return Err(VaultError::InvalidInput(
            "recovery phrase checksum does not match".into(),
        ));
    }
    Ok(secret)
}

pub(crate) fn word_count(phrase: &str) -> usize {
    phrase.split_whitespace().count()
}
