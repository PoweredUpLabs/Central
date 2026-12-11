//! Dewey: `MKT.TPK.210.203.DSK` — packs as plugin dependencies: a plugin names the type
//! packs it needs, and installing it installs any that are missing first. These tests use
//! plain pack id lists, the way the shell passes `[requires] packs` in.

use db_core::{ObjectType, QueryCapability, VaultManager};
use installed_surfaces::{
    first_party_type_packs, freelance_ops_pack, install_required_packs, install_type_pack,
    installed_type_packs, missing_packs, uninstall_type_pack, FREELANCE_OPS_PACK_ID,
    PERSONAL_SPACE,
};

const FREELANCE_TYPES: [&str; 4] = ["time_block", "invoice", "transaction", "receipt"];

fn vault() -> (tempfile::TempDir, VaultManager) {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    (dir, vault)
}

fn freelance() -> Vec<String> {
    vec![FREELANCE_OPS_PACK_ID.to_string()]
}

fn visible_types(vault: &VaultManager) -> Vec<String> {
    vault
        .list_type_library(PERSONAL_SPACE, false)
        .expect("types")
        .into_iter()
        .map(|row| row.type_key)
        .collect()
}

#[test]
fn mkt_tpk_210_203_freelance_pack_installs_and_reuses_types() {
    let pack = freelance_ops_pack();
    let names: Vec<&str> = pack.types.iter().map(|ty| ty.name.as_str()).collect();
    assert_eq!(names, ["Time block", "Invoice", "Transaction", "Receipt"]);
    assert!(pack.properties.is_empty());
    assert!(first_party_type_packs()
        .iter()
        .any(|p| p.pack_id == FREELANCE_OPS_PACK_ID));

    let (_dir, vault) = vault();
    // The seed may already ship Invoice as a User type; make it only when it isn't there.
    if !visible_types(&vault).iter().any(|k| k == "invoice") {
        vault
            .create_custom_type(PERSONAL_SPACE, "Invoice", Vec::new())
            .expect("invoice type");
    }
    let report = install_type_pack(&vault, PERSONAL_SPACE, &pack).expect("install");
    assert!(
        report.reused_types.contains(&"invoice".to_string()),
        "{report:?}"
    );
    let types = visible_types(&vault);
    for key in FREELANCE_TYPES {
        assert_eq!(
            types.iter().filter(|k| *k == key).count(),
            1,
            "{key}: {types:?}"
        );
    }

    // Removing the pack keeps objects of its types.
    let block = vault
        .create_object(PERSONAL_SPACE, ObjectType::TimeBlock, "Gig prep", None)
        .expect("time block");
    uninstall_type_pack(&vault, PERSONAL_SPACE, FREELANCE_OPS_PACK_ID).expect("remove");
    let blocks = vault
        .query_objects(
            PERSONAL_SPACE,
            Some(&ObjectType::TimeBlock),
            &[],
            Some(&QueryCapability::owner()),
        )
        .expect("query");
    assert!(blocks.iter().any(|doc| doc.id == block.id));
}

#[test]
fn mkt_tpk_210_203_missing_on_fresh_vault_then_none() {
    let (_dir, vault) = vault();
    let missing = missing_packs(&vault, PERSONAL_SPACE, &freelance()).expect("missing");
    let ids: Vec<&str> = missing.iter().map(|pack| pack.pack_id.as_str()).collect();
    assert_eq!(ids, [FREELANCE_OPS_PACK_ID]);
    assert!(missing_packs(&vault, PERSONAL_SPACE, &[])
        .expect("none")
        .is_empty());

    let report = install_required_packs(&vault, PERSONAL_SPACE, &freelance()).expect("install");
    assert_eq!(report.installed.len(), 1);
    assert_eq!(report.summary(), "added packs pack-freelance-ops");
    assert!(missing_packs(&vault, PERSONAL_SPACE, &freelance())
        .expect("missing")
        .is_empty());
}

#[test]
fn mkt_tpk_210_203_install_is_idempotent() {
    let (_dir, vault) = vault();
    install_required_packs(&vault, PERSONAL_SPACE, &freelance()).expect("first");
    let types = visible_types(&vault);
    let again = install_required_packs(&vault, PERSONAL_SPACE, &freelance()).expect("again");
    assert!(again.installed.is_empty());
    assert_eq!(again.already_present, [FREELANCE_OPS_PACK_ID]);
    assert_eq!(again.summary(), "packs already present pack-freelance-ops");
    assert_eq!(visible_types(&vault), types);
    assert_eq!(
        installed_type_packs(&vault, PERSONAL_SPACE).expect("installed"),
        freelance()
    );
    let none = install_required_packs(&vault, PERSONAL_SPACE, &[]).expect("none");
    assert_eq!(none.summary(), "");
}

#[test]
fn mkt_tpk_210_203_unknown_pack_changes_nothing() {
    let (_dir, vault) = vault();
    let before = visible_types(&vault);
    let ids = vec![
        FREELANCE_OPS_PACK_ID.to_string(),
        "pack-does-not-exist".to_string(),
    ];
    let err = install_required_packs(&vault, PERSONAL_SPACE, &ids)
        .expect_err("unknown pack")
        .to_string();
    assert!(err.contains("unknown pack pack-does-not-exist"), "{err}");
    assert!(missing_packs(&vault, PERSONAL_SPACE, &ids).is_err());
    assert!(installed_type_packs(&vault, PERSONAL_SPACE)
        .expect("installed")
        .is_empty());
    assert_eq!(visible_types(&vault), before);
}

#[test]
fn mkt_tpk_210_203_duplicate_ids_install_once() {
    let (_dir, vault) = vault();
    let ids = vec![
        FREELANCE_OPS_PACK_ID.to_string(),
        FREELANCE_OPS_PACK_ID.to_string(),
    ];
    let report = install_required_packs(&vault, PERSONAL_SPACE, &ids).expect("install");
    assert_eq!(report.installed.len(), 1);
    let types = visible_types(&vault);
    for key in FREELANCE_TYPES {
        assert_eq!(types.iter().filter(|k| *k == key).count(), 1, "{key}");
    }
}
