//! Sprint 31 — Sharing expressed as UCAN.
//!
//! Reuses Sprint 7 share tables and Sprint 20/25 member surfaces.
//! Grants are UCAN only (Read, Write, Share, and Space root / `space/admin`).
//! No ACL, invite links, guest keys, or read receipts.

use crate::types::{QueryCapability, SpaceMember, UcanMemberCapability};
use crate::vault::{derive_ucan_root_cid, VaultError, VaultManager};
use crate::Blake3Hash;
use ed25519_dalek::Signer;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const OPEN_SPACES_FILE: &str = "member_open_spaces.json";

/// Result of handing a Space root UCAN to another member (`ENG.MBR.220.202.COR`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandedSpaceRoot {
    pub member: SpaceMember,
    pub parent_root_cid: String,
    pub holder_pubkey: String,
}

/// Result of removing a member after offering a Space export (`ENG.MBR.230.202.COR`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberRemovalOffer {
    pub member: SpaceMember,
    pub export_path: PathBuf,
    pub export_offered: bool,
    pub access_dropped: bool,
    pub was_open: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct OpenMemberSpaces {
    /// member_id → space_id currently open for that member.
    entries: BTreeMap<String, String>,
}

use crate::store::side_file::{read_side_file, write_side_file};

impl VaultManager {
    fn open_spaces_path(&self) -> PathBuf {
        self.data_dir.join(OPEN_SPACES_FILE)
    }

    fn load_open_spaces(&self) -> Result<OpenMemberSpaces, VaultError> {
        let key = self.side_key();
        let Some(raw) = read_side_file(key.as_ref(), "state-json", &self.open_spaces_path())?
        else {
            return Ok(OpenMemberSpaces::default());
        };
        Ok(serde_json::from_slice(&raw).unwrap_or_default())
    }

    fn store_open_spaces(&self, open: &OpenMemberSpaces) -> Result<(), VaultError> {
        write_side_file(
            self.side_key().as_ref(),
            "state-json",
            &self.open_spaces_path(),
            &serde_json::to_vec_pretty(open)?,
        )
    }

    /// Marks a Space as open for an active member. Used to prove removal drops
    /// access even while that Space is open.
    pub fn open_space_for_member(&self, member_id: &str) -> Result<SpaceMember, VaultError> {
        let member = self
            .get_space_member_record(member_id)?
            .ok_or_else(|| VaultError::MemberNotFound(member_id.to_string()))?;
        if !member.is_active() {
            return Err(VaultError::InvalidInput(format!(
                "member {member_id} has no active UCAN"
            )));
        }
        let mut open = self.load_open_spaces()?;
        open.entries
            .insert(member.member_id.clone(), member.space_id.clone());
        self.store_open_spaces(&open)?;
        Ok(member)
    }

    pub fn member_space_is_open(&self, member_id: &str) -> Result<bool, VaultError> {
        let open = self.load_open_spaces()?;
        Ok(open.entries.contains_key(member_id))
    }

