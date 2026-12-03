use crate::error::InstalledSurfaceError;
use rand::RngCore;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealedSecret {
    pub nonce_hex: String,
    pub ciphertext_hex: String,
    pub mac_hex: String,
}

impl SealedSecret {
    pub fn pack(&self) -> String {
        format!(
            "{}.{}.{}",
            self.nonce_hex, self.ciphertext_hex, self.mac_hex
        )
    }

    pub fn unpack(packed: &str) -> Result<Self, InstalledSurfaceError> {
        let mut parts = packed.split('.');
        let nonce_hex = parts.next().unwrap_or("");
        let ciphertext_hex = parts.next().unwrap_or("");
        let mac_hex = parts.next().unwrap_or("");
        if parts.next().is_some()
            || nonce_hex.len() != 64
            || mac_hex.len() != 64
            || ciphertext_hex.is_empty()
            || !ciphertext_hex.len().is_multiple_of(2)
        {
            return Err(InstalledSurfaceError::InvalidSeal);
        }
        Ok(Self {
            nonce_hex: nonce_hex.to_string(),
            ciphertext_hex: ciphertext_hex.to_string(),
            mac_hex: mac_hex.to_string(),
        })
    }
}

pub fn seal_connector_secret(
    key_material: &str,
    purpose: &str,
    plaintext: &str,
) -> Result<SealedSecret, InstalledSurfaceError> {
    if plaintext.is_empty() {
        return Err(InstalledSurfaceError::EmptySecret);
    }
    let mut nonce = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut nonce);
    let key = derive_key(key_material, purpose);
    let cipher = xor_keystream(&key, &nonce, plaintext.as_bytes());
    let mac_hex = mac_hex(&key, &nonce, &cipher);
    Ok(SealedSecret {
        nonce_hex: hex::encode(nonce),
        ciphertext_hex: hex::encode(cipher),
        mac_hex,
    })
}

pub fn open_connector_secret(
    key_material: &str,
    purpose: &str,
    sealed: &SealedSecret,
) -> Result<String, InstalledSurfaceError> {
    let nonce = hex::decode(&sealed.nonce_hex).map_err(|_| InstalledSurfaceError::InvalidSeal)?;
    let cipher =
        hex::decode(&sealed.ciphertext_hex).map_err(|_| InstalledSurfaceError::InvalidSeal)?;
    if nonce.len() != 32 {
        return Err(InstalledSurfaceError::InvalidSeal);
    }
    let key = derive_key(key_material, purpose);
    let expected = mac_hex(&key, &nonce, &cipher);
    if expected != sealed.mac_hex {
        return Err(InstalledSurfaceError::InvalidSeal);
    }
    let plain = xor_keystream(&key, &nonce, &cipher);
    String::from_utf8(plain).map_err(|_| InstalledSurfaceError::InvalidSeal)
}

fn derive_key(key_material: &str, purpose: &str) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"central.installed-surfaces.seal.v1\0");
    hasher.update(key_material.as_bytes());
    hasher.update(b"\0");
    hasher.update(purpose.as_bytes());
    *hasher.finalize().as_bytes()
}

fn mac_hex(key: &[u8; 32], nonce: &[u8], cipher: &[u8]) -> String {
    let mut hasher = blake3::Hasher::new_keyed(key);
    hasher.update(nonce);
    hasher.update(cipher);
    hasher.finalize().to_hex().to_string()
}

fn xor_keystream(key: &[u8; 32], nonce: &[u8], input: &[u8]) -> Vec<u8> {
    let mut stream = Vec::with_capacity(input.len());
    let mut counter: u32 = 0;
    while stream.len() < input.len() {
        let mut block_input = Vec::with_capacity(nonce.len() + 4);
        block_input.extend_from_slice(nonce);
        block_input.extend_from_slice(&counter.to_le_bytes());
        let block = blake3::keyed_hash(key, &block_input);
        stream.extend_from_slice(block.as_bytes());
        counter += 1;
    }
    stream.truncate(input.len());
    input
        .iter()
        .zip(stream)
        .map(|(byte, mask)| byte ^ mask)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_roundtrip_hides_plaintext() {
        let sealed =
            seal_connector_secret("vault-key", "plg.bnk", "central-bank-setup-token").unwrap();
        assert!(!sealed.pack().contains("central-bank-setup-token"));
        let opened = open_connector_secret("vault-key", "plg.bnk", &sealed).unwrap();
        assert_eq!(opened, "central-bank-setup-token");
        let mut tampered = sealed.clone();
        let flipped = if tampered.ciphertext_hex.starts_with('a') {
            format!("b{}", &tampered.ciphertext_hex[1..])
        } else {
            format!("a{}", &tampered.ciphertext_hex[1..])
        };
        tampered.ciphertext_hex = flipped;
        assert!(open_connector_secret("vault-key", "plg.bnk", &tampered).is_err());
    }
}
