//! Sprint 42: ENG.SYN.250.*.COR

use std::sync::Arc;

use db_core::{ObjectType, PropertyValue, QueryCapability, VaultManager};
use db_sync::{IdentityKeypair, IrohP2pNode, Replicator};
use tempfile::tempdir;
use tokio::sync::Mutex;
use vault_keys::{derive_account, new_device, MemoryStore, Phrase};

fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(fut)
}
fn two_vaults_same_phrase() -> (
    tempfile::TempDir,
    tempfile::TempDir,
    Phrase,
    MemoryStore,
    MemoryStore,
    VaultManager,
    VaultManager,
) {
    let a_dir = tempdir().unwrap();
    let b_dir = tempdir().unwrap();
    let phrase = Phrase::generate();
    let store_a = MemoryStore::new();
    let store_b = MemoryStore::new();
    let vault_a = VaultManager::init_with_phrase(a_dir.path(), &phrase, &store_a).unwrap();
    let vault_b = VaultManager::init_with_phrase(b_dir.path(), &phrase, &store_b).unwrap();
    (a_dir, b_dir, phrase, store_a, store_b, vault_a, vault_b)
}

#[test]
fn eng_syn_250_201_routing_key_reads_ids_not_content() {
    let dir = tempdir().unwrap();
    let store = MemoryStore::new();
    let phrase = Phrase::generate();
    let vault = VaultManager::init_with_phrase(dir.path(), &phrase, &store).unwrap();
    let space = "space-personal-vault";
    let marker = "SECRET_CONTENT_BODY_42";
    let doc = vault
        .create_object(space, ObjectType::Note, marker, None)
        .unwrap();
    let env = vault
        .export_envelopes(space, &doc.id, &[])
        .unwrap()
        .into_iter()
        .next()
        .expect("envelope");

    // Routing fields are plaintext on the envelope.
    assert_eq!(env.object_id, doc.id);
    assert_eq!(env.space_id, space);
    assert!(!env.hash.iter().all(|b| *b == 0));

    let sealed_str = String::from_utf8_lossy(&env.sealed_payload);
    assert!(!sealed_str.contains(marker));

    let crypto = vault.crypto().unwrap();
    let keys = crypto.space_keys_for(space).unwrap();
    // Routing key cannot open content.
    assert!(vault_keys::open(
        &keys.routing_key,
        &{
            let mut aad = Vec::new();
            aad.extend_from_slice(space.as_bytes());
            aad.extend_from_slice(doc.id.as_bytes());
            aad.extend_from_slice(&keys.key_id);
            aad
        },
        &env.sealed_payload[12..]
    )
    .is_err());
}

#[test]
fn eng_syn_250_202_only_missing_changes_are_sent() {
    block_on(async move {
        let (_a, _b, _p, _sa, _sb, vault_a, vault_b) = two_vaults_same_phrase();
        let space = "space-personal-vault";
        let doc = vault_a
            .create_object(space, ObjectType::Task, "Shared", Some("Open"))
            .unwrap();
        let envs = vault_a.export_envelopes(space, &doc.id, &[]).unwrap();
        vault_b.import_envelopes(&envs).unwrap();

        vault_a
            .set_property_value(&doc.id, "note", PropertyValue::Text("one".into()), true)
            .unwrap();
        let before = vault_b.object_heads(&doc.id).unwrap();
        assert!(
            !before.is_empty(),
            "peer should already have heads after import"
        );
        let all = vault_a.export_envelopes(space, &doc.id, &[]).unwrap();
        let missing = vault_a.export_envelopes(space, &doc.id, &before).unwrap();
        assert!(
            !missing.is_empty(),
            "new edit must produce at least one envelope"
        );
        assert!(
            missing.len() < all.len(),
            "peer heads must suppress already-held changes ({} missing of {})",
            missing.len(),
            all.len()
        );
    });
}

#[test]
fn eng_syn_250_203_bad_signature_and_unknown_device_rejected() {
    let (_a, _b, _p, _sa, _sb, vault_a, vault_b) = two_vaults_same_phrase();
    let space = "space-personal-vault";
    let doc = vault_a
        .create_object(space, ObjectType::Note, "Sig", None)
        .unwrap();
    let mut envs = vault_a.export_envelopes(space, &doc.id, &[]).unwrap();
    assert!(!envs.is_empty());
    for env in &mut envs {
        if !env.signature.is_empty() {
            env.signature[0] ^= 0xff;
        }
    }
    let report = vault_b.import_envelopes(&envs).unwrap();
    assert_eq!(report.applied, 0);
    assert!(!report.rejected.is_empty());

    // Unknown device: drop the carried certificate so B cannot bootstrap trust.
    let mut envs = vault_a.export_envelopes(space, &doc.id, &[]).unwrap();
    for env in &mut envs {
        env.device_cert.clear();
    }
    let report = vault_b.import_envelopes(&envs).unwrap();
    assert!(
        report.rejected.iter().any(|(_, r)| r.contains("unknown")),
        "rejected={:?}",
        report.rejected
    );
}

