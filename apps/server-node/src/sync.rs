//! Serve sprint-42 `central/sync/1` from the node store (no read key).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use db_core::ACCOUNT_SPACE_ID;
use db_sync::{framed_read, framed_write, SyncMessage, SPACE_SYNC_ALPN};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::auth::NodeAuth;
use crate::store::NodeStore;
use crate::NodeError;

pub use db_sync::SPACE_SYNC_ALPN as NODE_SYNC_ALPN;

pub async fn handle_inbound<S, R>(
    store: &Arc<NodeStore>,
    auth: &NodeAuth,
    send: &mut S,
    recv: &mut R,
) -> Result<(), NodeError>
where
    S: AsyncWriteExt + Unpin,
    R: AsyncReadExt + Unpin,
{
    // Peek by reading first message — Hello starts a full session; Changes is live push.
    // We need a custom path: re-read isn't possible, so handle from first frame.
    let first = framed_read(recv)
        .await
        .map_err(|e| NodeError::Sync(e.to_string()))?;
    match first {
        SyncMessage::Hello {
            account_public,
            device_cert,
            spaces: peer_spaces,
        } => {
            handle_sync_after_hello(
                store,
                auth,
                send,
                recv,
                account_public,
                device_cert,
                peer_spaces,
            )
            .await
        }
        SyncMessage::Changes { envelopes } => {
            // Live push without auth is refused; require empty handling.
            let _ = envelopes;
            framed_write(send, &SyncMessage::Done)
                .await
                .map_err(|e| NodeError::Sync(e.to_string()))?;
            Err(NodeError::Auth(
                "live push requires a full Hello session on the sync node".into(),
            ))
        }
        other => Err(NodeError::Sync(format!(
            "unexpected inbound start: {other:?}"
        ))),
    }
}

async fn handle_sync_after_hello<S, R>(
    store: &Arc<NodeStore>,
    auth: &NodeAuth,
    send: &mut S,
    recv: &mut R,
    account_public: [u8; 32],
    device_cert: Vec<u8>,
    peer_spaces: Vec<String>,
) -> Result<(), NodeError>
where
    S: AsyncWriteExt + Unpin,
    R: AsyncReadExt + Unpin,
{
    if !store.is_enrolled(&account_public)? {
        return Err(NodeError::Auth("account is not enrolled".into()));
    }

    let nonce = auth.issue_challenge();
    framed_write(send, &SyncMessage::Challenge { nonce })
        .await
        .map_err(|e| NodeError::Sync(e.to_string()))?;

    let SyncMessage::ChallengeResponse {
        signature,
        device_cert: resp_cert,
    } = framed_read(recv)
        .await
        .map_err(|e| NodeError::Sync(e.to_string()))?
    else {
        return Err(NodeError::Auth("expected ChallengeResponse".into()));
    };
    let cert = if resp_cert.is_empty() {
        device_cert
    } else {
        resp_cert
    };
    auth.verify_device_auth(store, &account_public, &cert, &nonce, &signature, true)?;

    let mut spaces: HashSet<String> = peer_spaces.into_iter().collect();
    spaces.extend(store.spaces_for_account(&account_public)?);
    spaces.insert(ACCOUNT_SPACE_ID.to_string());
    let mut ordered: Vec<String> = spaces.into_iter().collect();
    ordered.sort();
    if let Some(pos) = ordered.iter().position(|s| s == ACCOUNT_SPACE_ID) {
        let acc = ordered.remove(pos);
        ordered.insert(0, acc);
    }

    framed_write(
        send,
        &SyncMessage::Hello {
            account_public,
            device_cert: cert,
            spaces: ordered.clone(),
        },
    )
    .await
    .map_err(|e| NodeError::Sync(e.to_string()))?;

    for space_id in &ordered {
        exchange_space(store, &account_public, send, recv, space_id).await?;
    }

    framed_write(send, &SyncMessage::Done)
        .await
        .map_err(|e| NodeError::Sync(e.to_string()))?;

    loop {
        match framed_read(recv).await {
            Ok(SyncMessage::Done) | Err(_) => break,
            Ok(SyncMessage::Changes { envelopes }) => {
                let _ = store.put_envelopes(&account_public, &envelopes)?;
            }
            Ok(SyncMessage::WantChanges {
                space_id,
                object_id,
                have_heads,
            }) => {
                send_missing(store, send, &space_id, &object_id, &have_heads).await?;
            }
            Ok(_) => {}
        }
    }
    Ok(())
}

