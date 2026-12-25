//! Sprint 53 — DEV.OPS.040.*.BLD (crash/disk-full in CI, backup restore counts).

#[path = "support/saved_key.rs"]
mod saved_key;

use std::fs;
use std::path::PathBuf;

use db_core::{restore_backup, scheduled_backup_open, ObjectType, QueryCapability, VaultManager};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

/// Dewey: `DEV.OPS.040.201.BLD`
#[test]
fn dev_ops_040_201_crash_tests_are_in_ci_workflow() {
    let root = workspace_root();
    let body =
        fs::read_to_string(root.join(".github/workflows/cargo-test.yml")).expect("cargo-test.yml");
    // Engines job must run the workspace (includes db-core crash / disk-full tests).
    assert!(
        body.contains("cargo test --workspace --exclude central-shell --all-targets")
            || (body.contains("--workspace")
                && body.contains("--exclude central-shell")
                && body.contains("cargo test")),
        "engines job must run workspace tests that include db-core crash/disk-full cases"
    );
    // The same engines run is available locally (docs/testing/local-checks.md).
    let local = fs::read_to_string(root.join("docs/testing/local-checks.md"))
        .expect("docs/testing/local-checks.md");
    assert!(
        local.contains("--workspace --exclude central-shell --all-targets"),
        "local checks must run the engines tests that include crash/disk-full cases"
    );
    // Sanity: acceptance test modules exist in-tree.
    assert!(root.join("crates/db-core/tests/eng_vlt_360.rs").is_file());
    assert!(root.join("crates/db-sync/tests/eng_syn_280.rs").is_file());
    assert!(root.join("crates/db-core/tests/dev_ops_040.rs").is_file());
}

/// Dewey: `DEV.OPS.040.101.BLD`
#[test]
fn dev_ops_040_101_backup_restore_counts() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path().join("src")).unwrap();
    let space = "space-personal-vault";
    for i in 0..7 {
        vault
            .create_object(space, ObjectType::Note, &format!("Count-{i}"), None)
            .unwrap();
    }
    let source_count = vault
        .query_objects(
            space,
            Some(&ObjectType::Note),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap()
        .len();

    let backup = dir.path().join("backup");
    let manifest = scheduled_backup_open(&vault, &backup).unwrap();
    println!(
        "backup object_count={} source_notes={}",
        manifest.object_count, source_count
    );
    assert!(manifest.object_count >= source_count as u64);
    drop(vault);

    let dest = dir.path().join("restored");
    restore_backup(&backup, &dest).unwrap();
    saved_key::share_saved_key(&dir.path().join("src"), &dest);
    let vault = VaultManager::init_or_load(&dest).unwrap();
    let restored = vault
        .query_objects(
            space,
            Some(&ObjectType::Note),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap()
        .len();
    println!("restored_notes={restored}");
    assert_eq!(restored, source_count);
}
