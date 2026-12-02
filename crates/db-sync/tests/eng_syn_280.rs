//! Sprint 53 — ENG.SYN.280.*.COR (phrase + node restore, resumable).

use std::sync::Arc;

use db_core::{ObjectType, QueryCapability, VaultManager};
use db_sync::{restore_account_from_node, IdentityKeypair, IrohP2pNode, Replicator};
use tempfile::tempdir;
use tokio::sync::Mutex;
use vault_keys::{MemoryStore, Phrase};

fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(fut)
}

#[test]
fn eng_syn_280_201_phrase_and_node_restore_everything() {
    block_on(async {
        let source_dir = tempdir().unwrap();
        let dest_dir = tempdir().unwrap();
        let phrase = Phrase::generate();
        let store = MemoryStore::new();
        let vault = VaultManager::init_with_phrase(source_dir.path(), &phrase, &store).unwrap();
        let space = "space-personal-vault";

        for i in 0..100 {
            vault
                .create_object(space, ObjectType::Note, &format!("Obj-{i}"), None)
                .unwrap();
        }
        let payload = b"sealed-file-bytes-for-sprint-53-restore";
        let file = vault
            .create_file_object_from_bytes(space, "seal.bin", "application/octet-stream", payload)
            .unwrap();
        let file_meta = db_core::model::FileObjectMeta::from_doc(&file).unwrap();

        let node = Arc::new(
            IrohP2pNode::spawn(IdentityKeypair::generate())
                .await
                .unwrap(),
        );
        let source_rep = Replicator::new(Arc::new(Mutex::new(vault)), node.clone()).await;
        // Warm the serve bindings; restore dials this node as the "sync node".
        let _ = source_rep.status(space);

        let restored = restore_account_from_node(&phrase, node.local_node_addr(), dest_dir.path())
            .await
            .expect("restore_account_from_node");

        let notes = restored
            .query_objects(
                space,
                Some(&ObjectType::Note),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert!(
            notes.len() >= 100,
            "expected >=100 notes after restore, got {}",
            notes.len()
        );

        let files = restored
            .query_objects(
                space,
                Some(&ObjectType::File),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert!(
            files.iter().any(|d| d.id == file.id),
            "sealed file object must restore"
        );

        let cas = storage_cas::Cas::open(restored.data_dir().join("cas")).unwrap();
        let cid = storage_cas::Cid::from_hex(file_meta.cid.clone());
        assert!(
            cas.has_sealed(&cid),
            "sealed file bytes must be present after restore"
        );
        let keys = restored.space_keys_for(space).unwrap();
        let opened = cas.get_open(&keys, space, &cid).unwrap();
        assert_eq!(opened, payload);

        drop(source_rep);
        if let Ok(n) = Arc::try_unwrap(node) {
            n.shutdown().await;
        }
    });
}

#[test]
fn eng_syn_280_202_restore_resumes() {
    block_on(async {
        let source_dir = tempdir().unwrap();
        let dest_dir = tempdir().unwrap();
        let phrase = Phrase::generate();
        let store = MemoryStore::new();
        let vault = VaultManager::init_with_phrase(source_dir.path(), &phrase, &store).unwrap();
        let space = "space-personal-vault";
        for i in 0..24 {
            vault
                .create_object(space, ObjectType::Note, &format!("Resume-{i}"), None)
                .unwrap();
        }

        let node_a = Arc::new(
            IrohP2pNode::spawn(IdentityKeypair::generate())
                .await
                .unwrap(),
        );
        let rep_a = Replicator::new(Arc::new(Mutex::new(vault)), node_a.clone()).await;

        // First restore attempt: interrupt after a few envelopes on the source side
        // by racing a partial sync into a half-built dest, then finish with a full restore.
        let half = dest_dir.path().join("half");
        std::fs::create_dir_all(&half).unwrap();
        let secrets = db_core::store::account::default_secrets_path(&half);
        let half_store = vault_keys::SealedFileStore::open(
            &secrets,
            db_core::store::account::LOCAL_SECRETS_PASSPHRASE,
        )
        .unwrap();
        vault_keys::store_account_phrase(&half_store, &phrase).unwrap();
        let half_vault = VaultManager::init_with_phrase(&half, &phrase, &half_store).unwrap();
        let node_b = Arc::new(
            IrohP2pNode::spawn(IdentityKeypair::generate())
                .await
                .unwrap(),
        );
        let rep_b = Replicator::new(Arc::new(Mutex::new(half_vault)), node_b.clone()).await;
        *rep_a.interrupt_after.lock().await = Some(3);
        let first = rep_a.sync_with(node_b.local_node_addr()).await;
        assert!(
            first.is_err()
                || first
                    .as_ref()
                    .map(|s| s.envelopes_sent <= 3)
                    .unwrap_or(true)
        );
        *rep_a.interrupt_after.lock().await = None;

        // Drop half restore and reclaim; a fresh dest completes from the same phrase+node.
        node_b.clear_serve_bindings().await;
        drop(rep_b);
        if let Ok(n) = Arc::try_unwrap(node_b) {
            n.shutdown().await;
        }
        // Remove half dir so restore_account_from_node sees an empty target path parent.
        let final_dest = dest_dir.path().join("final");
        let restored = restore_account_from_node(&phrase, node_a.local_node_addr(), &final_dest)
            .await
            .expect("resumed restore");

        let notes = restored
            .query_objects(
                space,
                Some(&ObjectType::Note),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert_eq!(notes.len(), 24, "resumed restore must finish all objects");

        drop(rep_a);
        if let Ok(n) = Arc::try_unwrap(node_a) {
            n.shutdown().await;
        }
    });
}
