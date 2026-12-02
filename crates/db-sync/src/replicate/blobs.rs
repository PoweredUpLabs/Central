//! Sealed blob transfer over `central/blob/1` (sprint 49).
//!
//! Peers without a space read key can still store and serve sealed chunks.

use std::sync::Arc;

use iroh::NodeAddr;
use storage_cas::{
    cid_from_raw, cid_raw_bytes, fetch_range_into, open_remote_file, serve_one_want, BlobMessage,
    BlobTransport, Cas, Cid, BLOB_ALPN,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::Mutex;
use vault_keys::SpaceKeys;

use crate::SyncError;

/// Maximum blob frame payload (16 MiB).
pub const MAX_BLOB_FRAME_BYTES: usize = 16 * 1024 * 1024;

/// Framed writer/reader for [`BlobMessage`] on an Iroh bi-stream.
pub struct BlobStream<S, R> {
    send: S,
    recv: R,
}

impl<S, R> BlobStream<S, R>
where
    S: AsyncWriteExt + Unpin + Send,
    R: AsyncReadExt + Unpin + Send,
{
    pub fn new(send: S, recv: R) -> Self {
        Self { send, recv }
    }
}

#[async_trait::async_trait]
impl<S, R> BlobTransport for BlobStream<S, R>
where
    S: AsyncWriteExt + Unpin + Send,
    R: AsyncReadExt + Unpin + Send,
{
    async fn send(&mut self, msg: &BlobMessage) -> Result<(), storage_cas::CasError> {
        let bytes = serde_json::to_vec(msg).map_err(|err| {
            storage_cas::CasError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, err))
        })?;
        if bytes.len() > MAX_BLOB_FRAME_BYTES {
            return Err(storage_cas::CasError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "blob frame too large",
            )));
        }
        let len = (bytes.len() as u32).to_be_bytes();
        self.send
            .write_all(&len)
            .await
            .map_err(storage_cas::CasError::Io)?;
        self.send
            .write_all(&bytes)
            .await
            .map_err(storage_cas::CasError::Io)?;
        self.send.flush().await.map_err(storage_cas::CasError::Io)?;
        Ok(())
    }

    async fn recv(&mut self) -> Result<BlobMessage, storage_cas::CasError> {
        let mut len_buf = [0u8; 4];
        self.recv
            .read_exact(&mut len_buf)
            .await
            .map_err(storage_cas::CasError::Io)?;
        let len = u32::from_be_bytes(len_buf) as usize;
        if len > MAX_BLOB_FRAME_BYTES {
            return Err(storage_cas::CasError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "blob frame length exceeds cap",
            )));
        }
        let mut buf = vec![0u8; len];
        self.recv
            .read_exact(&mut buf)
            .await
            .map_err(storage_cas::CasError::Io)?;
        serde_json::from_slice(&buf).map_err(|err| {
            storage_cas::CasError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, err))
        })
    }
}

/// Binding used by the Iroh accept loop for inbound blob sessions.
#[derive(Clone)]
pub struct BlobServeBinding {
    pub cas: Arc<Mutex<Cas>>,
}

/// Handle one inbound blob bi-stream: answer Has/Want with sealed Chunk/Done.
pub async fn handle_inbound_blob_stream(
    cas: &Cas,
    send: &mut (impl AsyncWriteExt + Unpin + Send),
    recv: &mut (impl AsyncReadExt + Unpin + Send),
) -> Result<(), SyncError> {
    let mut stream = BlobStream::new(send, recv);
    loop {
        let msg = match stream.recv().await {
            Ok(m) => m,
            Err(_) => break,
        };
        match msg {
            BlobMessage::Has { cid } => {
                let c = cid_from_raw(&cid);
                if cas.has_sealed(&c) {
                    // Peer will follow with Want; no Done on Has alone.
                }
            }
            BlobMessage::Want { cid, range } => {
                let c = cid_from_raw(&cid);
                serve_one_want(cas, &mut stream, &c, range.0, range.1)
                    .await
                    .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
            }
            BlobMessage::Done { .. } => break,
            BlobMessage::Chunk { .. } => {}
        }
    }
    Ok(())
}

/// Fetch a sealed cid from `peer` over `central/blob/1`, open with space keys.
pub async fn fetch_blob_from_peer(
    endpoint: &iroh::Endpoint,
    peer: NodeAddr,
    local: &Cas,
    space_keys: &SpaceKeys,
    space_id: &str,
    cid: &Cid,
    size: u64,
) -> Result<Vec<u8>, SyncError> {
    let conn = endpoint
        .connect(peer, BLOB_ALPN)
        .await
        .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
    let (send, recv) = conn
        .open_bi()
        .await
        .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
    let mut stream = BlobStream::new(send, recv);
    let bytes = open_remote_file(local, &mut stream, space_keys, space_id, cid, size)
        .await
        .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
    conn.close(0u8.into(), b"ok");
    Ok(bytes)
}

/// Resume an interrupted sealed-chunk transfer into `local`.
pub async fn resume_blob_fetch(
    endpoint: &iroh::Endpoint,
    peer: NodeAddr,
    local: &Cas,
    cid: &Cid,
    size: u64,
) -> Result<(), SyncError> {
    let conn = endpoint
        .connect(peer, BLOB_ALPN)
        .await
        .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
    let (send, recv) = conn
        .open_bi()
        .await
        .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
    let mut stream = BlobStream::new(send, recv);
    let raw = cid_raw_bytes(cid).map_err(|e| SyncError::IrohTransport(e.to_string()))?;
    stream
        .send(&BlobMessage::Has { cid: raw })
        .await
        .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
    fetch_range_into(local, &mut stream, cid, 0, size, size)
        .await
        .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
    conn.close(0u8.into(), b"ok");
    Ok(())
}

/// Store opaque sealed chunks without a read key (node / untrusted peer path).
pub fn store_opaque_sealed_chunk(
    cas: &Cas,
    cid: &Cid,
    index: u32,
    sealed: &[u8],
    total_len: u64,
    total_chunks: u32,
) -> Result<(), SyncError> {
    cas.put_sealed_chunk(cid, index, sealed, Some(total_len), Some(total_chunks))
        .map_err(|e| SyncError::IrohTransport(e.to_string()))
}
