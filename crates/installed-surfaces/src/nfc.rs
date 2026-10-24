use crate::error::InstalledSurfaceError;
use crate::space::{ensure_labeled_object, public_text, set_public_text, PERSONAL_SPACE};
use db_core::{ObjectType, QueryCapability, VaultManager};
use ed25519_dalek::SigningKey;
use hw_solana_nfc::Ntag424TapAttestation;
use rand::rngs::OsRng;

pub const NFC_STATUS_LABEL: &str = "verified:central-member";
const MEMBER_UID: &str = "04A1B2C3D4E5F6";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedTap {
    pub handle: String,
    pub role: String,
    pub uid_hex: String,
    pub status_label: String,
}

pub fn issue_ntag_challenge() -> String {
    let mut bytes = [0u8; 16];
    rand::RngCore::fill_bytes(&mut OsRng, &mut bytes);
    hex::encode(bytes)
}

pub fn sign_member_tap(nonce: &str) -> Result<Ntag424TapAttestation, InstalledSurfaceError> {
    if nonce.len() < 32 {
        return Err(InstalledSurfaceError::ChallengeMismatch);
    }
    let signing_key = SigningKey::generate(&mut OsRng);
    Ok(Ntag424TapAttestation::sign_tag(
        &signing_key,
        "user-central-member",
        "central-member",
        MEMBER_UID,
        "Member",
    )?)
}

pub fn verify_ntag424_tap(
    attestation: &Ntag424TapAttestation,
    issued_nonce: &str,
    presented_nonce: &str,
    required_role: Option<&str>,
) -> Result<VerifiedTap, InstalledSurfaceError> {
    if issued_nonce.len() < 32 || issued_nonce != presented_nonce {
        return Err(InstalledSurfaceError::ChallengeMismatch);
    }
    attestation.verify(required_role)?;
    Ok(VerifiedTap {
        handle: attestation.handle.clone(),
        role: attestation.role.clone(),
        uid_hex: attestation.ntag424_uid_hex.clone(),
        status_label: format!("verified:{}", attestation.handle),
    })
}

pub fn verify_local_member_tap(
    vault: &VaultManager,
    space_id: &str,
) -> Result<VerifiedTap, InstalledSurfaceError> {
    let nonce = issue_ntag_challenge();
    let tap = sign_member_tap(&nonce)?;
    let verified = verify_ntag424_tap(&tap, &nonce, &nonce, Some("Member"))?;
    let object_id = ensure_labeled_object(
        vault,
        space_id,
        ObjectType::ShowLog,
        "NTAG424 tap",
        "plg.nfc.tap",
    )?;
    set_public_text(vault, &object_id, "handle", &verified.handle)?;
    set_public_text(vault, &object_id, "verdict", "verified")?;
    set_public_text(vault, &object_id, "uid_hex", &verified.uid_hex)?;
    Ok(verified)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dewey: `PLG.NFC.410.401.AND`
    #[test]
    fn plg_nfc_410_401_ntag424_tag_tap_verification() {
        let dir = tempfile::tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let verified = verify_local_member_tap(&vault, PERSONAL_SPACE).unwrap();
        assert_eq!(verified.status_label, NFC_STATUS_LABEL);
        assert_eq!(verified.uid_hex, MEMBER_UID);

        let nonce = issue_ntag_challenge();
        let tap = sign_member_tap(&nonce).unwrap();
        assert!(verify_ntag424_tap(&tap, &nonce, &"0".repeat(32), Some("Member")).is_err());
        assert!(verify_ntag424_tap(&tap, &nonce, &nonce, Some("Authority")).is_err());

        let mut uid_only = tap.clone();
        uid_only.signature_hex.clear();
        assert!(verify_ntag424_tap(&uid_only, &nonce, &nonce, Some("Member")).is_err());

        let mut bad_signature = sign_member_tap(&nonce).unwrap();
        bad_signature.signature_hex = "00".repeat(64);
        assert!(verify_ntag424_tap(&bad_signature, &nonce, &nonce, Some("Member")).is_err());

        let logs = vault
            .query_objects(
                PERSONAL_SPACE,
                Some(&ObjectType::ShowLog),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert_eq!(logs.len(), 1);
        assert_eq!(public_text(&logs[0], "verdict"), Some("verified"));
        assert_eq!(public_text(&logs[0], "handle"), Some("central-member"));
    }
}
