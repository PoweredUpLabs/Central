//! Enrolment and challenge-response authentication for the sync node.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::RngCore;
use vault_keys::{verify_device, DeviceCertificate};

use crate::store::NodeStore;
use crate::NodeError;

const CHALLENGE_TTL: Duration = Duration::from_secs(120);

#[derive(Debug, Clone)]
pub struct PendingChallenge {
    pub nonce: [u8; 32],
    pub created: Instant,
}

pub struct NodeAuth {
    pub signing: SigningKey,
    challenges: Mutex<HashMap<[u8; 32], Instant>>,
}

impl NodeAuth {
    pub fn load_or_create(data_dir: &std::path::Path) -> Result<Self, NodeError> {
        std::fs::create_dir_all(data_dir)?;
        let key_path = data_dir.join("node.key");
        let signing = if key_path.exists() {
            let bytes = std::fs::read(&key_path)?;
            let arr: [u8; 32] = bytes
                .as_slice()
                .try_into()
                .map_err(|_| NodeError::Auth("node.key must be 32 bytes".into()))?;
            SigningKey::from_bytes(&arr)
        } else {
            let mut sk = [0u8; 32];
            rand::rngs::OsRng.fill_bytes(&mut sk);
            let signing = SigningKey::from_bytes(&sk);
            std::fs::write(&key_path, sk)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600));
            }
            signing
        };
        Ok(Self {
            signing,
            challenges: Mutex::new(HashMap::new()),
        })
    }

    pub fn public_key_bytes(&self) -> [u8; 32] {
        self.signing.verifying_key().to_bytes()
    }

    pub fn public_key_hex(&self) -> String {
        hex::encode(self.public_key_bytes())
    }

    pub fn issue_challenge(&self) -> [u8; 32] {
        let mut nonce = [0u8; 32];
        rand::rngs::OsRng.fill_bytes(&mut nonce);
        if let Ok(mut map) = self.challenges.lock() {
            map.retain(|_, t| t.elapsed() < CHALLENGE_TTL);
            map.insert(nonce, Instant::now());
        }
        nonce
    }

    pub fn take_challenge(&self, nonce: &[u8; 32]) -> bool {
        let Ok(mut map) = self.challenges.lock() else {
            return false;
        };
        map.retain(|_, t| t.elapsed() < CHALLENGE_TTL);
        map.remove(nonce).is_some()
    }

    /// Verify enrolment, device certificate, and challenge signature.
    pub fn verify_device_auth(
        &self,
        store: &NodeStore,
        account_public: &[u8; 32],
        device_cert_bytes: &[u8],
        nonce: &[u8; 32],
        signature: &[u8],
        consume_challenge: bool,
    ) -> Result<(), NodeError> {
        if !store.is_enrolled(account_public)? {
            return Err(NodeError::Auth("account is not enrolled".into()));
        }
        let cert = decode_device_cert(device_cert_bytes)?;
        let account_vk = VerifyingKey::from_bytes(account_public)
            .map_err(|e| NodeError::Auth(format!("bad account key: {e}")))?;
        verify_device(&account_vk, &cert)
            .map_err(|_| NodeError::Auth("device certificate invalid".into()))?;

        if consume_challenge && !self.take_challenge(nonce) {
            return Err(NodeError::Auth("unknown or expired challenge".into()));
        }

        let device_vk = VerifyingKey::from_bytes(&cert.device_public)
            .map_err(|e| NodeError::Auth(format!("bad device key: {e}")))?;
        let sig_arr: [u8; 64] = signature
            .try_into()
            .map_err(|_| NodeError::Auth("signature must be 64 bytes".into()))?;
        let sig = Signature::from_bytes(&sig_arr);
        device_vk
            .verify(nonce, &sig)
            .map_err(|_| NodeError::Auth("challenge signature invalid".into()))?;
        Ok(())
    }

    pub fn sign(&self, msg: &[u8]) -> [u8; 64] {
        self.signing.sign(msg).to_bytes()
    }
}

pub fn decode_device_cert(bytes: &[u8]) -> Result<DeviceCertificate, NodeError> {
    if bytes.len() != 104 {
        return Err(NodeError::Auth(
            "device certificate must be 104 bytes".into(),
        ));
    }
    let mut device_public = [0u8; 32];
    device_public.copy_from_slice(&bytes[..32]);
    let created_at_ms = i64::from_le_bytes(bytes[32..40].try_into().unwrap());
    let mut signature = [0u8; 64];
    signature.copy_from_slice(&bytes[40..104]);
    Ok(DeviceCertificate {
        device_public,
        created_at_ms,
        signature,
    })
}

/// HTTP auth material carried on protected routes.
#[derive(Debug, Clone)]
pub struct HttpAuth {
    pub account_public: [u8; 32],
    pub device_cert: Vec<u8>,
    pub nonce: [u8; 32],
    pub signature: Vec<u8>,
}

impl HttpAuth {
    pub fn from_headers(
        account_hex: Option<&str>,
        cert_hex: Option<&str>,
        nonce_hex: Option<&str>,
        sig_hex: Option<&str>,
    ) -> Result<Self, NodeError> {
        let account_public =
            parse_hex32(account_hex.ok_or_else(|| NodeError::Auth("missing account".into()))?)?;
        let device_cert =
            hex::decode(cert_hex.ok_or_else(|| NodeError::Auth("missing cert".into()))?)
                .map_err(|e| NodeError::Auth(e.to_string()))?;
        let nonce =
            parse_hex32(nonce_hex.ok_or_else(|| NodeError::Auth("missing challenge".into()))?)?;
        let signature =
            hex::decode(sig_hex.ok_or_else(|| NodeError::Auth("missing signature".into()))?)
                .map_err(|e| NodeError::Auth(e.to_string()))?;
        Ok(Self {
            account_public,
            device_cert,
            nonce,
            signature,
        })
    }
}

fn parse_hex32(s: &str) -> Result<[u8; 32], NodeError> {
    let bytes = hex::decode(s).map_err(|e| NodeError::Auth(e.to_string()))?;
    bytes
        .as_slice()
        .try_into()
        .map_err(|_| NodeError::Auth("expected 32-byte hex".into()))
}
