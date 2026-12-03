//! Dewey: `CVS.SHR.220.202.DSK` — hand space root to another member (vault API).

use db_core::{UcanMemberCapability, VaultManager};

const SPACE: &str = "space-personal-vault";

pub fn cvs_shr_220_202_holder_hands_space_root_to_member() {
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let holder = vault.public_key_hex().to_string();
    let member = vault
        .invite_space_member(SPACE, "Bea", "bea-sprint31-aud", UcanMemberCapability::Read)
        .expect("invite");
    let handed = vault
        .hand_space_root_to_member(SPACE, &holder, &member.member_id)
        .expect("hand root");
    assert_eq!(handed.member.capability, UcanMemberCapability::Root);
    assert!(handed.member.ucan_token_json.contains("prf"));
    assert!(handed.member.ucan_token_json.contains("bea-sprint31-aud"));
    assert!(!handed
        .member
        .ucan_token_json
        .to_ascii_lowercase()
        .contains("acl"));
}
