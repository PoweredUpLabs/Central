//! Dewey: `ENG.SYN.210.402.COR` — ciphertext relay, retarget without rewriting objects.

use db_core::{ObjectType, VaultManager};
use db_sync::{ensure_ciphertext, point_space_at_relay, CiphertextRelay};

#[test]
fn eng_syn_210_402_ciphertext_relay_retarget_does_not_rewrite_objects() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = vault.create_space("Relay", true).unwrap();
    let page = vault
        .create_object(&space.space_id, ObjectType::Page, "Sealed", None)
        .unwrap();
    let before = vault.get_object(&page.id).unwrap().unwrap();

    let plaintext = br#"{"object_type":"page","public_properties":{"name":"Sealed"}}"#;
    assert!(ensure_ciphertext(plaintext).is_err());
    let mut relay_a = CiphertextRelay::new();
    assert!(relay_a.store(&space.space_id, plaintext).is_err());

    let ciphertext = [0xC3, 0x28, 0xFF, 0x01, 0xFE, 0x80];
    let cid = relay_a.store(&space.space_id, &ciphertext).unwrap();
    assert_eq!(relay_a.get(&cid).unwrap(), &ciphertext);

    let moved = point_space_at_relay(
        &vault,
        &space.space_id,
        "https://relay-b.central.example/space",
    )
    .unwrap();
    assert_eq!(
        moved.relay_url.as_deref(),
        Some("https://relay-b.central.example/space")
    );
    let after = vault.get_object(&page.id).unwrap().unwrap();
    assert_eq!(after, before);

    let mut relay_b = CiphertextRelay::new();
    let copied = relay_a.get(&cid).unwrap().to_vec();
    let cid_b = relay_b.store(&space.space_id, &copied).unwrap();
    assert_eq!(cid_b, cid);
    assert_eq!(relay_b.get(&cid_b).unwrap(), &ciphertext);
    let still = vault.get_object(&page.id).unwrap().unwrap();
    assert_eq!(still, before);
}
