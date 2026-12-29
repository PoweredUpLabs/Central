//! `CNTRL-B-009`: only a Central program reaches the real saved key, and a key in the old
//! sibling file is deleted only when the saved one is the same.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use vault_keys::{
    legacy_sibling_secrets_path, os_vault_key_store, real_profile_in_use, KeyError, MemoryStore,
    PartitionedSecretStore, SealedFileStore, SecretStore, ACCOUNT_PHRASE_SECRET_NAME,
};

/// Same value as the old sibling file's fixed passphrase.
const LEGACY_PASSPHRASE: &str = "central-local-v1";

/// A saved-key slot the test can still look into after handing it to the store.
#[derive(Clone, Default)]
struct Slot(Arc<MemoryStore>);

impl SecretStore for Slot {
    fn put(&self, name: &str, secret: &[u8]) -> Result<(), KeyError> {
        self.0.put(name, secret)
    }
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, KeyError> {
        self.0.get(name)
    }
    fn delete(&self, name: &str) -> Result<(), KeyError> {
        self.0.delete(name)
    }
}

/// Opens a vault that has `old` in its sibling file and `saved` in the slot. Returns what
/// is in each afterwards, as (old file, slot).
fn open_with(old: &[u8], saved: Option<&[u8]>) -> (Option<Vec<u8>>, Option<Vec<u8>>) {
    let dir = tempfile::tempdir().unwrap();
    let vault = dir.path().join("vault");
    let legacy = legacy_sibling_secrets_path(&vault);
    SealedFileStore::open(&legacy, LEGACY_PASSPHRASE)
        .unwrap()
        .put(ACCOUNT_PHRASE_SECRET_NAME, old)
        .unwrap();
    let slot = Slot::default();
    if let Some(saved) = saved {
        slot.put(ACCOUNT_PHRASE_SECRET_NAME, saved).unwrap();
    }
    PartitionedSecretStore::open_with_vault_key(
        &vault,
        &dir.path().join("state"),
        Box::new(slot.clone()),
    )
    .unwrap();
    let left = SealedFileStore::open(&legacy, LEGACY_PASSPHRASE)
        .unwrap()
        .get(ACCOUNT_PHRASE_SECRET_NAME)
        .unwrap();
    (left, slot.get(ACCOUNT_PHRASE_SECRET_NAME).unwrap())
}

#[test]
fn cntrl_b_009_different_saved_key_keeps_the_old_file_key() {
    let (left, saved) = open_with(b"this vault", Some(b"another vault"));
    assert_eq!(left.as_deref(), Some(&b"this vault"[..]));
    assert_eq!(saved.as_deref(), Some(&b"another vault"[..]));
}

#[test]
fn cntrl_b_009_old_file_key_goes_once_the_same_key_is_saved() {
    for saved in [None, Some(&b"this vault"[..])] {
        let (left, saved) = open_with(b"this vault", saved);
        assert_eq!(left, None);
        assert_eq!(saved.as_deref(), Some(&b"this vault"[..]));
    }
}

#[test]
fn cntrl_b_009_tests_cannot_reach_the_real_key() {
    assert!(!real_profile_in_use());
    if let Ok(store) = os_vault_key_store() {
        // Refused before the OS is asked, so this never touches the real entry.
        assert!(store.get(ACCOUNT_PHRASE_SECRET_NAME).is_err());
        assert!(store.get("central.plugin.any.token").is_err());
    }

    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    let store = PartitionedSecretStore::open(&dir.path().join("vault"), &state).unwrap();
    store.put(ACCOUNT_PHRASE_SECRET_NAME, b"test key").unwrap();
    assert!(
        state.join("vault-key.secrets").is_file(),
        "a test's key goes to a file in its own folder"
    );
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "target") {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn cntrl_b_009_only_central_programs_use_the_real_profile() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for top in ["apps", "crates", "extensions", "plugins"] {
        rust_files(&root.join(top), &mut files);
    }
    let call = concat!("use_real_", "profile()");
    let mut callers: Vec<String> = files
        .iter()
        .filter(|path| !path.ends_with("vault-keys/src/profile.rs"))
        .filter(|path| fs::read_to_string(path).unwrap().contains(call))
        .map(|path| {
            path.strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();
    callers.sort();
    assert_eq!(
        callers,
        [
            "apps/central-shell/src/main.rs",
            "plugins/ai/src/bin/central-talk-tray.rs"
        ]
    );
}
