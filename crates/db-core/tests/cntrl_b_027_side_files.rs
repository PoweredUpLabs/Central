//! CNTRL-B-027: JSON state files in the vault folder are sealed.

use std::fs;
use std::path::{Path, PathBuf};

use db_core::query_collection::DeviceDisplay;
use db_core::VaultManager;

const DENSITY: &str = "Zyxqdensity";
const HOME_SPACE: &str = "zyxqspace-home";

fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files_under(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn readable_in(root: &Path, words: &[&str]) -> Vec<String> {
    let mut files = Vec::new();
    files_under(root, &mut files);
    let mut found = Vec::new();
    for file in files {
        let mut bytes = fs::read(&file).unwrap();
        bytes.make_ascii_lowercase();
        for word in words {
            let word = word.to_ascii_lowercase();
            if bytes.windows(word.len()).any(|w| w == word.as_bytes()) {
                found.push(format!("{word} in {}", file.display()));
            }
        }
    }
    found
}

#[test]
fn cntrl_b_027_json_side_files_are_sealed() {
    let root = tempfile::tempdir().unwrap();
    let vault_dir = root.path().join("vault");
    let vault = VaultManager::init_or_load(&vault_dir).unwrap();
    let display = DeviceDisplay {
        density: DENSITY.to_string(),
        show_icons: false,
    };
    vault.set_device_display("view-1", &display).unwrap();
    vault.set_space_home_graph(HOME_SPACE).unwrap();

    assert_eq!(vault.device_display("view-1").unwrap().density, DENSITY);
    assert_eq!(
        vault.space_home_kind(HOME_SPACE).unwrap().as_deref(),
        Some("graph")
    );
    drop(vault);
    assert_eq!(
        readable_in(root.path(), &[DENSITY, HOME_SPACE]),
        Vec::<String>::new()
    );

    let vault = VaultManager::init_or_load(&vault_dir).unwrap();
    assert_eq!(vault.device_display("view-1").unwrap().density, DENSITY);
    assert_eq!(
        vault.space_home_kind(HOME_SPACE).unwrap().as_deref(),
        Some("graph")
    );
}

#[test]
fn cntrl_b_027_older_plain_side_files_still_load_and_are_sealed_on_next_write() {
    let root = tempfile::tempdir().unwrap();
    let vault_dir = root.path().join("vault");
    let vault = VaultManager::init_or_load(&vault_dir).unwrap();
    fs::write(
        vault_dir.join("space-home.json"),
        format!("{{\"homes\":{{\"{HOME_SPACE}\":\"graph\"}}}}"),
    )
    .unwrap();
    assert_eq!(
        vault.space_home_kind(HOME_SPACE).unwrap().as_deref(),
        Some("graph")
    );
    vault.set_space_home_graph("another-space").unwrap();
    drop(vault);
    assert_eq!(
        readable_in(root.path(), &[HOME_SPACE]),
        Vec::<String>::new()
    );
}
