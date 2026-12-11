//! Dewey: `MKT.TPK.210.203.DSK` — packs as tool dependencies: a tool names the type packs
//! it needs, and installing the tool installs any that are missing first.

use db_core::{ExtensionCapabilityManifest, ObjectType, QueryCapability, VaultManager};
use installed_surfaces::{
    freelance_ops_pack, install_tool_with_packs, installed_type_packs, missing_tool_packs,
    FREELANCE_OPS_PACK_ID, PERSONAL_SPACE,
};

const FREELANCE_TYPES: [&str; 4] = ["time_block", "invoice", "transaction", "receipt"];

fn vault() -> (tempfile::TempDir, VaultManager) {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    (dir, vault)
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
fn mkt_tpk_210_203_tool_manifests_declare_required_packs() {
    for manifest in [
        tool_billbot::capability_manifest(),
        tool_ledger_finance::capability_manifest(),
        tool_time_engine::capability_manifest(),
    ] {
        assert_eq!(
            manifest.required_packs,
            vec![FREELANCE_OPS_PACK_ID.to_string()],
            "{}",
            manifest.extension_id
        );
    }
    assert!(tool_community_engine::capability_manifest()
        .required_packs
        .is_empty());

    // Pack manifests written before `required_packs` still parse.
    for name in [
        "pack-freelance-ops",
        "pack-discourse-voting",
        "pack-community-events",
    ] {
        let path = format!(
            "{}/../../packs/{name}/manifest.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).expect("manifest")).expect(name);
        let tools: Vec<ExtensionCapabilityManifest> =
            serde_json::from_value(json["tools"].clone()).expect(name);
        assert!(!tools.is_empty(), "{name}");
        assert!(tools.iter().all(|tool| tool.required_packs.is_empty()));
    }

    let pack = freelance_ops_pack();
    let names: Vec<&str> = pack.types.iter().map(|ty| ty.name.as_str()).collect();
    assert_eq!(names, ["Time block", "Invoice", "Transaction", "Receipt"]);
    assert!(pack.properties.is_empty());
}

#[test]
fn mkt_tpk_210_203_missing_packs_empty_after_install() {
    let (_dir, vault) = vault();
    let billbot = tool_billbot::capability_manifest();
    let missing = missing_tool_packs(&vault, PERSONAL_SPACE, &billbot).expect("missing");
    let ids: Vec<&str> = missing.iter().map(|pack| pack.pack_id.as_str()).collect();
    assert_eq!(ids, [FREELANCE_OPS_PACK_ID]);

    let report = install_tool_with_packs(&vault, PERSONAL_SPACE, &billbot).expect("install");
    assert_eq!(report.installed_packs.len(), 1);
    assert!(report.summary().contains("added packs pack-freelance-ops"));
    assert!(missing_tool_packs(&vault, PERSONAL_SPACE, &billbot)
        .expect("missing")
        .is_empty());
    assert_eq!(
        installed_type_packs(&vault, PERSONAL_SPACE).expect("installed"),
        vec![FREELANCE_OPS_PACK_ID.to_string()]
    );
}

#[test]
fn mkt_tpk_210_203_second_tool_reuses_installed_pack() {
    let (_dir, vault) = vault();
    install_tool_with_packs(&vault, PERSONAL_SPACE, &tool_billbot::capability_manifest())
        .expect("billbot");
    let ledger = install_tool_with_packs(
        &vault,
        PERSONAL_SPACE,
        &tool_ledger_finance::capability_manifest(),
    )
    .expect("ledger");
    assert!(ledger.installed_packs.is_empty());
    assert_eq!(ledger.packs_already_present, [FREELANCE_OPS_PACK_ID]);
    assert!(ledger
        .summary()
        .contains("packs already present pack-freelance-ops"));

    let community = install_tool_with_packs(
        &vault,
        PERSONAL_SPACE,
        &tool_community_engine::capability_manifest(),
    )
    .expect("community");
    assert_eq!(community.summary(), "tool-community-engine: installed");
}

#[test]
fn mkt_tpk_210_203_pack_reuses_existing_types() {
    let (_dir, vault) = vault();
    // The seed may already ship Invoice as a User type; make it only when it isn't there.
    if !visible_types(&vault).iter().any(|k| k == "invoice") {
        vault
            .create_custom_type(PERSONAL_SPACE, "Invoice", Vec::new())
            .expect("invoice type");
    }
    let report = install_tool_with_packs(
        &vault,
        PERSONAL_SPACE,
        &tool_time_engine::capability_manifest(),
    )
    .expect("install");
    let pack = &report.installed_packs[0];
    assert!(
        pack.reused_types.contains(&"invoice".to_string()),
        "{pack:?}"
    );
    let types = visible_types(&vault);
    for key in FREELANCE_TYPES {
        assert_eq!(
            types.iter().filter(|k| *k == key).count(),
            1,
            "{key}: {types:?}"
        );
    }
    // Installing the pack again through another tool adds nothing.
    install_tool_with_packs(&vault, PERSONAL_SPACE, &tool_billbot::capability_manifest())
        .expect("again");
    assert_eq!(visible_types(&vault), types);
}

#[test]
fn mkt_tpk_210_203_unknown_pack_blocks_install() {
    let (_dir, vault) = vault();
    let before = visible_types(&vault);
    let mut manifest = tool_billbot::capability_manifest();
    manifest
        .required_packs
        .push("pack-does-not-exist".to_string());
    let err = install_tool_with_packs(&vault, PERSONAL_SPACE, &manifest)
        .expect_err("unknown pack")
        .to_string();
    assert!(err.contains("pack-does-not-exist"), "{err}");
    assert!(missing_tool_packs(&vault, PERSONAL_SPACE, &manifest).is_err());
    assert!(installed_type_packs(&vault, PERSONAL_SPACE)
        .expect("installed")
        .is_empty());
    assert_eq!(visible_types(&vault), before);
}

#[test]
fn mkt_tpk_210_203_pack_objects_survive_tool_install() {
    let (_dir, vault) = vault();
    install_tool_with_packs(&vault, PERSONAL_SPACE, &tool_billbot::capability_manifest())
        .expect("install");
    let block = vault
        .create_object(PERSONAL_SPACE, ObjectType::TimeBlock, "Gig prep", None)
        .expect("time block");
    // A later tool install leaves the object alone.
    install_tool_with_packs(
        &vault,
        PERSONAL_SPACE,
        &tool_ledger_finance::capability_manifest(),
    )
    .expect("ledger");
    let blocks = vault
        .query_objects(
            PERSONAL_SPACE,
            Some(&ObjectType::TimeBlock),
            &[],
            Some(&QueryCapability::owner()),
        )
        .expect("query");
    assert!(blocks.iter().any(|doc| doc.id == block.id));
    assert_eq!(
        installed_type_packs(&vault, PERSONAL_SPACE).expect("installed"),
        vec![FREELANCE_OPS_PACK_ID.to_string()]
    );
}
