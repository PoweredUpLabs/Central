//! Fetch missing sealed chunks over `central/blob/1` (sprint 49).
//!
//! Peers and sync nodes store and serve sealed ciphertext without a read key.
//! After chunks arrive, the reader opens them and verifies BLAKE3(plaintext) == cid.

use crate::seal::{chunk_count, cid_from_raw, cid_raw_bytes, Cas, CHUNK_PLAINTEXT_MAX};
use crate::{CasError, Cid};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use vault_keys::SpaceKeys;

/// ALPN for sealed blob transfer (sprint 46 / 49).
pub const BLOB_ALPN: &[u8] = b"central/blob/1";

/// Wire messages for `central/blob/1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BlobMessage {
    Has {
        cid: [u8; 32],
    },
    Want {
        cid: [u8; 32],
        range: (u64, u64),
    },
    Chunk {
        cid: [u8; 32],
        offset: u64,
        data: Vec<u8>,
    },
    Done {
        cid: [u8; 32],
    },
}

/// Transport that can exchange [`BlobMessage`] frames (Iroh stream, test duplex, …).
#[async_trait]
pub trait BlobTransport: Send {
    async fn send(&mut self, msg: &BlobMessage) -> Result<(), CasError>;
    async fn recv(&mut self) -> Result<BlobMessage, CasError>;
}

async fn serve_want<T: BlobTransport>(
    cas: &Cas,
    transport: &mut T,
    cid: &Cid,
    start: u64,
    end: u64,
) -> Result<(), CasError> {
    let meta_len = cas.plaintext_len(cid)?.unwrap_or(0);
    let chunks = cas.chunk_count_for(cid)?.unwrap_or(0);
    if chunks == 0 {
        return Err(CasError::PeerFetchFailed(
            cid.clone(),
            "peer has no sealed chunks".into(),
        ));
    }
    let end = if end == u64::MAX {
        meta_len
    } else {
        end.min(meta_len)
    };
    let raw = cid_raw_bytes(cid)?;
    if start >= end && meta_len > 0 {
        transport.send(&BlobMessage::Done { cid: raw }).await?;
        return Ok(());
    }
    let first = (start / CHUNK_PLAINTEXT_MAX as u64) as u32;
    let last = if end == 0 {
        0
    } else {
        ((end - 1) / CHUNK_PLAINTEXT_MAX as u64) as u32
    };
    for index in first..=last.min(chunks.saturating_sub(1)) {
        let sealed = cas.read_sealed_chunk(cid, index)?.ok_or_else(|| {
            CasError::PeerFetchFailed(cid.clone(), format!("missing sealed chunk {index}"))
        })?;
        let offset = index as u64 * CHUNK_PLAINTEXT_MAX as u64;
        transport
            .send(&BlobMessage::Chunk {
                cid: raw,
                offset,
                data: sealed,
            })
            .await?;
    }
    transport.send(&BlobMessage::Done { cid: raw }).await?;
    Ok(())
}

/// Pull sealed chunks for `cid` into `local` (resumes by skipping present chunks).
pub async fn fetch_range_into<T: BlobTransport>(
    local: &Cas,
    remote: &mut T,
    cid: &Cid,
    start: u64,
    end: u64,
    known_len: u64,
) -> Result<(), CasError> {
    let raw = cid_raw_bytes(cid)?;
    let chunks_needed = chunk_count(known_len);
    let mut resume_start = start;
    let first = (start / CHUNK_PLAINTEXT_MAX as u64) as u32;
    let last = chunks_needed.saturating_sub(1);
    for index in first..=last {
        if local.read_sealed_chunk(cid, index)?.is_none() {
            resume_start = index as u64 * CHUNK_PLAINTEXT_MAX as u64;
            break;
        }
        if index == last {
            // All chunks present — ensure meta/flag.
            finalize_meta(local, cid, known_len)?;
            return Ok(());
        }
    }

    remote
        .send(&BlobMessage::Want {
            cid: raw,
            range: (resume_start, end.min(known_len).max(known_len)),
        })
        .await?;

    loop {
        match remote.recv().await? {
            BlobMessage::Chunk {
                cid: msg_cid,
                offset,
                data,
            } => {
                if msg_cid != raw {
                    continue;
                }
                let index = (offset / CHUNK_PLAINTEXT_MAX as u64) as u32;
                local.put_sealed_chunk(cid, index, &data, None, None)?;
            }
            BlobMessage::Done { cid: msg_cid } if msg_cid == raw => break,
            BlobMessage::Has { .. } | BlobMessage::Done { .. } | BlobMessage::Want { .. } => {}
        }
    }
    finalize_meta(local, cid, known_len)?;
    Ok(())
}

fn finalize_meta(local: &Cas, cid: &Cid, known_len: u64) -> Result<(), CasError> {
    let chunks = chunk_count(known_len);
    for index in 0..chunks {
        let data = local.read_sealed_chunk(cid, index)?.ok_or_else(|| {
            CasError::PeerFetchFailed(
                cid.clone(),
                format!("incomplete after fetch: chunk {index}"),
            )
        })?;
        local.put_sealed_chunk(cid, index, &data, Some(known_len), Some(chunks))?;
    }
    Ok(())
}

