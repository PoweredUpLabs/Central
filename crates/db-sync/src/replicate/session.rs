//! Bidirectional space sync session over one Iroh stream.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use db_core::{VaultManager, ACCOUNT_SPACE_ID};
use iroh::NodeAddr;
use tokio::sync::{Mutex, RwLock};

use super::blobs::{fetch_blob_from_peer, BlobServeBinding};
use super::status::{ObjectSyncState, SpaceSyncStatus, StatusMap};
use super::wire::{framed_read, framed_write, SyncMessage, SPACE_SYNC_ALPN};
use crate::{IrohP2pNode, SpaceSyncBinding, SyncError, SyncReach};
use storage_cas::{Cas, Cid};
use vault_keys::SpaceKeys;

/// Result of one `sync_with` call.
#[derive(Debug, Clone, Default)]
pub struct SyncSummary {
    pub envelopes_sent: usize,
    pub envelopes_received: usize,
    pub spaces_synced: Vec<String>,
}

/// Holds a vault and an Iroh node for sealed space replication.
pub struct Replicator {
    pub vault: Arc<Mutex<VaultManager>>,
    pub node: Arc<IrohP2pNode>,
    pub status: Arc<StatusMap>,
    pub reach: SyncReach,
    live_peers: Arc<RwLock<Vec<NodeAddr>>>,
    /// Optional interrupt after N envelopes (tests).
    pub interrupt_after: Arc<Mutex<Option<usize>>>,
    /// Local sealed CAS used for `central/blob/1`.
    pub cas: Arc<Mutex<Cas>>,
}

impl Replicator {
    pub async fn new(vault: Arc<Mutex<VaultManager>>, node: Arc<IrohP2pNode>) -> Self {
        let status = Arc::new(StatusMap::new());
        let interrupt_after = Arc::new(Mutex::new(None));
        let cas_root = {
            let v = vault.lock().await;
            v.data_dir().join("cas")
        };
        let cas = Arc::new(Mutex::new(
            Cas::open(cas_root).expect("open vault cas for blob serve"),
        ));
        node.bind_space_sync(SpaceSyncBinding {
            vault: Arc::clone(&vault),
            status: Arc::clone(&status),
            interrupt_after: Arc::clone(&interrupt_after),
        })
        .await;
        node.bind_blob_serve(BlobServeBinding {
            cas: Arc::clone(&cas),
        })
        .await;
        Self {
            vault,
            node,
            status,
            reach: SyncReach::Open,
            live_peers: Arc::new(RwLock::new(Vec::new())),
            interrupt_after,
            cas,
        }
    }

    /// Fetch a sealed file from a peer over `central/blob/1` and open it.
    pub async fn fetch_sealed_file(
        &self,
        peer: NodeAddr,
        space_keys: &SpaceKeys,
        space_id: &str,
        cid: &Cid,
        size: u64,
    ) -> Result<Vec<u8>, SyncError> {
        let cas = self.cas.lock().await;
        fetch_blob_from_peer(
            &self.node.endpoint,
            peer,
            &cas,
            space_keys,
            space_id,
            cid,
            size,
        )
        .await
    }

    pub fn status(&self, space_id: &str) -> SpaceSyncStatus {
        self.status.space(space_id)
    }

    pub fn object_status(&self, object_id: &str) -> ObjectSyncState {
        self.status.object(object_id)
    }

    pub fn set_reach(&mut self, reach: SyncReach) {
        self.reach = reach;
    }

    /// Accept inbound `central/sync/1` sessions (bound in [`Self::new`]).
    pub async fn serve(&self) -> Result<(), SyncError> {
        self.node
            .bind_space_sync(SpaceSyncBinding {
                vault: Arc::clone(&self.vault),
                status: Arc::clone(&self.status),
                interrupt_after: Arc::clone(&self.interrupt_after),
            })
            .await;
        Ok(())
    }

