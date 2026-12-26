//! Dewey: `ENG.SYN.240.205.COR`: two vaults on one device keep their own saved keys.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use vault_keys::{
    derive_account, reveal_account_phrase, store_account_phrase, KeyError, MemoryStore,
    PartitionedSecretStore, Phrase, SealedFileStore, SecretStore, ACCOUNT_PHRASE_SECRET_NAME,
};

/// The one key store of a device, shared by its vaults.
#[derive(Clone, Default)]
struct Device(Arc<MemoryStore>);

impl SecretStore for Device {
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

fn open(device: &Device, root: &Path, account: Option<&Phrase>) -> PartitionedSecretStore {
    PartitionedSecretStore::open_with_vault_key(
        &root.join("vault"),
        &root.join("state"),
        Box::new(device.clone()),
    )
    .unwrap()
    .for_account(
        account
            .map(|phrase| hex::encode(derive_account(phrase).signing.verifying_key().to_bytes())),
    )
}

#[test]
fn cntrl_f_312_two_vaults_keep_their_own_keys() {
    let (a_dir, b_dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (a, b) = (Phrase::generate(), Phrase::generate());
    let device = Device::default();
    store_account_phrase(&open(&device, a_dir.path(), Some(&a)), &a).unwrap();
    // A new vault: its account isn't known until its key is saved.
    let new_vault = open(&device, b_dir.path(), None);
    assert!(new_vault.get(ACCOUNT_PHRASE_SECRET_NAME).unwrap().is_none());
    store_account_phrase(&new_vault, &b).unwrap();
    assert_eq!(
        reveal_account_phrase(&new_vault).unwrap().words(),
        b.words()
    );

    let saved = |root: &Path, phrase: &Phrase| {
        reveal_account_phrase(&open(&device, root, Some(phrase))).map(|p| p.words())
    };
    assert_eq!(saved(a_dir.path(), &a).unwrap(), a.words());
    assert_eq!(saved(b_dir.path(), &b).unwrap(), b.words());

    open(&device, a_dir.path(), Some(&a))
        .delete(ACCOUNT_PHRASE_SECRET_NAME)
        .unwrap();
    assert!(saved(a_dir.path(), &a).is_err());
    assert_eq!(saved(b_dir.path(), &b).unwrap(), b.words());
}

#[test]
fn cntrl_f_312_old_shared_entry_is_used_only_by_its_own_vault() {
    let (a_dir, b_dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (a, b) = (Phrase::generate(), Phrase::generate());
    let device = Device::default();
    // Saved by an older version, straight under the shared name.
    store_account_phrase(&device, &a).unwrap();

    let mine = open(&device, a_dir.path(), Some(&a));
    assert_eq!(reveal_account_phrase(&mine).unwrap().words(), a.words());
    let other = open(&device, b_dir.path(), Some(&b));
    assert!(reveal_account_phrase(&other).is_err());

    // Neither saving nor removing another vault's key changes it.
    store_account_phrase(&other, &b).unwrap();
    other.delete(ACCOUNT_PHRASE_SECRET_NAME).unwrap();
    let old = device.get(ACCOUNT_PHRASE_SECRET_NAME).unwrap().unwrap();
    assert_eq!(old, a.words().as_bytes());

    // A vault too old to say whose it is still gets the old entry.
    fs::create_dir_all(b_dir.path().join("vault")).unwrap();
    fs::write(b_dir.path().join("vault/vault.sqlite"), b"old").unwrap();
    let unknown = open(&device, b_dir.path(), None);
    assert_eq!(reveal_account_phrase(&unknown).unwrap().words(), a.words());
}

#[test]
fn cntrl_f_312_not_saving_never_empties_the_old_file() {
    let dir = tempfile::tempdir().unwrap();
    let (vault, state) = (dir.path().join("vault"), dir.path().join("state"));
    let phrase = Phrase::generate();
    let old_file = || {
        SealedFileStore::open(
            vault_keys::legacy_sibling_secrets_path(&vault),
            "central-local-v1",
        )
        .unwrap()
    };
    store_account_phrase(&old_file(), &phrase).unwrap();

    let store = PartitionedSecretStore::open_without_saving_key(&vault, &state).unwrap();
    // The owner chose to enter the key, so the old copy doesn't open the vault either.
    assert!(reveal_account_phrase(&store).is_err());
    drop(store);
    assert_eq!(
        reveal_account_phrase(&old_file()).unwrap().words(),
        phrase.words()
    );
}
