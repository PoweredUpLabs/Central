//! BIP-39 12-word recovery phrase.

use std::fmt;

use bip39::{Language, Mnemonic};
use rand::RngCore;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::KeyError;

/// Zeroizing BIP-39 mnemonic (12 English words from 128 bits of entropy).
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct Phrase(String);

impl Phrase {
    /// Generate a new 12-word phrase from local OS entropy.
    pub fn generate() -> Phrase {
        let mut entropy = [0u8; 16];
        rand::rngs::OsRng.fill_bytes(&mut entropy);
        let mnemonic = Mnemonic::from_entropy_in(Language::English, &entropy)
            .expect("128-bit entropy always yields a valid BIP-39 mnemonic");
        entropy.zeroize();
        Phrase(mnemonic.to_string())
    }

    /// Parse and checksum-validate a space-separated phrase.
    pub fn parse(words: &str) -> Result<Phrase, KeyError> {
        let mnemonic = Mnemonic::parse_in_normalized(Language::English, words.trim())
            .map_err(|_| KeyError::InvalidPhrase)?;
        if mnemonic.word_count() != 12 {
            return Err(KeyError::InvalidPhrase);
        }
        Ok(Phrase(mnemonic.to_string()))
    }

    /// Return the space-separated words (caller must treat as secret).
    pub fn words(&self) -> String {
        self.0.clone()
    }

    pub(crate) fn mnemonic(&self) -> Result<Mnemonic, KeyError> {
        Mnemonic::parse_in_normalized(Language::English, &self.0)
            .map_err(|_| KeyError::InvalidPhrase)
    }
}

impl fmt::Debug for Phrase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<redacted>")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_bip39_vector_128_bit() {
        // BIP-39 official vector: 128 zero bits → 12 abandon…about
        let entropy = [0u8; 16];
        let mnemonic = Mnemonic::from_entropy_in(Language::English, &entropy).unwrap();
        assert_eq!(
            mnemonic.to_string(),
            "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"
        );
        let phrase = Phrase::parse(&mnemonic.to_string()).unwrap();
        assert_eq!(phrase.words().split_whitespace().count(), 12);
    }
}