#[test]
fn eng_syn_250_204_interrupted_sync_resumes() {
    block_on(async move {
        let (_da, _db, phrase, store_a, store_b, vault_a, vault_b) = two_vaults_same_phrase();
        let space = "space-personal-vault";
        for i in 0..8 {
            vault_a
                .create_object(space, ObjectType::Note, &format!("N{i}"), None)
                .unwrap();
        }
        let node_a = Arc::new(
            IrohP2pNode::spawn(IdentityKeypair::generate())
                .await
                .unwrap(),
        );
        let node_b = Arc::new(
            IrohP2pNode::spawn(IdentityKeypair::generate())
                .await
                .unwrap(),
        );
        let rep_a = Replicator::new(Arc::new(Mutex::new(vault_a)), node_a.clone()).await;
        let rep_b = Replicator::new(Arc::new(Mutex::new(vault_b)), node_b.clone()).await;
        *rep_a.interrupt_after.lock().await = Some(2);

        let addr_b = node_b.local_node_addr();
        let first = rep_a.sync_with(addr_b.clone()).await;
        assert!(
            first.is_err()
                || first
                    .as_ref()
                    .map(|s| s.envelopes_sent <= 2)
                    .unwrap_or(true)
        );

        *rep_a.interrupt_after.lock().await = None;
        let _ = phrase;
        let _ = store_a;
        let _ = store_b;
        // Resume
        let summary = rep_a.sync_with(addr_b).await.unwrap();
        assert!(
            summary.spaces_synced.contains(&space.to_string()) || !summary.spaces_synced.is_empty()
        );

        let vault_a = rep_a.vault.lock().await;
        let vault_b = rep_b.vault.lock().await;
        let page_a = vault_a
            .query_page(
                &db_core::ObjectQuery {
                    space_id: space.into(),
                    object_types: vec![ObjectType::Note],
                    filters: vec![],
                    sort: vec![],
                    offset: 0,
                    limit: 100,
                },
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        let page_b = vault_b
            .query_page(
                &db_core::ObjectQuery {
                    space_id: space.into(),
                    object_types: vec![ObjectType::Note],
                    filters: vec![],
                    sort: vec![],
                    offset: 0,
                    limit: 100,
                },
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert_eq!(page_a.rows.len(), page_b.rows.len());
        // No duplicate change rows: count hashes.
        let conn = rusqlite::Connection::open(vault_b.data_dir().join("vault.sqlite")).unwrap();
        let n: i64 = conn
            .query_row("SELECT COUNT(*) FROM changes", [], |r| r.get(0))
            .unwrap();
        let distinct: i64 = conn
            .query_row("SELECT COUNT(DISTINCT hash) FROM changes", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, distinct);
    });
}

#[test]
fn eng_syn_250_205_new_space_appears_on_second_device() {
    block_on(async move {
        let (_da, _db, _p, _sa, _sb, vault_a, vault_b) = two_vaults_same_phrase();
        let created = vault_a.create_space("Field Lab", true).unwrap();
        let t = vault_a
            .create_object(&created.space_id, ObjectType::Task, "One", Some("Open"))
            .unwrap();
        let _ = vault_a
            .create_object(&created.space_id, ObjectType::Note, "Two", None)
            .unwrap();
        // Minimal "view": create a View object
        let _ = vault_a
            .create_object(&created.space_id, ObjectType::View, "Grid", None)
            .unwrap();

        let node_a = Arc::new(
            IrohP2pNode::spawn(IdentityKeypair::generate())
                .await
                .unwrap(),
        );
        let node_b = Arc::new(
            IrohP2pNode::spawn(IdentityKeypair::generate())
                .await
                .unwrap(),
        );
        let rep_a = Replicator::new(Arc::new(Mutex::new(vault_a)), node_a.clone()).await;
        let rep_b = Replicator::new(Arc::new(Mutex::new(vault_b)), node_b.clone()).await;
        let _ = rep_a.sync_with(node_b.local_node_addr()).await.unwrap();

        let vault_b = rep_b.vault.lock().await;
        let spaces = vault_b.list_spaces().unwrap();
        assert!(
            spaces.iter().any(|s| s.space_id == created.space_id),
            "space missing on B"
        );
        let obj = vault_b.get_object(&t.id).unwrap();
        assert!(obj.is_some());
    });
}

#[test]
fn eng_syn_250_401_uncertified_device_refused() {
    let a_dir = tempdir().unwrap();
    let b_dir = tempdir().unwrap();
    let phrase_a = Phrase::generate();
    let phrase_b = Phrase::generate();
    let store_a = MemoryStore::new();
    let store_b = MemoryStore::new();
    let vault_a = VaultManager::init_with_phrase(a_dir.path(), &phrase_a, &store_a).unwrap();
    let vault_b = VaultManager::init_with_phrase(b_dir.path(), &phrase_b, &store_b).unwrap();
    let space = "space-personal-vault";
    let doc = vault_a
        .create_object(space, ObjectType::Note, "No", None)
        .unwrap();
    let envs = vault_a.export_envelopes(space, &doc.id, &[]).unwrap();
    let report = vault_b.import_envelopes(&envs).unwrap();
    assert_eq!(report.applied, 0);
    assert!(!report.rejected.is_empty());

    // Foreign device cert against A's account should fail verify.
    let account_a = derive_account(&phrase_a);
    let foreign = new_device(&derive_account(&phrase_b), 1);
    assert!(
        vault_keys::verify_device(&account_a.signing.verifying_key(), &foreign.certificate)
            .is_err()
    );
}
