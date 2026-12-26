//! Acceptance tests for `ENG.SYN.240.*.COR` (secret storage and wipe).

use vault_keys::{
    derive_account, new_device, new_space_keys, pin_verifier, reveal_account_phrase,
    store_account_phrase, MemoryStore, Phrase, SealedFileStore, SecretStore,
};

#[cfg(target_os = "linux")]
use vault_keys::SecretServiceStore;

#[test]
fn eng_syn_240_201_secret_store_round_trip() {
    let store = MemoryStore::new();
    store.put("device-key", b"secret-bytes").unwrap();
    assert_eq!(
        store.get("device-key").unwrap().as_deref(),
        Some(&b"secret-bytes"[..])
    );
    store.delete("device-key").unwrap();
    assert_eq!(store.get("device-key").unwrap(), None);
}

/// Requires a running desktop Secret Service (e.g. gnome-keyring / kwallet).
///
/// ```text
/// cargo test -p vault-keys eng_syn_240_201_secret_service_round_trip -- --ignored
/// ```
#[test]
#[cfg(target_os = "linux")]
#[ignore = "needs a running OS Secret Service / keyring on the desktop"]
fn eng_syn_240_201_secret_service_round_trip() {
    let store = SecretServiceStore::new();
    let name = format!("central-test-{}", std::process::id());
    store.put(&name, b"ss-secret").unwrap();
    assert_eq!(
        store.get(&name).unwrap().as_deref(),
        Some(&b"ss-secret"[..])
    );
    store.delete(&name).unwrap();
    assert_eq!(store.get(&name).unwrap(), None);
}

#[test]
fn eng_syn_240_202_sealed_file_store_needs_passphrase_and_is_0600() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("secrets.bin");

    assert!(SealedFileStore::open(&path, "").is_err());

    {
        let store = SealedFileStore::open(&path, "correct horse").unwrap();
        store.put("wrap", b"account-wrap").unwrap();
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta = std::fs::metadata(&path).unwrap();
        assert_eq!(meta.permissions().mode() & 0o777, 0o600);
    }

    assert!(SealedFileStore::open(&path, "wrong passphrase").is_err());

    let store = SealedFileStore::open(&path, "correct horse").unwrap();
    assert_eq!(
        store.get("wrap").unwrap().as_deref(),
        Some(&b"account-wrap"[..])
    );
}

#[test]
fn eng_syn_240_203_pin_is_not_stored() {
    let pin = "2468";
    let salt = [7u8; 16];
    let verifier = pin_verifier(pin, &salt);
    let stored = verifier.to_vec();
    assert!(!stored.windows(pin.len()).any(|w| w == pin.as_bytes()));
    assert_ne!(stored, pin.as_bytes());

    assert_eq!(pin_verifier(pin, &salt), verifier);
    assert_ne!(pin_verifier("0000", &salt), verifier);
}

#[test]
fn eng_syn_240_204_debug_output_is_redacted() {
    let phrase = Phrase::generate();
    let account = derive_account(&phrase);
    let device = new_device(&account, 42);
    let space = new_space_keys();
    let store = MemoryStore::new();

    let dumps = [
        format!("{phrase:?}"),
        format!("{account:?}"),
        format!("{device:?}"),
        format!("{:?}", device.certificate),
        format!("{space:?}"),
        format!("{store:?}"),
    ];
    for dump in dumps {
        assert!(
            dump.contains("<redacted>"),
            "expected redacted debug, got {dump}"
        );
        assert!(!dump.contains(&phrase.words()));
    }
}

