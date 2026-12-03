//! Acceptance tests for `ENG.SYN.230.*.COR` (vault key hierarchy).

use bip39::{Language, Mnemonic};
use vault_keys::{
    derive_account, new_device, new_space_keys, open, seal, unwrap_space_keys, verify_device,
    wrap_space_keys, Phrase,
};

#[test]
fn eng_syn_230_201_phrase_has_12_words_and_checksum() {
    let phrase = Phrase::generate();
    let phrase_words = phrase.words();
    let words: Vec<&str> = phrase_words.split_whitespace().collect();
    assert_eq!(words.len(), 12);
    for word in &words {
        assert!(
            bip39::Language::English.find_word(word).is_some(),
            "word {word} not in BIP-39 English list"
        );
    }

    // Known-invalid: twelve English words with a broken checksum (last word
    // should be "about" for all-abandon entropy). Avoids the 1/16 chance that
    // swapping one random word still passes BIP-39 CS.
    let bad = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon";
    assert!(Phrase::parse(bad).is_err());

    // Official BIP-39 test vector for 128-bit entropy.
    let entropy = [0u8; 16];
    let mnemonic = Mnemonic::from_entropy_in(Language::English, &entropy).unwrap();
    assert_eq!(
        mnemonic.to_string(),
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"
    );
    let parsed = Phrase::parse(&mnemonic.to_string()).unwrap();
    assert_eq!(parsed.words().split_whitespace().count(), 12);
}

#[test]
fn eng_syn_230_202_same_phrase_same_identity() {
    let phrase = Phrase::parse(
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
    )
    .unwrap();
    let a = derive_account(&phrase);
    let b = derive_account(&phrase);
    assert_eq!(
        a.signing.verifying_key().to_bytes(),
        b.signing.verifying_key().to_bytes()
    );
    assert_eq!(a.wrap_key, b.wrap_key);

    let other = Phrase::generate();
    let c = derive_account(&other);
    assert_ne!(
        a.signing.verifying_key().to_bytes(),
        c.signing.verifying_key().to_bytes()
    );
}

#[test]
fn eng_syn_230_203_device_certificate_verifies() {
    let phrase = Phrase::generate();
    let account = derive_account(&phrase);
    let device = new_device(&account, 1_700_000_000_000);
    verify_device(&account.signing.verifying_key(), &device.certificate).unwrap();

    let other = derive_account(&Phrase::generate());
    let foreign = new_device(&other, 1_700_000_000_000);
    assert!(verify_device(&account.signing.verifying_key(), &foreign.certificate).is_err());
}

#[test]
fn eng_syn_230_204_space_keys_wrap_and_unwrap() {
    let account = derive_account(&Phrase::generate());
    let keys = new_space_keys();
    let wrapped = wrap_space_keys(&account, &keys);
    let opened = unwrap_space_keys(&account, &wrapped).unwrap();
    assert_eq!(opened.key_id, keys.key_id);
    assert_eq!(opened.read_key, keys.read_key);
    assert_eq!(opened.routing_key, keys.routing_key);

    let other = derive_account(&Phrase::generate());
    assert!(unwrap_space_keys(&other, &wrapped).is_err());
}

#[test]
fn eng_syn_230_401_tampered_or_misbound_payload_fails() {
    let keys = new_space_keys();
    let space_id = b"space-a";
    let object_id = b"object-1";
    let mut aad = Vec::new();
    aad.extend_from_slice(space_id);
    aad.extend_from_slice(object_id);
    aad.extend_from_slice(&keys.key_id);

    let sealed = seal(&keys.read_key, &aad, b"hello vault");

    let mut tampered = sealed.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0x01;
    assert!(open(&keys.read_key, &aad, &tampered).is_err());

    let mut bad_space = Vec::new();
    bad_space.extend_from_slice(b"space-b");
    bad_space.extend_from_slice(object_id);
    bad_space.extend_from_slice(&keys.key_id);
    assert!(open(&keys.read_key, &bad_space, &sealed).is_err());

    let mut bad_object = Vec::new();
    bad_object.extend_from_slice(space_id);
    bad_object.extend_from_slice(b"object-2");
    bad_object.extend_from_slice(&keys.key_id);
    assert!(open(&keys.read_key, &bad_object, &sealed).is_err());

    let mut bad_key_id = Vec::new();
    bad_key_id.extend_from_slice(space_id);
    bad_key_id.extend_from_slice(object_id);
    let mut other_id = keys.key_id;
    other_id[0] ^= 0xff;
    bad_key_id.extend_from_slice(&other_id);
    assert!(open(&keys.read_key, &bad_key_id, &sealed).is_err());
}

#[test]
fn eng_syn_230_402_routing_key_cannot_open_content() {
    let keys = new_space_keys();
    let mut aad = Vec::new();
    aad.extend_from_slice(b"space-a");
    aad.extend_from_slice(b"object-1");
    aad.extend_from_slice(&keys.key_id);

    let sealed = seal(&keys.read_key, &aad, b"private content");
    assert_eq!(
        open(&keys.read_key, &aad, &sealed).unwrap(),
        b"private content"
    );
    assert!(open(&keys.routing_key, &aad, &sealed).is_err());

    // Routing metadata seals under the routing key and cannot be opened with the read key.
    let meta = seal(&keys.routing_key, &aad, b"routing-meta");
    assert_eq!(
        open(&keys.routing_key, &aad, &meta).unwrap(),
        b"routing-meta"
    );
    assert!(open(&keys.read_key, &aad, &meta).is_err());
}
