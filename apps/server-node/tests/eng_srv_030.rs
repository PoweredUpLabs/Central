//! Sprint 46 acceptance: ENG.SRV.030.*.SVR

use std::sync::Arc;
use std::time::Duration;

use db_core::{ObjectQuery, ObjectType, PropertyValue, QueryCapability, VaultManager};
use db_sync::{IdentityKeypair, IrohP2pNode, Replicator};
use server_node::{Node, NodeBlobStore, NodeConfig};
use tempfile::tempdir;
use tokio::sync::Mutex;
use vault_keys::{MemoryStore, Phrase};

fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(fut)
}

async fn start_node(data_dir: &std::path::Path) -> Node {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let listen = listener.local_addr().unwrap();
    drop(listener);
    Node::start(NodeConfig {
        data_dir: data_dir.to_path_buf(),
        listen,
        public_addrs: vec![format!("127.0.0.1:{}", listen.port())],
        default_quota_bytes: 64 * 1024 * 1024,
    })
    .await
    .unwrap()
}

fn open_vault(dir: &std::path::Path, phrase: &Phrase) -> (MemoryStore, VaultManager) {
    let store = MemoryStore::new();
    let vault = VaultManager::init_with_phrase(dir, phrase, &store).unwrap();
    (store, vault)
}