async fn exchange_space<S, R>(
    store: &Arc<NodeStore>,
    account_public: &[u8; 32],
    send: &mut S,
    recv: &mut R,
    space_id: &str,
) -> Result<(), NodeError>
where
    S: AsyncWriteExt + Unpin,
    R: AsyncReadExt + Unpin,
{
    let local = collect_digests(store, space_id)?;
    // Server reads client digests first (same as vault Replicator is_server=true).
    let peer = read_digest_pages(recv, space_id).await?;
    write_digest_pages(send, space_id, &local).await?;

    let all_ids: HashSet<String> = local.keys().chain(peer.keys()).cloned().collect();
    let mut mismatched: Vec<String> = all_ids
        .into_iter()
        .filter(|oid| local.get(oid) != peer.get(oid))
        .collect();
    mismatched.sort();

    for _ in 0..mismatched.len() {
        match framed_read(recv)
            .await
            .map_err(|e| NodeError::Sync(e.to_string()))?
        {
            SyncMessage::WantChanges {
                space_id: sid,
                object_id,
                have_heads,
            } => {
                let n = send_missing(store, send, &sid, &object_id, &have_heads).await?;
                if n == 0 {
                    framed_write(send, &SyncMessage::Changes { envelopes: vec![] })
                        .await
                        .map_err(|e| NodeError::Sync(e.to_string()))?;
                }
            }
            other => {
                return Err(NodeError::Sync(format!(
                    "expected WantChanges, got {other:?}"
                )));
            }
        }
    }

    for oid in &mismatched {
        let have = store.object_heads(space_id, oid)?;
        framed_write(
            send,
            &SyncMessage::WantChanges {
                space_id: space_id.to_string(),
                object_id: oid.clone(),
                have_heads: have,
            },
        )
        .await
        .map_err(|e| NodeError::Sync(e.to_string()))?;
        match framed_read(recv)
            .await
            .map_err(|e| NodeError::Sync(e.to_string()))?
        {
            SyncMessage::Changes { envelopes } => {
                store.put_envelopes(account_public, &envelopes)?;
            }
            other => {
                return Err(NodeError::Sync(format!("expected Changes, got {other:?}")));
            }
        }
    }
    Ok(())
}

fn collect_digests(
    store: &NodeStore,
    space_id: &str,
) -> Result<HashMap<String, [u8; 32]>, NodeError> {
    let mut offset = 0usize;
    let page_size = 64usize;
    let mut local = HashMap::new();
    loop {
        let page = store.space_digest_page(space_id, offset, page_size)?;
        let done = page.len() < page_size;
        for (oid, dig) in page {
            local.insert(oid, dig);
        }
        if done {
            break;
        }
        offset += page_size;
    }
    Ok(local)
}

async fn write_digest_pages<S: AsyncWriteExt + Unpin>(
    send: &mut S,
    space_id: &str,
    digests: &HashMap<String, [u8; 32]>,
) -> Result<(), NodeError> {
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
        .await
        .map_err(|e| NodeError::Sync(e.to_string()))?;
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
        .await
        .map_err(|e| NodeError::Sync(e.to_string()))?;
        offset = end;
    }
    Ok(())
}

async fn read_digest_pages<R: AsyncReadExt + Unpin>(
    recv: &mut R,
    space_id: &str,
) -> Result<HashMap<String, [u8; 32]>, NodeError> {
    let mut peer = HashMap::new();
    loop {
        match framed_read(recv)
            .await
            .map_err(|e| NodeError::Sync(e.to_string()))?
        {
            SyncMessage::Digest {
                space_id: sid,
                page,
                done,
            } if sid == space_id => {
                for (oid, dig) in page {
                    peer.insert(oid, dig);
                }
                if done {
                    break;
                }
            }
            other => {
                return Err(NodeError::Sync(format!(
                    "unexpected during digest: {other:?}"
                )));
            }
        }
    }
    Ok(peer)
}

async fn send_missing<S: AsyncWriteExt + Unpin>(
    store: &NodeStore,
    send: &mut S,
    space_id: &str,
    object_id: &str,
    have_heads: &[[u8; 32]],
) -> Result<usize, NodeError> {
    let envelopes = store.envelopes_missing(space_id, object_id, have_heads)?;
    let count = envelopes.len();
    if count > 0 {
        framed_write(send, &SyncMessage::Changes { envelopes })
            .await
            .map_err(|e| NodeError::Sync(e.to_string()))?;
    }
    Ok(count)
}

pub fn sync_alpn() -> &'static [u8] {
    SPACE_SYNC_ALPN
}
