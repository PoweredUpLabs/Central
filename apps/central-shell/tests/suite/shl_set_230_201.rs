//! Dewey: `SHL.SET.230.201.DSK` — local API keys scoped to Spaces and access (vault API).

use db_core::{LocalApiKeyAccess, VaultManager};

pub fn shl_set_230_201_local_api_keys_scoped_to_spaces_and_access() {
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let alpha = vault.create_space("Alpha", true).expect("alpha");
    let beta = vault.create_space("Beta", true).expect("beta");

    let read_key = vault
        .create_local_api_key(&[alpha.space_id.clone()], LocalApiKeyAccess::Read)
        .expect("read key");
    assert_eq!(read_key.access, LocalApiKeyAccess::Read);
    assert!(read_key.allows(&alpha.space_id, false));
    assert!(!read_key.allows(&alpha.space_id, true));
    assert!(!read_key.allows(&beta.space_id, false));
    assert!(!read_key.allows(&beta.space_id, true));

    let write_key = vault
        .create_local_api_key(&[alpha.space_id.clone()], LocalApiKeyAccess::ReadWrite)
        .expect("write key");
    assert_eq!(write_key.access, LocalApiKeyAccess::ReadWrite);
    assert!(write_key.allows(&alpha.space_id, false));
    assert!(write_key.allows(&alpha.space_id, true));
    assert!(!write_key.allows(&beta.space_id, false));
    assert!(!write_key.allows(&beta.space_id, true));
}
