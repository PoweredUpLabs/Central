//! Dewey: `CVS.SCM.250.201.DSK` — a second vault adopts an installed type bundle's definitions.

use db_core::{VaultManager, MEETINGS_BUNDLE_ID};

#[test]
fn cvs_scm_250_201_a_second_vault_adopts_the_installed_bundle() {
    let first = tempfile::tempdir().expect("temp dir");
    let second = tempfile::tempdir().expect("temp dir");
    let vault = VaultManager::init_or_load(first.path()).expect("first vault");
    let other = VaultManager::init_or_load(second.path()).expect("second vault");
    let space = vault.list_spaces().expect("spaces")[0].space_id.clone();

    vault
        .install_type_bundle(&space, MEETINGS_BUNDLE_ID)
        .expect("install");
    let adopted = vault
        .adopt_installed_type_bundles(&other, &space)
        .expect("adopt");

    assert_eq!(
        adopted,
        vault
            .stored_bundle_definition_summary(&space)
            .expect("summary")
    );
    assert!(!adopted.is_empty());
}
