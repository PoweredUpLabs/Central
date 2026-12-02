//! Vault folder relocate must carry the sibling `.secrets` store (sprint 42).

use std::fs;

use db_core::{ObjectType, QueryCapability, VaultManager};
use tempfile::tempdir;

fn secrets_path(data_dir: &std::path::Path) -> std::path::PathBuf {
    let mut p = data_dir.as_os_str().to_os_string();
    p.push(".secrets");
    std::path::PathBuf::from(p)
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn eng_vlt_320_relocate_without_secrets_cannot_reopen() {
    let root = tempdir().unwrap();
    let vault_dir = root.path().join("vault");
    let vault = VaultManager::init_or_load(&vault_dir).unwrap();
    vault
        .create_object("space-personal-vault", ObjectType::Note, "Keep", None)
        .unwrap();
    drop(vault);

    let next = root.path().join("vault-relocated");
    copy_dir(&vault_dir, &next);
    match VaultManager::init_or_load(&next) {
        Ok(_) => panic!("must fail without secrets"),
        Err(err) => assert!(
            err.to_string().contains("authentication failed")
                || err.to_string().contains("AuthFailed")
                || err.to_string().to_ascii_lowercase().contains("auth"),
            "unexpected error: {err}"
        ),
    }
}

#[test]
fn eng_vlt_320_relocate_with_secrets_reopens() {
    let root = tempdir().unwrap();
    let vault_dir = root.path().join("vault");
    let vault = VaultManager::init_or_load(&vault_dir).unwrap();
    vault
        .create_object("space-personal-vault", ObjectType::Note, "Keep", None)
        .unwrap();
    drop(vault);

    let next = root.path().join("vault-relocated");
    copy_dir(&vault_dir, &next);
    db_core::store::account::copy_vault_secrets(&vault_dir, &next).unwrap();
    // Or via public path helper used by sprint30:
    assert!(secrets_path(&next).exists());

    let vault = VaultManager::init_or_load(&next).expect("reopen with secrets");
    let rows = vault
        .query_objects(
            "space-personal-vault",
            Some(&ObjectType::Note),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert!(
        rows.iter().any(|d| d.title() == "Keep"),
        "note missing after relocate"
    );
}
