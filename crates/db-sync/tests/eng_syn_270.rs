//! Sprint 49 — ENG.SYN.270.*.COR (blob transfer resume, opaque serve, open wait).

use std::sync::Arc;

use db_core::VaultManager;
use db_sync::{store_opaque_sealed_chunk, IdentityKeypair, IrohP2pNode, Replicator};
use storage_cas::{chunk_count, cid_raw_bytes, transfer_sealed_between, Cas, CHUNK_PLAINTEXT_MAX};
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
fn eng_syn_270_201_interrupted_blob_transfer_resumes() {
    block_on(async {
        let server_dir = tempdir().unwrap();
        let client_dir = tempdir().unwrap();
        let phrase = Phrase::generate();
        let store = MemoryStore::new();
        let vault = VaultManager::init_with_phrase(server_dir.path(), &phrase, &store).unwrap();
        let space = "space-personal-vault";
        let keys = vault.space_keys_for(space).unwrap();

        // Two chunks so an interrupt after the first leaves work to resume.
        let mut bytes = vec![3u8; CHUNK_PLAINTEXT_MAX + 128];
        for (i, b) in bytes.iter_mut().enumerate() {
            *b = (i % 199) as u8;
        }
        let doc = vault
            .create_file_object_from_bytes(space, "big.bin", "application/octet-stream", &bytes)
            .unwrap();
        let cid =
            storage_cas::Cid::from_hex(db_core::model::FileObjectMeta::from_doc(&doc).unwrap().cid);
        let server = Cas::open(vault.data_dir().join("cas")).unwrap();
        let client = Cas::open(client_dir.path().join("cas")).unwrap();

        let interrupted = transfer_sealed_between(
            &server,
            &client,
            &keys,
            space,
            &cid,
            bytes.len() as u64,
            Some(1), // fail after first Chunk
        )
        .await;
        assert!(interrupted.is_err(), "first transfer must interrupt");
        // Partial chunks may exist on client.
        assert!(
            client.read_sealed_chunk(&cid, 0).unwrap().is_some(),
            "resume should find the first chunk already stored"
        );

        // Second attempt resumes and completes.
        let opened = transfer_sealed_between(
            &server,
            &client,
            &keys,
            space,
            &cid,
            bytes.len() as u64,
            None,
        )
        .await
        .expect("resume");
        assert_eq!(opened, bytes);
    });
}

#[test]
fn eng_syn_270_202_node_serves_sealed_chunks() {
    // Depends on sprint 46 sync node (`apps/server-node` blob store + enroll).
    // Sprint 46 is not merged on this staging tip; client-side opaque serve is
    // covered here, and the closed-laptop node case is deferred.
    eprintln!(
        "DEFERRED: eng_syn_270_202_node_serves_sealed_chunks needs sprint 46 node (#46); \
         verifying opaque peer store/serve without a read key instead"
    );

    let dir = tempdir().unwrap();
    let cas = Cas::open(dir.path()).unwrap();
    let phrase = Phrase::generate();
    let store = MemoryStore::new();
    let vault = VaultManager::init_with_phrase(dir.path().join("vault"), &phrase, &store).unwrap();
    let space = "space-personal-vault";
    let keys = vault.space_keys_for(space).unwrap();
    let marker = b"NODE-MUST-NOT-SEE-THIS-PLAINTEXT";
    let cid = cas.put_sealed(&keys, space, marker).unwrap();
    let sealed0 = cas.read_sealed_chunk(&cid, 0).unwrap().unwrap();
    assert!(!sealed0.windows(marker.len()).any(|w| w == marker));

    // Peer without read keys stores the opaque chunk.
    let peer_dir = tempdir().unwrap();
    let peer = Cas::open(peer_dir.path()).unwrap();
    store_opaque_sealed_chunk(
        &peer,
        &cid,
        0,
        &sealed0,
        marker.len() as u64,
        chunk_count(marker.len() as u64),
    )
    .unwrap();
    assert!(peer.has_sealed(&cid));
    // Peer cannot open without keys — raw sealed bytes only.
    assert!(!peer.sealed_bytes_contain_marker(&cid, marker).unwrap());
    // Holder with keys still opens after opaque round-trip.
    let opened = cas.get_open(&keys, space, &cid).unwrap();
    assert_eq!(opened, marker);
}

#[test]
fn eng_syn_270_101_open_remote_file_waits_or_errors() {
    block_on(async {
        let a_dir = tempdir().unwrap();
        let b_dir = tempdir().unwrap();
        let phrase = Phrase::generate();
        let store_a = MemoryStore::new();
        let store_b = MemoryStore::new();
        let vault_a = VaultManager::init_with_phrase(a_dir.path(), &phrase, &store_a).unwrap();
        let _vault_b = VaultManager::init_with_phrase(b_dir.path(), &phrase, &store_b).unwrap();
        let space = "space-personal-vault";
        let keys = vault_a.space_keys_for(space).unwrap();

        let payload = b"wait-for-chunks";
        let doc = vault_a
            .create_file_object_from_bytes(space, "wait.bin", "application/octet-stream", payload)
            .unwrap();
        let cid =
            storage_cas::Cid::from_hex(db_core::model::FileObjectMeta::from_doc(&doc).unwrap().cid);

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
        let rep_b = Replicator::new(Arc::new(Mutex::new(_vault_b)), node_b.clone()).await;

        // Happy path: B fetches from A and blocks until Done.
        let opened = rep_b
            .fetch_sealed_file(
                node_a.local_node_addr(),
                &keys,
                space,
                &cid,
                payload.len() as u64,
            )
            .await
            .expect("open waits for chunks");
        assert_eq!(opened, payload);

        // Missing cid → clear error.
        let missing = storage_cas::Cid::from_bytes(b"missing-remote-open-error-path!!");
        let err = rep_b
            .fetch_sealed_file(node_a.local_node_addr(), &keys, space, &missing, 16)
            .await;
        assert!(err.is_err(), "missing remote file must error clearly");
        let msg = format!("{}", err.unwrap_err());
        assert!(
            msg.to_lowercase().contains("fail")
                || msg.to_lowercase().contains("missing")
                || msg.to_lowercase().contains("open")
                || msg.to_lowercase().contains("chunk")
                || msg.to_lowercase().contains("transport"),
            "error should be clear: {msg}"
        );

        let _ = (rep_a, cid_raw_bytes(&cid), node_a, node_b);
    });
}
