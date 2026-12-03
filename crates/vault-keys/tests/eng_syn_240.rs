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

#[test]
fn eng_syn_240_101_reveal_returns_the_original_phrase() {
    let phrase = Phrase::generate();
    let store = MemoryStore::new();
    store_account_phrase(&store, &phrase).unwrap();
    let revealed = reveal_account_phrase(&store).unwrap();
    assert_eq!(revealed.words(), phrase.words());
}
