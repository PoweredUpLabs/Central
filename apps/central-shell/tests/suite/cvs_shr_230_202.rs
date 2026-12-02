//! Dewey: `CVS.SHR.230.202.DSK` — removal offers export then drops access (vault API).

use db_core::{UcanMemberCapability, VaultManager};

const SPACE: &str = "space-personal-vault";

pub fn cvs_shr_230_202_removal_offers_export_then_drops_open_access() {
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let member = vault
        .invite_space_member(SPACE, "Cara", "cara-aud", UcanMemberCapability::Read)
        .expect("invite");
    let export_dest = dir.path().join("member-export");
    std::fs::create_dir_all(&export_dest).expect("mkdir");
    let offer = vault
        .remove_space_member_with_export(&member.member_id, &export_dest)
        .expect("remove with export");
    assert!(offer.export_offered);
    assert!(export_dest.join("manifest.json").is_file());
    let left = vault
        .get_space_member_record(&member.member_id)
        .expect("lookup")
        .expect("member row");
    assert!(left.left_at.is_some());
}
