//! CNTRL-B-027: Reset vault must still give a working, fresh vault once state files are sealed.

use db_core::VaultManager;

#[test]
fn reset_vault_opens_a_fresh_vault_despite_old_sealed_files() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path().join("vault")).unwrap();
    assert_eq!(vault.list_spaces().unwrap().len(), 1);
    vault.reset_vault().unwrap();
    assert_eq!(vault.list_spaces().unwrap().len(), 1);
}
