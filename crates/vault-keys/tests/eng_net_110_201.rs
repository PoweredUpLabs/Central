//! Dewey: `ENG.NET.110.201.COR` — Central Network vault ID derivation.

use vault_keys::{
    derive_account, derive_network_signing_from_wrap_key, derive_network_vault_id,
    derive_network_vault_id_from_wrap_key, Phrase,
};

#[test]
fn eng_net_110_201_vault_id_is_stable_and_distinct_from_account_pubkey() {
    let phrase = Phrase::parse(
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
    )
    .unwrap();
    let account = derive_account(&phrase);
    let id_a = derive_network_vault_id(&phrase);
    let id_b = derive_network_vault_id_from_wrap_key(&account.wrap_key);
    assert_eq!(id_a, id_b);
    assert_eq!(id_a.len(), 64);
    assert_ne!(
        id_a,
        hex::encode(account.signing.verifying_key().to_bytes()),
        "vault ID must not be the account public key"
    );

    let other = Phrase::generate();
    let id_other = derive_network_vault_id(&other);
    assert_ne!(id_a, id_other);
}

#[test]
fn eng_net_110_201_network_signing_key_is_stable() {
    let phrase = Phrase::generate();
    let account = derive_account(&phrase);
    let a = derive_network_signing_from_wrap_key(&account.wrap_key);
    let b = derive_network_signing_from_wrap_key(&account.wrap_key);
    assert_eq!(a.verifying_key().to_bytes(), b.verifying_key().to_bytes());
    assert_ne!(
        a.verifying_key().to_bytes(),
        account.signing.verifying_key().to_bytes()
    );
}