/// Dewey: `ENG.SRV.030.201.SVR`
#[test]
fn eng_srv_030_201_data_survives_restart() {
    block_on(async {
        let node_dir = tempdir().unwrap();
        let phrase = Phrase::generate();
        let a_dir = tempdir().unwrap();
        let b_dir = tempdir().unwrap();
        let (_sa, vault_a) = open_vault(a_dir.path(), &phrase);
        let space = "space-personal-vault";
        for i in 0..50 {
            vault_a
                .create_object(space, ObjectType::Note, &format!("Obj-{i}"), None)
                .unwrap();
        }
        let account = vault_a.account_public_bytes().unwrap();

        let node = start_node(node_dir.path()).await;
        node.enroll(account, None).unwrap();
        let addr = node.node_addr();

        let node_a = Arc::new(
            IrohP2pNode::spawn(IdentityKeypair::generate())
                .await
                .unwrap(),
        );
        let rep_a = Replicator::new(Arc::new(Mutex::new(vault_a)), node_a).await;
        let summary = rep_a.sync_with(addr.clone()).await.unwrap();
        assert!(!summary.spaces_synced.is_empty());

        node.shutdown().await;
        tokio::time::sleep(Duration::from_millis(100)).await;

        let node2 = start_node(node_dir.path()).await;
        // Re-enroll is idempotent; account row survives restart.
        assert!(node2.store.is_enrolled(&account).unwrap());
        let addr2 = node2.node_addr();

        let (_sb, vault_b) = open_vault(b_dir.path(), &phrase);
        let node_b = Arc::new(
            IrohP2pNode::spawn(IdentityKeypair::generate())
                .await
                .unwrap(),
        );
        let rep_b = Replicator::new(Arc::new(Mutex::new(vault_b)), node_b).await;
        let _ = rep_b.sync_with(addr2).await.unwrap();

        let vault_b = rep_b.vault.lock().await;
        let page = vault_b
            .query_page(
                &ObjectQuery {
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
        assert_eq!(page.rows.len(), 50);
        node2.shutdown().await;
    });
}

/// Dewey: `ENG.SRV.030.202.SVR` — closed-laptop case (sprint gate).
#[test]
fn eng_srv_030_202_closed_laptop_case() {
    block_on(async {
        let node_dir = tempdir().unwrap();
        let phrase = Phrase::generate();
        let a_dir = tempdir().unwrap();
        let b_dir = tempdir().unwrap();
        let (_sa, vault_a) = open_vault(a_dir.path(), &phrase);
        let space = "space-personal-vault";
        let doc = vault_a
            .create_object(space, ObjectType::Note, "FromA", None)
            .unwrap();
        vault_a
            .set_property_value(
                &doc.id,
                "note",
                PropertyValue::Text("laptop-closed".into()),
                true,
            )
            .unwrap();
        let account = vault_a.account_public_bytes().unwrap();

        let node = start_node(node_dir.path()).await;
        node.enroll(account, None).unwrap();
        let addr = node.node_addr();

        let node_a = Arc::new(
            IrohP2pNode::spawn(IdentityKeypair::generate())
                .await
                .unwrap(),
        );
        let rep_a = Replicator::new(Arc::new(Mutex::new(vault_a)), node_a).await;
        rep_a.sync_with(addr.clone()).await.unwrap();
        // A goes away (drop replicator / do not sync again).
        drop(rep_a);

        let (_sb, vault_b) = open_vault(b_dir.path(), &phrase);
        let node_b = Arc::new(
            IrohP2pNode::spawn(IdentityKeypair::generate())
                .await
                .unwrap(),
        );
        let rep_b = Replicator::new(Arc::new(Mutex::new(vault_b)), node_b).await;
        rep_b.sync_with(addr).await.unwrap();

        let vault_b = rep_b.vault.lock().await;
        let got = vault_b.get_object(&doc.id).unwrap().expect("object from A");
        assert_eq!(got.title(), "FromA");
        match got.public_properties.get("note") {
            Some(PropertyValue::Text(t)) => assert_eq!(t, "laptop-closed"),
            other => panic!("expected note text, got {other:?}"),
        }
        node.shutdown().await;
    });
}

/// Dewey: `ENG.SRV.030.203.SVR`
#[test]
fn eng_srv_030_203_blob_range_read() {
    block_on(async {
        let node_dir = tempdir().unwrap();
        let node = start_node(node_dir.path()).await;
        let account = [7u8; 32];
        node.enroll(account, None).unwrap();
        let blobs = NodeBlobStore::new(Arc::clone(&node.store));
        let chunk_id = "aabbccddeeff00112233445566778899aabbccddeeff00112233445566778899";
        let payload = b"0123456789ABCDEFGHIJKLMNOP";
        blobs.put(&account, chunk_id, payload).unwrap();
        let mid = blobs.get_range(chunk_id, Some((4, 10))).unwrap();
        assert_eq!(mid, b"456789");
        assert!(blobs.has(chunk_id));
        node.shutdown().await;
    });
}

/// Dewey: `ENG.SRV.030.401.SVR`
#[test]
fn eng_srv_030_401_unenrolled_account_refused() {
    block_on(async {
        let node_dir = tempdir().unwrap();
        let phrase = Phrase::generate();
        let a_dir = tempdir().unwrap();
        let (_sa, vault_a) = open_vault(a_dir.path(), &phrase);
        vault_a
            .create_object("space-personal-vault", ObjectType::Note, "Nope", None)
            .unwrap();

        let node = start_node(node_dir.path()).await;
        // Deliberately do not enroll.
        let addr = node.node_addr();
        let node_a = Arc::new(
            IrohP2pNode::spawn(IdentityKeypair::generate())
                .await
                .unwrap(),
        );
        let rep_a = Replicator::new(Arc::new(Mutex::new(vault_a)), node_a).await;
        let err = rep_a.sync_with(addr).await;
        assert!(err.is_err(), "unenrolled account must be refused");
        node.shutdown().await;
    });
}

/// Dewey: `ENG.SRV.030.401.SVR` (wrong challenge signature)
#[test]
fn eng_srv_030_401_wrong_challenge_signature_refused() {
    block_on(async {
        use db_sync::{framed_read, framed_write, SyncMessage, SPACE_SYNC_ALPN};
        use ed25519_dalek::{Signer, SigningKey};
        use rand::rngs::OsRng;

        let node_dir = tempdir().unwrap();
        let phrase = Phrase::generate();
        let a_dir = tempdir().unwrap();
        let (_sa, vault_a) = open_vault(a_dir.path(), &phrase);
        let account = vault_a.account_public_bytes().unwrap();
        let cert = vault_a.device_certificate_bytes().unwrap();

        let node = start_node(node_dir.path()).await;
        node.enroll(account, None).unwrap();
        let addr = node.node_addr();

        let client = IrohP2pNode::spawn(IdentityKeypair::generate())
            .await
            .unwrap();
        let conn = client
            .endpoint
            .connect(addr, SPACE_SYNC_ALPN)
            .await
            .unwrap();
        let (mut send, mut recv) = conn.open_bi().await.unwrap();
        framed_write(
            &mut send,
            &SyncMessage::Hello {
                account_public: account,
                device_cert: cert.clone(),
                spaces: vec!["space-personal-vault".into()],
            },
        )
        .await
        .unwrap();
        let SyncMessage::Challenge { nonce } = framed_read(&mut recv).await.unwrap() else {
            panic!("expected challenge");
        };
        let bogus = SigningKey::generate(&mut OsRng);
        let bad_sig = bogus.sign(&nonce).to_bytes().to_vec();
        framed_write(
            &mut send,
            &SyncMessage::ChallengeResponse {
                signature: bad_sig,
                device_cert: cert,
            },
        )
        .await
        .unwrap();
        // Node should close / fail the session — further reads error or never Hello.
        let next = framed_read(&mut recv).await;
        assert!(
            next.is_err() || !matches!(next.ok(), Some(SyncMessage::Hello { .. })),
            "wrong challenge signature must not continue into Hello"
        );
        let _ = nonce;
        node.shutdown().await;
    });
}

/// Dewey: `ENG.SRV.030.402.SVR`
#[test]
fn eng_srv_030_402_store_has_no_plaintext() {
    block_on(async {
        let node_dir = tempdir().unwrap();
        let phrase = Phrase::generate();
        let a_dir = tempdir().unwrap();
        let (_sa, vault_a) = open_vault(a_dir.path(), &phrase);
        let marker = "PLAINTEXT_MARKER_SRV_030_402_UNIQUE";
        let space = "space-personal-vault";
        let doc = vault_a
            .create_object(space, ObjectType::Note, marker, None)
            .unwrap();
        vault_a
            .set_property_value(&doc.id, "note", PropertyValue::Text(marker.into()), true)
            .unwrap();
        let account = vault_a.account_public_bytes().unwrap();

        let node = start_node(node_dir.path()).await;
        node.enroll(account, None).unwrap();
        let addr = node.node_addr();
        let node_a = Arc::new(
            IrohP2pNode::spawn(IdentityKeypair::generate())
                .await
                .unwrap(),
        );
        let rep_a = Replicator::new(Arc::new(Mutex::new(vault_a)), node_a).await;
        rep_a.sync_with(addr).await.unwrap();

        // Scan node.sqlite and blobs for the marker.
        let sqlite = std::fs::read(node_dir.path().join("node.sqlite")).unwrap();
        assert!(
            !contains_marker(&sqlite, marker),
            "node.sqlite must not contain plaintext marker"
        );
        let blobs_dir = node_dir.path().join("blobs");
        if blobs_dir.exists() {
            for entry in walk_files(&blobs_dir) {
                let bytes = std::fs::read(&entry).unwrap();
                assert!(
                    !contains_marker(&bytes, marker),
                    "blob {} must not contain plaintext",
                    entry.display()
                );
            }
        }
        node.shutdown().await;
    });
}

fn contains_marker(hay: &[u8], marker: &str) -> bool {
    hay.windows(marker.len()).any(|w| w == marker.as_bytes())
}

fn walk_files(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            out.extend(walk_files(&p));
        } else if p.is_file() {
            out.push(p);
        }
    }
    out
}