    /// Dial a peer and run a full two-way sync (account space first).
    pub async fn sync_with(&self, peer: NodeAddr) -> Result<SyncSummary, SyncError> {
        if self.reach == SyncReach::LocalOnly {
            let has_local = peer
                .direct_addresses()
                .any(|a| crate::is_local_network_addr(a.ip()));
            if !has_local {
                return Err(SyncError::IrohTransport(
                    "local-only mode refuses non-local peer".into(),
                ));
            }
        }

        for sid in self.local_space_ids().await? {
            self.status
                .set_space(&sid, SpaceSyncStatus::Syncing { pending: 0 });
        }

        let conn = self
            .node
            .endpoint
            .connect(peer.clone(), SPACE_SYNC_ALPN)
            .await
            .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
        let (mut send, mut recv) = conn
            .open_bi()
            .await
            .map_err(|e| SyncError::IrohTransport(e.to_string()))?;

        let (account_public, device_cert, spaces) = {
            let vault = self.vault.lock().await;
            (
                vault
                    .account_public_bytes()
                    .map_err(|e| SyncError::Vault(e.to_string()))?,
                vault
                    .device_certificate_bytes()
                    .map_err(|e| SyncError::Vault(e.to_string()))?,
                ordered_spaces(&vault)?,
            )
        };

        framed_write(
            &mut send,
            &SyncMessage::Hello {
                account_public,
                device_cert,
                spaces: spaces.clone(),
            },
        )
        .await?;

        let summary = run_session(
            &self.vault,
            &self.status,
            &self.interrupt_after,
            &mut send,
            &mut recv,
            false,
            spaces,
        )
        .await?;

        let _ = send.finish();
        conn.close(0u8.into(), b"ok");

        {
            let mut peers = self.live_peers.write().await;
            if !peers.iter().any(|p| p.node_id == peer.node_id) {
                peers.push(peer);
            }
        }

        let now = chrono::Utc::now().timestamp_millis();
        for sid in &summary.spaces_synced {
            self.status
                .set_space(sid, SpaceSyncStatus::Synced { at_ms: now });
        }
        Ok(summary)
    }

    /// Push recent changes for one object to live peers.
    pub async fn push_object(&self, space_id: &str, object_id: &str) -> Result<usize, SyncError> {
        let peers = self.live_peers.read().await.clone();
        let mut total = 0usize;
        for peer in peers {
            let envelopes = {
                let vault = self.vault.lock().await;
                vault
                    .export_envelopes(space_id, object_id, &[])
                    .map_err(|e| SyncError::Vault(e.to_string()))?
            };
            if envelopes.is_empty() {
                continue;
            }
            let count = envelopes.len();
            let conn = self
                .node
                .endpoint
                .connect(peer, SPACE_SYNC_ALPN)
                .await
                .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
            let (mut send, mut recv) = conn
                .open_bi()
                .await
                .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
            framed_write(&mut send, &SyncMessage::Changes { envelopes }).await?;
            framed_write(&mut send, &SyncMessage::Done).await?;
            while let Ok(msg) = framed_read(&mut recv).await {
                match msg {
                    SyncMessage::Done => break,
                    SyncMessage::Changes { envelopes } => {
                        let vault = self.vault.lock().await;
                        let _ = vault.import_envelopes(&envelopes);
                    }
                    _ => {}
                }
            }
            let _ = send.finish();
            conn.close(0u8.into(), b"ok");
            total += count;
        }
        Ok(total)
    }

    async fn local_space_ids(&self) -> Result<Vec<String>, SyncError> {
        let vault = self.vault.lock().await;
        ordered_spaces(&vault)
    }
}

/// Run a sync session as the accepting side on an already-open bi stream.
pub async fn accept_session(
    vault: &Arc<Mutex<VaultManager>>,
    status: &StatusMap,
    interrupt_after: &Arc<Mutex<Option<usize>>>,
    send: &mut (impl tokio::io::AsyncWriteExt + Unpin),
    recv: &mut (impl tokio::io::AsyncReadExt + Unpin),
) -> Result<SyncSummary, SyncError> {
    let spaces = {
        let v = vault.lock().await;
        ordered_spaces(&v)?
    };
    run_session(vault, status, interrupt_after, send, recv, true, spaces).await
}