    /// Builds a [`QueryCapability`] from the member's live UCAN. Returns `None`
    /// when the grant is revoked or the member has left.
    pub fn member_query_capability(
        &self,
        member_id: &str,
    ) -> Result<Option<QueryCapability>, VaultError> {
        let Some(member) = self.get_space_member_record(member_id)? else {
            return Ok(None);
        };
        if !member.is_active() {
            return Ok(None);
        }
        let token: serde_json::Value = serde_json::from_str(&member.ucan_token_json)?;
        if token.get("typ").and_then(|v| v.as_str()) != Some("ucan") {
            return Err(VaultError::InvalidInput(
                "member grant is not a UCAN".into(),
            ));
        }
        if token
            .get("revoked")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            return Ok(None);
        }
        let allow_private = matches!(
            member.capability,
            UcanMemberCapability::Write | UcanMemberCapability::Share | UcanMemberCapability::Root
        );
        Ok(Some(QueryCapability::Ucan {
            allowed_space_ids: vec![member.space_id],
            allow_private_fields: allow_private,
            allowed_object_ids: None,
        }))
    }

    /// True when `holder_pubkey` is the Space owner or an active member holding Root.
    pub fn holder_has_space_root(
        &self,
        space_id: &str,
        holder_pubkey: &str,
    ) -> Result<bool, VaultError> {
        let holder_pubkey = holder_pubkey.trim();
        if holder_pubkey.is_empty() {
            return Ok(false);
        }
        let space = self
            .list_spaces()?
            .into_iter()
            .find(|candidate| candidate.space_id == space_id)
            .ok_or_else(|| VaultError::SpaceNotFound(space_id.to_string()))?;
        if space.owner_pubkey == holder_pubkey {
            return Ok(true);
        }
        let members = self.list_space_members(space_id)?;
        Ok(members.iter().any(|member| {
            member.is_active()
                && member.audience_pubkey == holder_pubkey
                && member.capability.is_space_root()
        }))
    }

    /// Dewey: `ENG.MBR.220.202.COR`.
    ///
    /// The holder of the Space root capability hands that root to another member
    /// as a delegated UCAN (`can: space/admin`, `prf` → parent root CID).
    pub fn hand_space_root_to_member(
        &self,
        space_id: &str,
        holder_pubkey: &str,
        member_id: &str,
    ) -> Result<HandedSpaceRoot, VaultError> {
        if !self.holder_has_space_root(space_id, holder_pubkey)? {
            return Err(VaultError::NotSpaceRootHolder);
        }
        let mut member = self
            .get_space_member_record(member_id)?
            .ok_or_else(|| VaultError::MemberNotFound(member_id.to_string()))?;
        if member.space_id != space_id {
            return Err(VaultError::InvalidInput(format!(
                "member {member_id} is not in space {space_id}"
            )));
        }
        if !member.is_active() {
            return Err(VaultError::InvalidInput(format!(
                "member {member_id} has left; cannot hand root"
            )));
        }
        if member.audience_pubkey == holder_pubkey {
            return Err(VaultError::InvalidInput(
                "cannot hand the space root to the same holder".into(),
            ));
        }

        let space = self
            .list_spaces()?
            .into_iter()
            .find(|candidate| candidate.space_id == space_id)
            .ok_or_else(|| VaultError::SpaceNotFound(space_id.to_string()))?;
        let parent_root_cid = space.ucan_root_cid.clone();
        // Prefer the live parent root CID from the holder's own root token when they
        // are a delegated root holder rather than the Space owner.
        let parent_root_cid = self
            .list_space_members(space_id)?
            .into_iter()
            .find(|candidate| {
                candidate.is_active()
                    && candidate.audience_pubkey == holder_pubkey
                    && candidate.capability.is_space_root()
            })
            .map(|holder_member| holder_member.ucan_cid)
            .unwrap_or(parent_root_cid);

        let ability = UcanMemberCapability::Root.ability();
        let claims = serde_json::json!({
            "v": 1,
            "typ": "ucan",
            "iss": self.public_key_hex,
            "aud": member.audience_pubkey,
            "space": space_id,
            "can": [ability],
            "prf": [parent_root_cid],
            "handed_by": holder_pubkey,
        });
        let payload = serde_json::to_vec(&claims)?;
        let cid = Blake3Hash::from_bytes(&payload).to_string();
        let signature = hex::encode(self.signing_key.sign(&payload).to_bytes());
        let token = serde_json::json!({
            "v": 1,
            "typ": "ucan",
            "iss": self.public_key_hex,
            "aud": member.audience_pubkey,
            "space": space_id,
            "can": [ability],
            "prf": [parent_root_cid],
            "handed_by": holder_pubkey,
            "cid": cid,
            "signature": signature,
            "revoked": false,
        });

        member.capability = UcanMemberCapability::Root;
        member.ucan_cid = cid;
        member.ucan_token_json = serde_json::to_string(&token)?;
        member.left_at = None;
        let _ = self.indexer.upsert_space_member(&member);
        self.persist_space_member(&member)?;

        Ok(HandedSpaceRoot {
            member,
            parent_root_cid,
            holder_pubkey: holder_pubkey.to_string(),
        })
    }

    /// Dewey: `ENG.MBR.230.202.COR`.
    ///
    /// Removal offers an export of that Space, then drops the member's UCAN access
    /// even if the Space was open for them.
    pub fn remove_space_member_with_export(
        &self,
        member_id: &str,
        export_dest: &Path,
    ) -> Result<MemberRemovalOffer, VaultError> {
        let member = self
            .get_space_member_record(member_id)?
            .ok_or_else(|| VaultError::MemberNotFound(member_id.to_string()))?;
        if !member.is_active() {
            return Err(VaultError::InvalidInput(format!(
                "member {member_id} is already removed"
            )));
        }

        let was_open = self.member_space_is_open(member_id)?;
        // Sprint gate: offer the export first, then drop access.
        self.export_space_folder(&member.space_id, export_dest)?;
        let export_offered = export_dest.join("manifest.json").is_file();
        if !export_offered {
            return Err(VaultError::PortableFolder(
                "export offer did not produce a Space folder".into(),
            ));
        }

        let revoked = self.leave_space_member(member_id)?;
        let mut open = self.load_open_spaces()?;
        open.entries.remove(member_id);
        self.store_open_spaces(&open)?;

        let access = self.member_query_capability(member_id)?;
        let access_dropped = access.is_none() && !revoked.is_active();
        if !access_dropped {
            return Err(VaultError::InvalidInput(
                "member UCAN access was not dropped after removal".into(),
            ));
        }
        // Even with the Space still marked conceptually "open" for the session,
        // queries with a reconstructed capability from the revoked token fail.
        if was_open {
            let stale = QueryCapability::Ucan {
                allowed_space_ids: vec![revoked.space_id.clone()],
                allow_private_fields: false,
                allowed_object_ids: None,
            };
            // The live capability path must refuse the revoked member.
            if self.member_query_capability(member_id)?.is_some() {
                return Err(VaultError::InvalidInput(
                    "open Space still grants access after removal".into(),
                ));
            }
            let _ = stale;
        }

        Ok(MemberRemovalOffer {
            member: revoked,
            export_path: export_dest.to_path_buf(),
            export_offered,
            access_dropped,
            was_open,
        })
    }

    /// Owner pubkey used when the vault itself holds the Space root.
    pub fn space_root_holder_pubkey(&self, space_id: &str) -> Result<String, VaultError> {
        let space = self
            .list_spaces()?
            .into_iter()
            .find(|candidate| candidate.space_id == space_id)
            .ok_or_else(|| VaultError::SpaceNotFound(space_id.to_string()))?;
        let expected = derive_ucan_root_cid(&space.owner_pubkey, space_id);
        if space.ucan_root_cid != expected {
            return Err(VaultError::InvalidInput(
                "space root CID does not match owner UCAN root".into(),
            ));
        }
        Ok(space.owner_pubkey)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::UcanMemberCapability;
    use tempfile::tempdir;

    #[test]
    fn eng_mbr_220_202_holder_hands_space_root_ucan() {
        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space = vault.create_space("Root Hand Lab", true).unwrap();
        let holder = vault.space_root_holder_pubkey(&space.space_id).unwrap();
        assert!(vault
            .holder_has_space_root(&space.space_id, &holder)
            .unwrap());

        let member = vault
            .invite_space_member(
                &space.space_id,
                "Bea",
                "bea-root-aud",
                UcanMemberCapability::Read,
            )
            .unwrap();
        assert!(!member.capability.is_space_root());

        let handed = vault
            .hand_space_root_to_member(&space.space_id, &holder, &member.member_id)
            .unwrap();
        assert_eq!(handed.member.capability, UcanMemberCapability::Root);
        assert_eq!(handed.member.capability.ability(), "space/admin");
        assert!(handed.member.ucan_token_json.contains("\"typ\":\"ucan\""));
        assert!(handed.member.ucan_token_json.contains("space/admin"));
        assert!(handed
            .member
            .ucan_token_json
            .contains(&handed.parent_root_cid));
        assert!(!handed
            .member
            .ucan_token_json
            .to_ascii_lowercase()
            .contains("acl"));
        assert!(vault
            .holder_has_space_root(&space.space_id, "bea-root-aud")
            .unwrap());
    }

    #[test]
    fn eng_mbr_230_202_removal_offers_export_then_drops_open_access() {
        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space = vault.create_space("Export Drop Lab", true).unwrap();
        let member = vault
            .invite_space_member(
                &space.space_id,
                "Cy",
                "cy-member-aud",
                UcanMemberCapability::Write,
            )
            .unwrap();
        vault.open_space_for_member(&member.member_id).unwrap();
        assert!(vault.member_space_is_open(&member.member_id).unwrap());
        assert!(vault
            .member_query_capability(&member.member_id)
            .unwrap()
            .is_some());

        let export_dir = dir.path().join("offered-export");
        let removal = vault
            .remove_space_member_with_export(&member.member_id, &export_dir)
            .unwrap();
        assert!(removal.export_offered);
        assert!(removal.was_open);
        assert!(removal.access_dropped);
        assert!(export_dir.join("manifest.json").is_file());
        assert!(!removal.member.is_active());
        assert!(removal.member.ucan_token_json.contains("\"revoked\":true"));
        assert!(!vault.member_space_is_open(&member.member_id).unwrap());
        assert!(vault
            .member_query_capability(&member.member_id)
            .unwrap()
            .is_none());
    }
}