/// Dewey: `ENG.SYN.240.205.COR` — vault key in the OS credential store, not under vault data.
#[test]
fn eng_syn_240_205_vault_key_not_written_under_vault_data_dir() {
    use std::fs;
    use vault_keys::{
        host_device_secrets_path, locate_vault_key, secret_service_label,
        windows_credential_target, PartitionedSecretStore, VaultKeyLocation,
        ACCOUNT_PHRASE_SECRET_NAME, OS_STORE_SERVICE,
    };

    let cred = MemoryStore::new();
    let dir = tempfile::tempdir().unwrap();
    let vault_data = dir.path().join("vault");
    let host_state = dir.path().join("state");
    fs::create_dir_all(vault_data.join("automerge")).unwrap();
    fs::write(vault_data.join("vault.sqlite"), b"sqlite").unwrap();
    let store =
        PartitionedSecretStore::open_with_vault_key(&vault_data, &host_state, Box::new(cred))
            .unwrap();
    let phrase = Phrase::generate();
    store_account_phrase(&store, &phrase).unwrap();
    store
        .put("central.device.secret", b"device-key-bytes")
        .unwrap();
    assert!(
        store.get(ACCOUNT_PHRASE_SECRET_NAME).unwrap().is_some(),
        "vault key must be in the credential backend"
    );
    let needle = phrase.words();
    let mut stack = vec![vault_data.clone()];
    while let Some(path) = stack.pop() {
        for entry in fs::read_dir(&path).unwrap() {
            let entry = entry.unwrap();
            let p = entry.path();
            if entry.file_type().unwrap().is_dir() {
                stack.push(p);
                continue;
            }
            let bytes = fs::read(&p).unwrap();
            let text = String::from_utf8_lossy(&bytes);
            assert!(
                !text.contains(&needle),
                "vault data file {p:?} must not contain the vault key"
            );
            assert!(
                !bytes.windows(needle.len()).any(|w| w == needle.as_bytes()),
                "vault data file {p:?} must not contain vault key bytes"
            );
        }
    }
    let device_file = host_device_secrets_path(&host_state);
    assert!(
        device_file.is_file(),
        "device secrets must be sealed on disk"
    );
    assert!(
        !device_file.starts_with(&vault_data),
        "device secrets must live outside the vault data tree"
    );

    // Recovery looks for the key where the store put it.
    let os = MemoryStore::new();
    store_account_phrase(&os, &phrase).unwrap();
    assert_eq!(
        locate_vault_key(Some(&os), &host_state, None).unwrap().0,
        VaultKeyLocation::OsStore
    );
    // Saved keys open only while these names stay the same on every system.
    assert_eq!(OS_STORE_SERVICE, "central");
    assert_eq!(ACCOUNT_PHRASE_SECRET_NAME, "central.account.phrase");
    assert_eq!(
        windows_credential_target(ACCOUNT_PHRASE_SECRET_NAME),
        "central.account.phrase.central"
    );
    assert_eq!(
        secret_service_label(ACCOUNT_PHRASE_SECRET_NAME),
        "central:central.account.phrase"
    );
}

#[test]
fn eng_syn_240_101_reveal_returns_the_original_phrase() {
    let phrase = Phrase::generate();
    let store = MemoryStore::new();
    store_account_phrase(&store, &phrase).unwrap();
    let revealed = reveal_account_phrase(&store).unwrap();
    assert_eq!(revealed.words(), phrase.words());
}

/// Other names keep the folder they had (CNTRL-B-019).
#[test]
fn cntrl_b_019_state_folder_uses_the_whole_name() {
    use std::path::Path;
    use vault_keys::{default_host_state_dir, old_host_state_dir};
    for (vault, state, old) in [
        ("x/vault", "x/state", None),
        ("x/Central", "x/Central.host-state", None),
        ("x/Central/", "x/Central.host-state", None),
        ("x/.hidden", "x/.hidden.host-state", None),
        ("x.y/Central", "x.y/Central.host-state", None),
        (
            "x/Home 1.a",
            "x/Home 1.a.host-state",
            Some("x/Home 1.host-state"),
        ),
    ] {
        assert_eq!(default_host_state_dir(Path::new(vault)), Path::new(state));
        assert_eq!(
            old_host_state_dir(Path::new(vault)).as_deref(),
            old.map(Path::new)
        );
    }
}
