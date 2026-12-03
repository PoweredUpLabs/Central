//! Dewey: `CVS.SHR.220.201.DSK` — members invite/leave as UCAN (vault API).

use db_core::{UcanMemberCapability, VaultManager};

const SPACE: &str = "space-personal-vault";

pub fn cvs_shr_220_201_members_invite_and_leave_are_ucan_capabilities() {
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let invited = vault
        .invite_space_member(SPACE, "Ada", "ada-aud", UcanMemberCapability::Read)
        .expect("invite");
    assert!(invited.ucan_token_json.contains("can"));
    assert!(!invited.ucan_token_json.to_ascii_lowercase().contains("acl"));
    let members = vault.list_space_members(SPACE).expect("members");
    assert!(members.iter().any(|m| m.display_name == "Ada"));
    let left = vault.leave_space_member(&invited.member_id).expect("leave");
    assert!(left.left_at.is_some());
    assert!(left.ucan_token_json.contains("revoked"));
}
