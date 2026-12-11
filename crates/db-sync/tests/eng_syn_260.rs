//! Sprint 42: ENG.SYN.260.*.COR

use std::sync::Arc;
use std::time::Duration;

use db_core::{ObjectQuery, ObjectType, PropertyValue, QueryCapability, VaultManager};
use db_sync::{IdentityKeypair, IrohP2pNode, Replicator, SpaceSyncStatus, SyncReach};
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
async fn pair_replicators() -> (
    tempfile::TempDir,
    tempfile::TempDir,
    Replicator,
    Replicator,
    Arc<IrohP2pNode>,
    Arc<IrohP2pNode>,
) {
    let a_dir = tempdir().unwrap();
    let b_dir = tempdir().unwrap();
    let phrase = Phrase::generate();
    let store_a = MemoryStore::new();
    let store_b = MemoryStore::new();
    let vault_a = VaultManager::init_with_phrase(a_dir.path(), &phrase, &store_a).unwrap();
    let vault_b = VaultManager::init_with_phrase(b_dir.path(), &phrase, &store_b).unwrap();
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
    assert!(node_a.relay_unreachable());
    assert!(node_b.relay_unreachable());
    let rep_a = Replicator::new(Arc::new(Mutex::new(vault_a)), node_a.clone()).await;
    let rep_b = Replicator::new(Arc::new(Mutex::new(vault_b)), node_b.clone()).await;
    (a_dir, b_dir, rep_a, rep_b, node_a, node_b)
}

#[test]
fn eng_syn_260_201_two_nodes_sync_over_iroh_locally() {
    block_on(async move {
        let (_da, _db, rep_a, rep_b, _node_a, node_b) = pair_replicators().await;
        let space = "space-personal-vault";
        {
            let vault = rep_a.vault.lock().await;
            for i in 0..200 {
                vault
                    .create_object(space, ObjectType::Note, &format!("Obj{i}"), None)
                    .unwrap();
            }
        }
        let summary = rep_a.sync_with(node_b.local_node_addr()).await.unwrap();
        assert!(!summary.spaces_synced.is_empty());

        let vault_a = rep_a.vault.lock().await;
        let vault_b = rep_b.vault.lock().await;
        let q = ObjectQuery {
            space_id: space.into(),
            object_types: vec![ObjectType::Note],
            filters: vec![],
            sort: vec![("title".into(), true)],
            offset: 0,
            limit: 300,
        };
        let page_a = vault_a
            .query_page(&q, Some(&QueryCapability::owner()))
            .unwrap();
        let page_b = vault_b
            .query_page(&q, Some(&QueryCapability::owner()))
            .unwrap();
        assert_eq!(page_a.rows.len(), 200);
        assert_eq!(page_b.rows.len(), 200);
        let mut titles_a: Vec<_> = page_a.rows.iter().map(|d| d.title().to_string()).collect();
        let mut titles_b: Vec<_> = page_b.rows.iter().map(|d| d.title().to_string()).collect();
        titles_a.sort();
        titles_b.sort();
        assert_eq!(titles_a, titles_b);
    });
}

#[test]
fn eng_syn_260_202_live_push() {
    block_on(async move {
        let (_da, _db, rep_a, rep_b, _node_a, node_b) = pair_replicators().await;
        let space = "space-personal-vault";
        let doc_id = {
            let vault = rep_a.vault.lock().await;
            vault
                .create_object(space, ObjectType::Note, "Live", None)
                .unwrap()
                .id
        };
        // Establish session / live peer list
        rep_a.sync_with(node_b.local_node_addr()).await.unwrap();
        {
            let vault = rep_a.vault.lock().await;
            vault
                .set_property_value(&doc_id, "tag", PropertyValue::Text("pushed".into()), true)
                .unwrap();
        }
        rep_a.push_object(space, &doc_id).await.unwrap();

        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        loop {
            let vault_b = rep_b.vault.lock().await;
            if let Some(doc) = vault_b.get_object(&doc_id).unwrap() {
                if doc
                    .public_properties
                    .get("tag")
                    .and_then(PropertyValue::as_text)
                    == Some("pushed")
                {
                    break;
                }
            }
            drop(vault_b);
            if tokio::time::Instant::now() > deadline {
                panic!("live push did not arrive");
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    });
}

#[test]
fn eng_syn_260_101_status_transitions() {
    block_on(async move {
        let (_da, _db, mut rep_a, _rep_b, _node_a, node_b) = pair_replicators().await;
        let space = "space-personal-vault";
        assert!(matches!(
            rep_a.status(space),
            SpaceSyncStatus::Unknown | SpaceSyncStatus::Offline
        ));
        rep_a.status.set_space(space, SpaceSyncStatus::Offline);
        assert!(matches!(rep_a.status(space), SpaceSyncStatus::Offline));

        {
            let vault = rep_a.vault.lock().await;
            vault
                .create_object(space, ObjectType::Note, "Status", None)
                .unwrap();
        }
        rep_a.set_reach(SyncReach::LocalOnly);
        let summary = rep_a.sync_with(node_b.local_node_addr()).await.unwrap();
        assert!(!summary.spaces_synced.is_empty());
        match rep_a.status(space) {
            SpaceSyncStatus::Synced { at_ms } => assert!(at_ms > 0),
            other => panic!("expected Synced, got {other:?}"),
        }
        // Feed sprint23 status types
        {
            let vault = rep_a.vault.lock().await;
            let detail = rep_a.status(space).to_space_sync_detail();
            vault.set_space_sync(space, &detail).unwrap();
            let line = vault.sync_detail_line(space).unwrap();
            assert!(line.contains("synced") || line.contains("phase:synced"));
        }
    });
}

#[test]
fn sprint42_gate_two_vaults_ten_objects_each_way() {
    block_on(async move {
        let a_dir = tempdir().unwrap();
        let b_dir = tempdir().unwrap();
        let phrase = Phrase::generate();
        let store_a = MemoryStore::new();
        let store_b = MemoryStore::new();
        let vault_a = VaultManager::init_with_phrase(a_dir.path(), &phrase, &store_a).unwrap();
        let vault_b = VaultManager::init_with_phrase(b_dir.path(), &phrase, &store_b).unwrap();
        let space = "space-personal-vault";
        for i in 0..10 {
            vault_a
                .create_object(space, ObjectType::Note, &format!("A{i}"), None)
                .unwrap();
            vault_b
                .create_object(space, ObjectType::Note, &format!("B{i}"), None)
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

        rep_a.sync_with(node_b.local_node_addr()).await.unwrap();
        // Roles swapped
        rep_b.sync_with(node_a.local_node_addr()).await.unwrap();

        let q = ObjectQuery {
            space_id: space.into(),
            object_types: vec![ObjectType::Note],
            filters: vec![],
            sort: vec![("title".into(), true)],
            offset: 0,
            limit: 100,
        };
        let page_a = rep_a
            .vault
            .lock()
            .await
            .query_page(&q, Some(&QueryCapability::owner()))
            .unwrap();
        let page_b = rep_b
            .vault
            .lock()
            .await
            .query_page(&q, Some(&QueryCapability::owner()))
            .unwrap();
        assert_eq!(page_a.rows.len(), page_b.rows.len());
        assert_eq!(page_a.rows.len(), 20);
        let mut a: Vec<_> = page_a
            .rows
            .iter()
            .map(|d| (d.id.clone(), d.title().to_string()))
            .collect();
        let mut b: Vec<_> = page_b
            .rows
            .iter()
            .map(|d| (d.id.clone(), d.title().to_string()))
            .collect();
        a.sort();
        b.sort();
        assert_eq!(a, b);
    });
}