/// Handle one inbound bi-stream: full Hello session or a live Changes push.
pub async fn handle_inbound_stream(
    vault: &Arc<Mutex<VaultManager>>,
    status: &StatusMap,
    interrupt_after: &Arc<Mutex<Option<usize>>>,
    send: &mut (impl tokio::io::AsyncWriteExt + Unpin),
    recv: &mut (impl tokio::io::AsyncReadExt + Unpin),
) -> Result<SyncSummary, SyncError> {
    let first = framed_read(recv).await?;
    match first {
        SyncMessage::Hello {
            account_public,
            device_cert,
            spaces: peer_spaces,
        } => {
            // Re-feed Hello into the normal server path by writing a tiny shim:
            // accept_session expects to read Hello itself, so run the body here.
            let spaces = {
                let v = vault.lock().await;
                ordered_spaces(&v)?
            };
            run_session_with_peer_hello(
                vault,
                status,
                interrupt_after,
                send,
                recv,
                account_public,
                device_cert,
                peer_spaces,
                spaces,
            )
            .await
        }
        SyncMessage::Changes { envelopes } => {
            let mut summary = SyncSummary::default();
            summary.envelopes_received += envelopes.len();
            {
                let v = vault.lock().await;
                let _ = v.import_envelopes(&envelopes);
                let _ = v.refresh_space_keys_from_account();
            }
            // Drain until Done
            loop {
                match framed_read(recv).await {
                    Ok(SyncMessage::Done) | Err(_) => break,
                    Ok(SyncMessage::Changes { envelopes }) => {
                        summary.envelopes_received += envelopes.len();
                        let v = vault.lock().await;
                        let _ = v.import_envelopes(&envelopes);
                        let _ = v.refresh_space_keys_from_account();
                    }
                    Ok(_) => {}
                }
            }
            framed_write(send, &SyncMessage::Done).await?;
            Ok(summary)
        }
        other => Err(SyncError::IrohTransport(format!(
            "unexpected inbound start: {other:?}"
        ))),
    }
}

async fn run_session_with_peer_hello<S, R>(
    vault: &Arc<Mutex<VaultManager>>,
    status: &StatusMap,
    interrupt_after: &Arc<Mutex<Option<usize>>>,
    send: &mut S,
    recv: &mut R,
    account_public: [u8; 32],
    peer_device_cert: Vec<u8>,
    peer_spaces: Vec<String>,
    local_spaces: Vec<String>,
) -> Result<SyncSummary, SyncError>
where
    S: tokio::io::AsyncWriteExt + Unpin,
    R: tokio::io::AsyncReadExt + Unpin,
{
    let (local_account, device_cert, ordered_local) = {
        let v = vault.lock().await;
        let _ = v.register_device_certificate(&peer_device_cert);
        (
            v.account_public_bytes()
                .map_err(|e| SyncError::Vault(e.to_string()))?,
            v.device_certificate_bytes()
                .map_err(|e| SyncError::Vault(e.to_string()))?,
            ordered_spaces(&v)?,
        )
    };
    if account_public != local_account {
        return Err(SyncError::IrohTransport(
            "uncertified or foreign account refused".into(),
        ));
    }
    framed_write(
        send,
        &SyncMessage::Hello {
            account_public: local_account,
            device_cert,
            spaces: ordered_local.clone(),
        },
    )
    .await?;
    let mut set: HashSet<String> = peer_spaces.into_iter().collect();
    set.extend(ordered_local);
    set.extend(local_spaces);
    let mut spaces: Vec<String> = set.into_iter().collect();
    spaces.sort();
    if let Some(pos) = spaces.iter().position(|s| s == ACCOUNT_SPACE_ID) {
        let acc = spaces.remove(pos);
        spaces.insert(0, acc);
    }
    // Continue as server after Hello already exchanged
    let mut summary = SyncSummary::default();
    for space_id in &spaces {
        status.set_space(space_id, SpaceSyncStatus::Syncing { pending: 0 });
        exchange_space(
            vault,
            status,
            interrupt_after,
            send,
            recv,
            space_id,
            true,
            &mut summary,
        )
        .await?;
        summary.spaces_synced.push(space_id.clone());
    }
    framed_write(send, &SyncMessage::Done).await?;
    loop {
        match framed_read(recv).await {
            Ok(SyncMessage::Done) | Err(_) => break,
            Ok(SyncMessage::Changes { envelopes }) => {
                summary.envelopes_received += envelopes.len();
                let v = vault.lock().await;
                let _ = v.import_envelopes(&envelopes);
                let _ = v.refresh_space_keys_from_account();
            }
            Ok(SyncMessage::WantChanges {
                space_id,
                object_id,
                have_heads,
            }) => {
                let n = send_envelopes(
                    vault,
                    interrupt_after,
                    send,
                    &space_id,
                    &object_id,
                    &have_heads,
                )
                .await?;
                summary.envelopes_sent += n;
            }
            Ok(_) => {}
        }
    }
    let now = chrono::Utc::now().timestamp_millis();
    for sid in &summary.spaces_synced {
        status.set_space(sid, SpaceSyncStatus::Synced { at_ms: now });
    }
    Ok(summary)
}

