//! Restore an account onto a new device from phrase + sync node (sprint 53).

use std::fs;
use std::path::Path;
use std::sync::Arc;

use db_core::model::FileObjectMeta;
use db_core::store::account::{default_secrets_path, LOCAL_SECRETS_PASSPHRASE};
use db_core::{ObjectType, QueryCapability, VaultManager};
use iroh::NodeAddr;
use tokio::sync::Mutex;
use vault_keys::{store_account_phrase, Phrase, SealedFileStore};

use super::session::Replicator;
use crate::{IdentityKeypair, IrohP2pNode, SyncError};

/// Empty `dest_dir`, derive identity from `phrase`, then pull every space and
/// sealed file blob from `node` (sprint 46 sync node or any sealed peer).
pub async fn restore_account_from_node(
    phrase: &Phrase,
    node: NodeAddr,
    dest_dir: &Path,
) -> Result<VaultManager, SyncError> {
    if dest_dir.exists() {
        let mut entries = fs::read_dir(dest_dir).map_err(|e| SyncError::Vault(e.to_string()))?;
        if entries.next().is_some() {
            return Err(SyncError::Vault(format!(
                "restore destination is not empty: {}",
                dest_dir.display()
            )));
        }
    }
    fs::create_dir_all(dest_dir).map_err(|e| SyncError::Vault(e.to_string()))?;

    let secrets_path = default_secrets_path(dest_dir);
    let store = SealedFileStore::open(&secrets_path, LOCAL_SECRETS_PASSPHRASE)
        .map_err(|e| SyncError::Vault(e.to_string()))?;
    store_account_phrase(&store, phrase).map_err(|e| SyncError::Vault(e.to_string()))?;

    let vault = VaultManager::init_with_phrase(dest_dir, phrase, &store)
        .map_err(|e| SyncError::Vault(e.to_string()))?;

    let vault = Arc::new(Mutex::new(vault));
    let local = Arc::new(
        IrohP2pNode::spawn(IdentityKeypair::generate())
            .await
            .map_err(|e| SyncError::IrohTransport(e.to_string()))?,
    );
    let rep = Replicator::new(Arc::clone(&vault), Arc::clone(&local)).await;

    // Account space first, then every other space — Replicator::sync_with already
    // orders account space ahead of the rest.
    rep.sync_with(node.clone()).await?;

    // Pull sealed file bytes for every file-like object now present locally.
    fetch_missing_blobs(&rep, node).await?;

    // Release serve bindings and the replicator so we can reopen an exclusive vault.
    local.clear_serve_bindings().await;
    drop(rep);
    if let Ok(node_owned) = Arc::try_unwrap(local) {
        node_owned.shutdown().await;
    }
    drop(vault);

    let store = SealedFileStore::open(&secrets_path, LOCAL_SECRETS_PASSPHRASE)
        .map_err(|e| SyncError::Vault(e.to_string()))?;
    VaultManager::init_with_phrase(dest_dir, phrase, &store)
        .map_err(|e| SyncError::Vault(e.to_string()))
}

async fn fetch_missing_blobs(rep: &Replicator, peer: NodeAddr) -> Result<(), SyncError> {
    let file_docs = {
        let vault = rep.vault.lock().await;
        let mut docs = Vec::new();
        let spaces = vault
            .list_spaces()
            .map_err(|e| SyncError::Vault(e.to_string()))?;
        for space in spaces {
            for ty in [
                ObjectType::File,
                ObjectType::Image,
                ObjectType::Video,
                ObjectType::Audio,
                ObjectType::MediaFile,
            ] {
                let rows = vault
                    .query_objects(
                        &space.space_id,
                        Some(&ty),
                        &[],
                        Some(&QueryCapability::owner()),
                    )
                    .map_err(|e| SyncError::Vault(e.to_string()))?;
                docs.extend(rows);
            }
        }
        docs
    };

    for doc in file_docs {
        let Some(meta) = FileObjectMeta::from_doc(&doc) else {
            continue;
        };
        let cid = storage_cas::Cid::from_hex(&meta.cid);
        let keys = {
            let vault = rep.vault.lock().await;
            vault
                .space_keys_for(&doc.space_id)
                .ok_or_else(|| SyncError::Vault(format!("no space keys for {}", doc.space_id)))?
        };
        // Skip when local CAS already has the sealed object.
        {
            let cas = rep.cas.lock().await;
            if cas.has_sealed(&cid) {
                continue;
            }
        }
        let _ = rep
            .fetch_sealed_file(peer.clone(), &keys, &doc.space_id, &cid, meta.size)
            .await?;
    }
    Ok(())
}
