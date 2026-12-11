//! Dewey: `ENG.VLT.420.402.COR` — switch off takes effect on the next call (#218).

use db_core::{ObjectType, VaultManager};
use db_sync::{IdentityKeypair, SharedDataManager, SyncError};
use tempfile::tempdir;

#[test]
fn eng_vlt_420_402_share_revoke_takes_effect() {
    let dir = tempdir().unwrap();
    let v = VaultManager::init_or_load(dir.path()).unwrap();
    let space = v.list_spaces().unwrap()[0].space_id.clone();
    let target = v.create_space("Team", false).unwrap().space_id;
    let note = v
        .create_object(&space, ObjectType::Page, "Shared note", None)
        .unwrap();

    // Case 1: revoking a share lists its UCAN CID as revoked.
    let grant = v.create_share_grant(&note.id, &target).unwrap();
    assert!(v.revoked_ucan_cids().unwrap().is_empty());
    assert!(v.revoke_share_grant(&grant.grant_id).unwrap());
    assert_eq!(
        v.revoked_ucan_cids().unwrap(),
        vec![grant.ucan_token_cid.clone()]
    );

    // Case 2: sharing again makes a new grant; the revoked one is not revived.
    std::thread::sleep(std::time::Duration::from_millis(2));
    let again = v.create_share_grant(&note.id, &target).unwrap();
    assert_ne!(again.grant_id, grant.grant_id);
    let grants = v.list_share_grants(&space).unwrap();
    assert!(grants
        .iter()
        .any(|g| g.grant_id == grant.grant_id && g.revoked));
    assert!(grants
        .iter()
        .any(|g| g.grant_id == again.grant_id && !g.revoked));

    // Case 3: sync loads the vault's revocations; the very next request is denied.
    let owner = IdentityKeypair::generate();
    let peer = IdentityKeypair::generate();
    let mut sync = SharedDataManager::new();
    sync.store_local_object(note.clone());
    let (_g, token, _doc) = sync
        .share_object_to_space(
            &owner,
            &peer.public_key_hex(),
            &note.id,
            &target,
            None,
            60_000,
        )
        .unwrap();
    assert!(sync
        .serve_authorized_projection(&target, &note.id, &token)
        .is_ok());
    sync.load_revocations(vec![token.cid.clone()]);
    assert!(matches!(
        sync.serve_authorized_projection(&target, &note.id, &token),
        Err(SyncError::RevokedUcanToken(_))
    ));
}