fn ordered_spaces(vault: &VaultManager) -> Result<Vec<String>, SyncError> {
    let mut ids: Vec<String> = vault
        .list_spaces()
        .map_err(|e| SyncError::Vault(e.to_string()))?
        .into_iter()
        .map(|s| s.space_id)
        .collect();
    ids.push(ACCOUNT_SPACE_ID.to_string());
    ids.sort();
    ids.dedup();
    if let Some(pos) = ids.iter().position(|s| s == ACCOUNT_SPACE_ID) {
        let acc = ids.remove(pos);
        ids.insert(0, acc);
    }
    Ok(ids)
}

async fn run_session<S, R>(
    vault: &Arc<Mutex<VaultManager>>,
    status: &StatusMap,
    interrupt_after: &Arc<Mutex<Option<usize>>>,
    send: &mut S,
    recv: &mut R,
    is_server: bool,
    mut spaces: Vec<String>,
) -> Result<SyncSummary, SyncError>
where
    S: tokio::io::AsyncWriteExt + Unpin,
    R: tokio::io::AsyncReadExt + Unpin,
{
    let mut summary = SyncSummary::default();

    if is_server {
        let SyncMessage::Hello {
            account_public,
            device_cert: _,
            spaces: peer_spaces,
        } = framed_read(recv).await?
        else {
            return Err(SyncError::IrohTransport("expected Hello".into()));
        };
        let (local_account, device_cert, local_spaces) = {
            let v = vault.lock().await;
            (
                v.account_public_bytes()
                    .map_err(|e| SyncError::Vault(e.to_string()))?,
                v.device_certificate_bytes()
                    .map_err(|e| SyncError::Vault(e.to_string()))?,
                ordered_spaces(&v)?,
            )
        };
        if account_public != local_account {
            return Err(SyncError::IrohTransport(
                "uncertified or foreign account refused".into(),
            ));
        }
        framed_write(
            send,
            &SyncMessage::Hello {
                account_public: local_account,
                device_cert,
                spaces: local_spaces.clone(),
            },
        )
        .await?;
        let mut set: HashSet<String> = peer_spaces.into_iter().collect();
        set.extend(local_spaces);
        spaces = set.into_iter().collect();
        spaces.sort();
        if let Some(pos) = spaces.iter().position(|s| s == ACCOUNT_SPACE_ID) {
            let acc = spaces.remove(pos);
            spaces.insert(0, acc);
        }
    } else {
        // Peer may be a vault (Hello) or a sync node (Challenge then Hello).
        let first = framed_read(recv).await?;
        let (account_public, device_cert, peer_spaces) = match first {
            SyncMessage::Challenge { nonce } => {
                let (signature, cert) = {
                    let v = vault.lock().await;
                    let signature = v
                        .sign_device_challenge(&nonce)
                        .map_err(|e| SyncError::Vault(e.to_string()))?;
                    let cert = v
                        .device_certificate_bytes()
                        .map_err(|e| SyncError::Vault(e.to_string()))?;
                    (signature, cert)
                };
                framed_write(
                    send,
                    &SyncMessage::ChallengeResponse {
                        signature,
                        device_cert: cert,
                    },
                )
                .await?;
                match framed_read(recv).await? {
                    SyncMessage::Hello {
                        account_public,
                        device_cert,
                        spaces: peer_spaces,
                    } => (account_public, device_cert, peer_spaces),
                    other => {
                        return Err(SyncError::IrohTransport(format!(
                            "expected Hello after challenge, got {other:?}"
                        )));
                    }
                }
            }
            SyncMessage::Hello {
                account_public,
                device_cert,
                spaces: peer_spaces,
            } => (account_public, device_cert, peer_spaces),
            other => {
                return Err(SyncError::IrohTransport(format!(
                    "expected Hello or Challenge, got {other:?}"
                )));
            }
        };
        let local_account = {
            let v = vault.lock().await;
            let _ = v.register_device_certificate(&device_cert);
            v.account_public_bytes()
                .map_err(|e| SyncError::Vault(e.to_string()))?
        };
        if account_public != local_account {
            return Err(SyncError::IrohTransport(
                "uncertified or foreign account refused".into(),
            ));
        }
        let mut set: HashSet<String> = peer_spaces.into_iter().collect();
        set.extend(spaces.iter().cloned());
        spaces = set.into_iter().collect();
        spaces.sort();
        if let Some(pos) = spaces.iter().position(|s| s == ACCOUNT_SPACE_ID) {
            let acc = spaces.remove(pos);
            spaces.insert(0, acc);
        }
    }

    for space_id in &spaces {
        status.set_space(space_id, SpaceSyncStatus::Syncing { pending: 0 });
        exchange_space(
            vault,
            status,
            interrupt_after,
            send,
            recv,
            space_id,
            is_server,
            &mut summary,
        )
        .await?;
        summary.spaces_synced.push(space_id.clone());
    }

    framed_write(send, &SyncMessage::Done).await?;
    loop {
        match framed_read(recv).await {
            Ok(SyncMessage::Done) | Err(_) => break,
            Ok(SyncMessage::Changes { envelopes }) => {
                summary.envelopes_received += envelopes.len();
                let v = vault.lock().await;
                let _ = v.import_envelopes(&envelopes);
                let _ = v.refresh_space_keys_from_account();
            }
            Ok(SyncMessage::WantChanges {
                space_id,
                object_id,
                have_heads,
            }) => {
                let n = send_envelopes(
                    vault,
                    interrupt_after,
                    send,
                    &space_id,
                    &object_id,
                    &have_heads,
                )
                .await?;
                summary.envelopes_sent += n;
            }
            Ok(_) => {}
        }
    }

    Ok(summary)
}

