//! Central vault key hierarchy (sprint 36).
//!
//! Behaviour-only crypto for the Linux MVP: BIP-39 phrase, HKDF-derived account
//! identity and wrap key, device certificates, per-space keys with `key_id`
//! rotation hooks, AES-256-GCM sealing, and secret stores.
//! Wiring into the vault is sprint 42. No any-sync wire protocol.

#![forbid(unsafe_code)]

mod credential;
mod derive;
mod keystore;
mod network;
mod phrase;
mod profile;
mod seal;
mod wrapped_key;

#[cfg(any(windows, target_os = "macos"))]
pub use credential::KeyringStore;
#[cfg(windows)]
pub use credential::WindowsCredentialStore;
pub use credential::{
    custom_state_dir, default_host_state_dir, forget_vault_key, host_device_secrets_path,
    legacy_sibling_secrets_path, locate_vault_key, old_host_state_dir, os_vault_key_store,
    vault_key_entry_name, vault_key_location, windows_credential_target, windows_recovery_script,
    PartitionedSecretStore, VaultKeyLocation,
};
pub use derive::{
    derive_account, derive_space_keys, new_device, new_space_keys, rotate_space_keys,
    unwrap_space_keys, verify_device, wrap_space_keys, AccountKeys, DeviceCertificate, DeviceKey,
    SpaceKeys,
};
pub use keystore::{
    pin_verifier, reveal_account_phrase, secret_service_label, store_account_phrase, MemoryStore,
    SealedFileStore, SecretServiceStore, SecretStore, ACCOUNT_PHRASE_SECRET_NAME, OS_STORE_SERVICE,
};
pub use network::{
    derive_network_signing_from_wrap_key, derive_network_signing_key, derive_network_vault_id,
    derive_network_vault_id_from_wrap_key,
};
pub use phrase::Phrase;
pub use profile::{isolated_profile_dir, real_profile_in_use, use_real_profile, TEST_ENTRY_PREFIX};
pub use seal::{is_aes_sealed, open, seal, seal_legacy_for_test, KeyError};
pub use wrapped_key::{is_password_wrapped, unwrap_with_password, wrap_with_password};
