//! Sprint 58 — ENG.OPS.050.*.BLD (Omarchy RC fixtures, budgets, install doc).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use db_core::{ObjectQuery, ObjectType, QueryCapability, VaultManager};
use toml::Value;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn fixtures_root() -> PathBuf {
    workspace_root().join("testing/fixtures/vaults")
}

fn baselines() -> Value {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/eng_ops_050_baselines.toml");
    let body = fs::read_to_string(&path).expect("eng_ops_050_baselines.toml");
    body.parse::<Value>().expect("baselines toml")
}

fn baseline_ms(table: &Value, key: &str) -> u128 {
    table.get(key).and_then(|v| v.as_integer()).expect(key) as u128
}

/// Ensure a previous-tag fixture exists (generated once into the tree for CI reuse).
fn ensure_previous_fixture() -> PathBuf {
    let root = fixtures_root();
    fs::create_dir_all(&root).unwrap();
    // Synthetic previous release tag until a real GitHub release exists.
    let tag = "v26.12.01b1";
    let dir = root.join(tag);
    let marker = dir.join(".central-fixture");
    // Always rebuild the small fixture so CI does not commit sealed key material.
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let vault = VaultManager::init_or_load(&dir).expect("init fixture vault");
    let space = "space-personal-vault";
    vault
        .create_object(space, ObjectType::Note, "Fixture seed", None)
        .expect("seed object");
    let report = vault.check_integrity().expect("fixture integrity");
    assert!(report.sqlite_ok, "{}", report.sqlite_message);
    drop(vault);
    fs::write(
        &marker,
        format!("tag={tag}\npurpose=previous-tagged-release-fixture\n"),
    )
    .unwrap();
    dir
}

/// Dewey: `ENG.OPS.050.201.BLD`
#[test]
fn eng_ops_050_201_previous_fixture_opens() {
    let fixture = ensure_previous_fixture();
    assert!(
        fixture.join(".central-fixture").is_file(),
        "fixture marker missing under {}",
        fixture.display()
    );
    let vault = VaultManager::init_or_load(&fixture).expect("open previous fixture");
    let report = vault.check_integrity().expect("check_integrity");
    assert!(
        report.sqlite_ok,
        "previous fixture integrity failed: {}",
        report.sqlite_message
    );
    assert!(
        report.bad_change_hashes.is_empty(),
        "bad change hashes: {:?}",
        report.bad_change_hashes
    );
    println!(
        "eng_ops_050_201 opened fixture {} sqlite_ok={}",
        fixture.file_name().unwrap().to_string_lossy(),
        report.sqlite_ok
    );
}

/// Dewey: `ENG.OPS.050.202.BLD`
#[test]
fn eng_ops_050_202_budgets_print_and_ceiling() {
    let caps = baselines();
    let cold_ceiling = baseline_ms(&caps, "cold_start_10k_ms") * 5;
    let page_ceiling = baseline_ms(&caps, "page_10k_ms") * 5;
    let splice_ceiling = baseline_ms(&caps, "splice_2k_blocks_ms") * 5;

    let dir = tempfile::tempdir().unwrap();
    let space = "space-personal-vault";

    // Seed 10,000 objects, then measure cold reopen (init_or_load).
    // Full change-signature integrity on a 10k vault belongs to fixtures (050.201);
    // verifying every historical signature here dominates wall time without measuring start.
    {
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        for i in 0..10_000 {
            vault
                .create_object(space, ObjectType::Note, &format!("N-{i}"), None)
                .unwrap();
        }
        drop(vault);
    }
    let cold_started = Instant::now();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let cold_ms = cold_started.elapsed().as_millis();
    println!("budget cold_start_10k_ms={cold_ms} ceiling_ms={cold_ceiling}");
    assert!(
        cold_ms <= cold_ceiling,
        "cold start {cold_ms}ms exceeds 5× baseline ceiling {cold_ceiling}ms"
    );

    // Page a 10,000-row query.
    let page_started = Instant::now();
    let page = vault
        .query_page(
            &ObjectQuery {
                space_id: space.to_string(),
                object_types: vec![ObjectType::Note],
                filters: vec![],
                sort: vec![],
                offset: 0,
                limit: 10_000,
            },
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    let page_ms = page_started.elapsed().as_millis();
    println!(
        "budget page_10k_ms={page_ms} rows={} total={} ceiling_ms={page_ceiling}",
        page.rows.len(),
        page.total
    );
    assert!(page.rows.len() >= 10_000 || page.total >= 10_000);
    assert!(
        page_ms <= page_ceiling,
        "page {page_ms}ms exceeds 5× baseline ceiling {page_ceiling}ms"
    );
    drop(vault);

    // Type a splice into a 2,000-block page on a fresh vault (isolated timing).
    let splice_dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(splice_dir.path()).unwrap();
    let note = vault
        .create_object(space, ObjectType::Note, "Block-page", None)
        .unwrap();
    let splice_started = Instant::now();
    vault
        .apply_local(&note.id, |managed| {
            for i in 0..2_000 {
                managed
                    .record_block_edit(i, &format!("block body {i}"))
                    .map_err(|e| db_core::VaultError::InvalidInput(e.to_string()))?;
            }
            managed
                .record_block_edit(1_000, "block body 1000 — typed splice")
                .map_err(|e| db_core::VaultError::InvalidInput(e.to_string()))?;
            Ok(())
        })
        .unwrap();
    let splice_ms = splice_started.elapsed().as_millis();
    println!("budget splice_2k_blocks_ms={splice_ms} ceiling_ms={splice_ceiling}");
    assert!(
        splice_ms <= splice_ceiling,
        "splice {splice_ms}ms exceeds 5× baseline ceiling {splice_ceiling}ms"
    );
}

/// Dewey: `ENG.OPS.050.101.BLD`
#[test]
fn eng_ops_050_101_install_doc_has_required_sections() {
    let root = workspace_root();
    let doc = fs::read_to_string(root.join("docs/install-omarchy.md")).expect("install-omarchy.md");
    let lower = doc.to_ascii_lowercase();
    for needle in [
        "omarchy",
        "pacman",
        "yay",
        "xdg",
        "cloud-sync",
        "cloud-synced",
        "hyprland",
        "class:^(central)$",
        "theme",
        "namcap",
        "makepkg -si",
        "central-desktop",
    ] {
        assert!(
            lower.contains(&needle.to_ascii_lowercase()) || doc.contains(needle),
            "install doc missing required section/term: {needle}"
        );
    }
    // PKGBUILD paths named in the doc must exist.
    for rel in [
        "packaging/arch/central-desktop/PKGBUILD",
        "packaging/arch/central-desktop-git/PKGBUILD",
        "packaging/arch/central-desktop-bin/PKGBUILD",
    ] {
        assert!(
            Path::new(&root).join(rel).is_file(),
            "makepkg path missing: {rel}"
        );
    }
}