async fn collect_local_digests(
    vault: &Arc<Mutex<VaultManager>>,
    space_id: &str,
) -> Result<HashMap<String, [u8; 32]>, SyncError> {
    let mut offset = 0usize;
    let page_size = 64usize;
    let mut local_digests: HashMap<String, [u8; 32]> = HashMap::new();
    loop {
        let page = {
            let v = vault.lock().await;
            v.space_digest(space_id, offset, page_size)
                .map_err(|e| SyncError::Vault(e.to_string()))?
        };
        let done = page.len() < page_size;
        for (oid, dig) in &page {
            local_digests.insert(oid.clone(), *dig);
        }
        if done {
            break;
        }
        offset += page_size;
    }
    Ok(local_digests)
}

async fn write_digest_pages<S: tokio::io::AsyncWriteExt + Unpin>(
    send: &mut S,
    space_id: &str,
    digests: &HashMap<String, [u8; 32]>,
) -> Result<(), SyncError> {
    let mut ids: Vec<_> = digests.keys().cloned().collect();
    ids.sort();
    let page_size = 64usize;
    if ids.is_empty() {
        framed_write(
            send,
            &SyncMessage::Digest {
                space_id: space_id.to_string(),
                page: vec![],
                done: true,
            },
        )
        .await?;
        return Ok(());
    }
    let mut offset = 0usize;
    while offset < ids.len() {
        let end = (offset + page_size).min(ids.len());
        let page: Vec<_> = ids[offset..end]
            .iter()
            .map(|oid| (oid.clone(), digests[oid]))
            .collect();
        let done = end == ids.len();
        framed_write(
            send,
            &SyncMessage::Digest {
                space_id: space_id.to_string(),
                page,
                done,
            },
        )
        .await?;
        offset = end;
    }
    Ok(())
}