/// Fetch sealed chunks for `cid` into `local`, then open and verify plaintext.
pub async fn fetch_and_open<T: BlobTransport>(
    local: &Cas,
    remote: &mut T,
    space_keys: &SpaceKeys,
    space_id: &str,
    cid: &Cid,
    known_len: u64,
) -> Result<Vec<u8>, CasError> {
    if local.has_sealed(cid) {
        return local.get_open(space_keys, space_id, cid);
    }
    let raw = cid_raw_bytes(cid)?;
    remote.send(&BlobMessage::Has { cid: raw }).await?;
    fetch_range_into(local, remote, cid, 0, known_len, known_len).await?;
    local.get_open(space_keys, space_id, cid)
}

/// Open a remote file object: block until enough chunks arrive, or return a clear error.
pub async fn open_remote_file<T: BlobTransport>(
    local: &Cas,
    remote: &mut T,
    space_keys: &SpaceKeys,
    space_id: &str,
    cid: &Cid,
    size: u64,
) -> Result<Vec<u8>, CasError> {
    match fetch_and_open(local, remote, space_keys, space_id, cid, size).await {
        Ok(bytes) => Ok(bytes),
        Err(err) => Err(CasError::PeerFetchFailed(
            cid.clone(),
            format!("opening remote file failed: {err}"),
        )),
    }
}

/// Paired memory transports that share opposite queues (tests / resume harness).
pub struct PairedBlobEndpoint {
    tx: std::sync::Arc<std::sync::Mutex<std::collections::VecDeque<BlobMessage>>>,
    rx: std::sync::Arc<std::sync::Mutex<std::collections::VecDeque<BlobMessage>>>,
    pub fail_after_chunks: Option<usize>,
    chunks_sent: usize,
}

impl PairedBlobEndpoint {
    pub fn pair() -> (Self, Self) {
        let a = std::sync::Arc::new(std::sync::Mutex::new(std::collections::VecDeque::new()));
        let b = std::sync::Arc::new(std::sync::Mutex::new(std::collections::VecDeque::new()));
        (
            Self {
                tx: a.clone(),
                rx: b.clone(),
                fail_after_chunks: None,
                chunks_sent: 0,
            },
            Self {
                tx: b,
                rx: a,
                fail_after_chunks: None,
                chunks_sent: 0,
            },
        )
    }
}

#[async_trait]
impl BlobTransport for PairedBlobEndpoint {
    async fn send(&mut self, msg: &BlobMessage) -> Result<(), CasError> {
        if let BlobMessage::Chunk { .. } = msg {
            if let Some(limit) = self.fail_after_chunks {
                if self.chunks_sent >= limit {
                    return Err(CasError::PeerFetchFailed(
                        Cid::from_hex("00".repeat(32)),
                        "interrupted blob transfer".into(),
                    ));
                }
            }
            self.chunks_sent += 1;
        }
        self.tx
            .lock()
            .map_err(|_| CasError::Io(std::io::Error::other("blob pipe lock poisoned")))?
            .push_back(msg.clone());
        Ok(())
    }

    async fn recv(&mut self) -> Result<BlobMessage, CasError> {
        for _ in 0..10_000 {
            if let Some(msg) = self
                .rx
                .lock()
                .map_err(|_| CasError::Io(std::io::Error::other("blob pipe lock poisoned")))?
                .pop_front()
            {
                return Ok(msg);
            }
            tokio::task::yield_now().await;
        }
        Err(CasError::Io(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "blob pipe recv timeout",
        )))
    }
}

/// Drive a Want/Chunk exchange where `server` holds sealed bytes.
pub async fn transfer_sealed_between(
    server_cas: &Cas,
    client_cas: &Cas,
    space_keys: &SpaceKeys,
    space_id: &str,
    cid: &Cid,
    size: u64,
    interrupt_after_chunks: Option<usize>,
) -> Result<Vec<u8>, CasError> {
    let (mut client_ep, mut server_ep) = PairedBlobEndpoint::pair();
    if let Some(n) = interrupt_after_chunks {
        server_ep.fail_after_chunks = Some(n);
    }

    let server = server_cas.clone();
    let server_task = tokio::spawn(async move {
        loop {
            let msg = server_ep.recv().await?;
            match msg {
                BlobMessage::Has { .. } => {}
                BlobMessage::Want { cid: raw, range } => {
                    let c = cid_from_raw(&raw);
                    serve_want(&server, &mut server_ep, &c, range.0, range.1).await?;
                    break;
                }
                BlobMessage::Done { .. } => break,
                BlobMessage::Chunk { .. } => {}
            }
        }
        Ok::<(), CasError>(())
    });

    let result =
        open_remote_file(client_cas, &mut client_ep, space_keys, space_id, cid, size).await;
    let server_result = server_task
        .await
        .map_err(|err| CasError::Io(std::io::Error::other(err.to_string())))?;
    // Interrupted transfers fail on the client; server may also error — prefer client err.
    match result {
        Ok(bytes) => {
            server_result?;
            Ok(bytes)
        }
        Err(err) => Err(err),
    }
}

/// Serve one Want from a peer (used by db-sync blob sessions).
pub async fn serve_one_want<T: BlobTransport>(
    cas: &Cas,
    transport: &mut T,
    cid: &Cid,
    start: u64,
    end: u64,
) -> Result<(), CasError> {
    serve_want(cas, transport, cid, start, end).await
}
