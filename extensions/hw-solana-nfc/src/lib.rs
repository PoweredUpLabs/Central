use db_core::types::{ExtensionCapabilityManifest, ObjectType};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum NfcVerifyError {
    #[error("invalid hex encoding: {0}")]
    Hex(#[from] hex::FromHexError),
    #[error("invalid NTAG424 UID length (expected 7 bytes / 14 hex chars, got {0})")]
    InvalidUidLength(usize),
    #[error("NTAG424 hardware signature verification failed: {0}")]
    InvalidSignature(String),
    #[error("insufficient community role '{role}' for required gate policy '{required}'")]
    InsufficientRole { role: String, required: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ntag424TapAttestation {
    pub user_id: String,
    pub handle: String,
    pub ntag424_uid_hex: String,
    pub authority_pubkey_hex: String,
    pub signature_hex: String,
    pub role: String,
}

impl Ntag424TapAttestation {
    pub fn sign_tag(
        authority_signing_key: &SigningKey,
        user_id: impl Into<String>,
        handle: impl Into<String>,
        ntag424_uid_hex: impl Into<String>,
        role: impl Into<String>,
    ) -> Result<Self, NfcVerifyError> {
        let user_id = user_id.into();
        let handle = handle.into();
        let ntag424_uid_hex = ntag424_uid_hex.into();
        let role = role.into();

        let uid_bytes = hex::decode(&ntag424_uid_hex)?;
        if uid_bytes.len() != 7 {
            return Err(NfcVerifyError::InvalidUidLength(uid_bytes.len()));
        }

        let payload = Self::canonical_payload(&user_id, &handle, &ntag424_uid_hex, &role);
        let sig: Signature = authority_signing_key.sign(payload.as_bytes());

        Ok(Self {
            user_id,
            handle,
            ntag424_uid_hex,
            authority_pubkey_hex: hex::encode(authority_signing_key.verifying_key().to_bytes()),
            signature_hex: hex::encode(sig.to_bytes()),
            role,
        })
    }

    pub fn verify(&self, required_min_role: Option<&str>) -> Result<(), NfcVerifyError> {
        let uid_bytes = hex::decode(&self.ntag424_uid_hex)?;
        if uid_bytes.len() != 7 {
            return Err(NfcVerifyError::InvalidUidLength(uid_bytes.len()));
        }

        let pub_bytes = hex::decode(&self.authority_pubkey_hex)?;
        let pub_arr: [u8; 32] = pub_bytes
            .try_into()
            .map_err(|_| NfcVerifyError::InvalidSignature("pubkey must be 32 bytes".into()))?;
        let verifying_key = VerifyingKey::from_bytes(&pub_arr)
            .map_err(|e| NfcVerifyError::InvalidSignature(e.to_string()))?;

        let sig_bytes = hex::decode(&self.signature_hex)?;
        let sig_arr: [u8; 64] = sig_bytes
            .try_into()
            .map_err(|_| NfcVerifyError::InvalidSignature("signature must be 64 bytes".into()))?;
        let signature = Signature::from_bytes(&sig_arr);

        let payload = Self::canonical_payload(
            &self.user_id,
            &self.handle,
            &self.ntag424_uid_hex,
            &self.role,
        );
        verifying_key
            .verify(payload.as_bytes(), &signature)
            .map_err(|e| NfcVerifyError::InvalidSignature(e.to_string()))?;

        if let Some(required) = required_min_role {
            if role_rank(&self.role) < role_rank(required) {
                return Err(NfcVerifyError::InsufficientRole {
                    role: self.role.clone(),
                    required: required.to_string(),
                });
            }
        }

        Ok(())
    }

    fn canonical_payload(user_id: &str, handle: &str, uid_hex: &str, role: &str) -> String {
        format!("subterra:ntag424:v1:{user_id}:{handle}:{uid_hex}:{role}")
    }
}

fn role_rank(role: &str) -> u8 {
    match role {
        "Authority" => 4,
        "Crew" => 3,
        "Artist" => 2,
        "Member" => 1,
        _ => 0,
    }
}

pub fn capability_manifest() -> ExtensionCapabilityManifest {
    ExtensionCapabilityManifest {
        extension_id: "hw-solana-nfc".to_string(),
        name: "NTAG424 NFC Hardware Verifier & Solana cNFT Gate".to_string(),
        version: "0.1.0".to_string(),
        is_connector: false,
        wasm_cid: None,
        allowed_read_types: vec![ObjectType::User, ObjectType::EventTicket],
        allowed_emit_types: vec![ObjectType::ShowLog],
        allowed_domains: vec!["api.mainnet-beta.solana.com".to_string()],
        required_packs: Vec::new(),
        required_ucan_capabilities: vec!["hw/nfc".to_string(), "object/write".to_string()],
    }
}