async fn read_digest_pages<R: tokio::io::AsyncReadExt + Unpin>(
    recv: &mut R,
    space_id: &str,
) -> Result<HashMap<String, [u8; 32]>, SyncError> {
    let mut peer_digests: HashMap<String, [u8; 32]> = HashMap::new();
    loop {
        match framed_read(recv).await? {
            SyncMessage::Digest {
                space_id: sid,
                page,
                done,
            } if sid == space_id => {
                for (oid, dig) in page {
                    peer_digests.insert(oid, dig);
                }
                if done {
                    break;
                }
            }
            other => {
                return Err(SyncError::IrohTransport(format!(
                    "unexpected during digest: {other:?}"
                )));
            }
        }
    }
    Ok(peer_digests)
}

async fn exchange_space<S, R>(
    vault: &Arc<Mutex<VaultManager>>,
    status: &StatusMap,
    interrupt_after: &Arc<Mutex<Option<usize>>>,
    send: &mut S,
    recv: &mut R,
    space_id: &str,
    is_server: bool,
    summary: &mut SyncSummary,
) -> Result<(), SyncError>
where
    S: tokio::io::AsyncWriteExt + Unpin,
    R: tokio::io::AsyncReadExt + Unpin,
{
    let local_digests = collect_local_digests(vault, space_id).await?;

    // Asymmetric digest exchange avoids QUIC flow-control deadlock.
    let peer_digests = if is_server {
        let peer = read_digest_pages(recv, space_id).await?;
        write_digest_pages(send, space_id, &local_digests).await?;
        peer
    } else {
        write_digest_pages(send, space_id, &local_digests).await?;
        read_digest_pages(recv, space_id).await?
    };

    let all_ids: HashSet<String> = local_digests
        .keys()
        .chain(peer_digests.keys())
        .cloned()
        .collect();
    let mut mismatched: Vec<String> = all_ids
        .into_iter()
        .filter(|oid| local_digests.get(oid) != peer_digests.get(oid))
        .collect();
    mismatched.sort();

    for oid in &mismatched {
        status.set_object(
            oid,
            ObjectSyncState {
                in_sync: false,
                last_peer_digest: peer_digests.get(oid).copied(),
            },
        );
    }

    if is_server {
        // Serve client wants, then request our own missing changes.
        for _ in 0..mismatched.len() {
            match framed_read(recv).await? {
                SyncMessage::WantChanges {
                    space_id: sid,
                    object_id,
                    have_heads,
                } => {
                    let n =
                        send_envelopes(vault, interrupt_after, send, &sid, &object_id, &have_heads)
                            .await?;
                    summary.envelopes_sent += n;
                    // Empty Changes keeps the client progressing when nothing to send.
                    if n == 0 {
                        framed_write(send, &SyncMessage::Changes { envelopes: vec![] }).await?;
                    }
                }
                other => {
                    return Err(SyncError::IrohTransport(format!(
                        "expected WantChanges, got {other:?}"
                    )));
                }
            }
        }
        for oid in &mismatched {
            let have = {
                let v = vault.lock().await;
                v.object_heads(oid)
                    .map_err(|e| SyncError::Vault(e.to_string()))?
            };
            framed_write(
                send,
                &SyncMessage::WantChanges {
                    space_id: space_id.to_string(),
                    object_id: oid.clone(),
                    have_heads: have,
                },
            )
            .await?;
            match framed_read(recv).await? {
                SyncMessage::Changes { envelopes } => {
                    summary.envelopes_received += envelopes.len();
                    let v = vault.lock().await;
                    let _ = v.import_envelopes(&envelopes);
                    if space_id == ACCOUNT_SPACE_ID {
                        let _ = v.refresh_space_keys_from_account();
                    }
                }
                other => {
                    return Err(SyncError::IrohTransport(format!(
                        "expected Changes, got {other:?}"
                    )));
                }
            }
        }
    } else {
        // Client: pull from server, then serve server wants.
        for oid in &mismatched {
            let have = {
                let v = vault.lock().await;
                v.object_heads(oid)
                    .map_err(|e| SyncError::Vault(e.to_string()))?
            };
            framed_write(
                send,
                &SyncMessage::WantChanges {
                    space_id: space_id.to_string(),
                    object_id: oid.clone(),
                    have_heads: have,
                },
            )
            .await?;
            match framed_read(recv).await? {
                SyncMessage::Changes { envelopes } => {
                    summary.envelopes_received += envelopes.len();
                    let v = vault.lock().await;
                    let _ = v.import_envelopes(&envelopes);
                    if space_id == ACCOUNT_SPACE_ID {
                        let _ = v.refresh_space_keys_from_account();
                    }
                }
                other => {
                    return Err(SyncError::IrohTransport(format!(
                        "expected Changes, got {other:?}"
                    )));
                }
            }
        }
        for _ in 0..mismatched.len() {
            match framed_read(recv).await? {
                SyncMessage::WantChanges {
                    space_id: sid,
                    object_id,
                    have_heads,
                } => {
                    let n =
                        send_envelopes(vault, interrupt_after, send, &sid, &object_id, &have_heads)
                            .await?;
                    summary.envelopes_sent += n;
                    if n == 0 {
                        framed_write(send, &SyncMessage::Changes { envelopes: vec![] }).await?;
                    }
                }
                other => {
                    return Err(SyncError::IrohTransport(format!(
                        "expected WantChanges, got {other:?}"
                    )));
                }
            }
        }
    }

    for oid in &mismatched {
        status.set_object(
            oid,
            ObjectSyncState {
                in_sync: true,
                last_peer_digest: peer_digests.get(oid).copied(),
            },
        );
    }
    Ok(())
}

async fn send_envelopes<S: tokio::io::AsyncWriteExt + Unpin>(
    vault: &Arc<Mutex<VaultManager>>,
    interrupt_after: &Arc<Mutex<Option<usize>>>,
    send: &mut S,
    space_id: &str,
    object_id: &str,
    have_heads: &[[u8; 32]],
) -> Result<usize, SyncError> {
    let mut envelopes = {
        let v = vault.lock().await;
        v.export_envelopes(space_id, object_id, have_heads)
            .map_err(|e| SyncError::Vault(e.to_string()))?
    };
    {
        let mut interrupt = interrupt_after.lock().await;
        if let Some(n) = interrupt.as_mut() {
            if *n == 0 {
                return Err(SyncError::IrohTransport("interrupted".into()));
            }
            if envelopes.len() > *n {
                envelopes.truncate(*n);
                *n = 0;
            } else {
                *n = n.saturating_sub(envelopes.len());
            }
        }
    }
    let count = envelopes.len();
    if count > 0 {
        framed_write(send, &SyncMessage::Changes { envelopes }).await?;
    }
    Ok(count)
}
