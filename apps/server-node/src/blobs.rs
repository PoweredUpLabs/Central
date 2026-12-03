//! Sealed file chunk storage and `central/blob/1` protocol.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::auth::NodeAuth;
use crate::store::NodeStore;
use crate::NodeError;

/// ALPN for sealed blob transfer (sprint 46 / 49).
pub const BLOB_ALPN: &[u8] = b"central/blob/1";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BlobMessage {
    /// Auth preamble (same challenge scheme as sync).
    Hello {
        account_public: [u8; 32],
        device_cert: Vec<u8>,
    },
    Challenge {
        nonce: [u8; 32],
    },
    ChallengeResponse {
        signature: Vec<u8>,
        device_cert: Vec<u8>,
    },
    PutBlob {
        chunk_id: String,
        bytes: Vec<u8>,
    },
    GetBlob {
        chunk_id: String,
        /// Inclusive start, exclusive end. `None` = whole blob.
        range: Option<(u64, u64)>,
    },
    HasBlob {
        chunk_id: String,
    },
    DeleteBlob {
        chunk_id: String,
    },
    BlobData {
        bytes: Vec<u8>,
    },
    BlobPresent {
        present: bool,
    },
    BlobOk,
    BlobError {
        message: String,
    },
}

pub struct NodeBlobStore {
    store: Arc<NodeStore>,
}

impl NodeBlobStore {
    pub fn new(store: Arc<NodeStore>) -> Self {
        Self { store }
    }

    pub fn blob_path(&self, chunk_id: &str) -> PathBuf {
        let hex = if chunk_id.chars().all(|c| c.is_ascii_hexdigit()) && chunk_id.len() >= 2 {
            chunk_id.to_lowercase()
        } else {
            hex::encode(blake3::hash(chunk_id.as_bytes()).as_bytes())
        };
        let shard = &hex[..2];
        self.store.blobs_dir.join(shard).join(&hex)
    }

    pub fn put(
        &self,
        account_public: &[u8; 32],
        chunk_id: &str,
        bytes: &[u8],
    ) -> Result<(), NodeError> {
        self.store
            .record_blob(account_public, chunk_id, bytes.len() as u64)?;
        let path = self.blob_path(chunk_id);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, bytes)?;
        Ok(())
    }

    pub fn get_range(
        &self,
        chunk_id: &str,
        range: Option<(u64, u64)>,
    ) -> Result<Vec<u8>, NodeError> {
        let path = self.blob_path(chunk_id);
        if !path.exists() {
            return Err(NodeError::NotFound(format!("blob {chunk_id}")));
        }
        let data = std::fs::read(&path)?;
        match range {
            None => Ok(data),
            Some((start, end)) => {
                let start = start as usize;
                let end = (end as usize).min(data.len());
                if start > end || start > data.len() {
                    return Err(NodeError::Store("blob range out of bounds".into()));
                }
                Ok(data[start..end].to_vec())
            }
        }
    }

    pub fn has(&self, chunk_id: &str) -> bool {
        self.blob_path(chunk_id).exists()
    }

    pub fn delete(&self, chunk_id: &str) -> Result<(), NodeError> {
        let path = self.blob_path(chunk_id);
        if path.exists() {
            std::fs::remove_file(&path)?;
        }
        self.store.delete_blob_meta(chunk_id)?;
        Ok(())
    }
}

pub async fn framed_write_blob<W: AsyncWriteExt + Unpin>(
    writer: &mut W,
    msg: &BlobMessage,
) -> Result<(), NodeError> {
    let bytes = serde_json::to_vec(msg).map_err(|e| NodeError::Store(e.to_string()))?;
    let len = (bytes.len() as u32).to_be_bytes();
    writer.write_all(&len).await?;
    writer.write_all(&bytes).await?;
    writer.flush().await?;
    Ok(())
}

pub async fn framed_read_blob<R: AsyncReadExt + Unpin>(
    reader: &mut R,
) -> Result<BlobMessage, NodeError> {
    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf).await?;
    let len = u32::from_be_bytes(len_buf) as usize;
    if len > 16 * 1024 * 1024 {
        return Err(NodeError::Store("blob frame too large".into()));
    }
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf).await?;
    serde_json::from_slice(&buf).map_err(|e| NodeError::Store(e.to_string()))
}

pub async fn handle_blob_stream<S, R>(
    store: &Arc<NodeStore>,
    auth: &NodeAuth,
    blobs: &NodeBlobStore,
    send: &mut S,
    recv: &mut R,
) -> Result<(), NodeError>
where
    S: AsyncWriteExt + Unpin,
    R: AsyncReadExt + Unpin,
{
    let BlobMessage::Hello {
        account_public,
        device_cert,
    } = framed_read_blob(recv).await?
    else {
        return Err(NodeError::Auth("blob stream expected Hello".into()));
    };

    let nonce = auth.issue_challenge();
    framed_write_blob(send, &BlobMessage::Challenge { nonce }).await?;
    let BlobMessage::ChallengeResponse {
        signature,
        device_cert: resp_cert,
    } = framed_read_blob(recv).await?
    else {
        return Err(NodeError::Auth(
            "blob stream expected ChallengeResponse".into(),
        ));
    };
    let cert = if resp_cert.is_empty() {
        device_cert
    } else {
        resp_cert
    };
    auth.verify_device_auth(store, &account_public, &cert, &nonce, &signature, true)?;

    loop {
        let msg = match framed_read_blob(recv).await {
            Ok(m) => m,
            Err(_) => break,
        };
        match msg {
            BlobMessage::PutBlob { chunk_id, bytes } => {
                match blobs.put(&account_public, &chunk_id, &bytes) {
                    Ok(()) => framed_write_blob(send, &BlobMessage::BlobOk).await?,
                    Err(e) => {
                        framed_write_blob(
                            send,
                            &BlobMessage::BlobError {
                                message: e.to_string(),
                            },
                        )
                        .await?;
                    }
                }
            }
            BlobMessage::GetBlob { chunk_id, range } => match blobs.get_range(&chunk_id, range) {
                Ok(bytes) => framed_write_blob(send, &BlobMessage::BlobData { bytes }).await?,
                Err(e) => {
                    framed_write_blob(
                        send,
                        &BlobMessage::BlobError {
                            message: e.to_string(),
                        },
                    )
                    .await?;
                }
            },
            BlobMessage::HasBlob { chunk_id } => {
                framed_write_blob(
                    send,
                    &BlobMessage::BlobPresent {
                        present: blobs.has(&chunk_id),
                    },
                )
                .await?;
            }
            BlobMessage::DeleteBlob { chunk_id } => match blobs.delete(&chunk_id) {
                Ok(()) => framed_write_blob(send, &BlobMessage::BlobOk).await?,
                Err(e) => {
                    framed_write_blob(
                        send,
                        &BlobMessage::BlobError {
                            message: e.to_string(),
                        },
                    )
                    .await?;
                }
            },
            BlobMessage::BlobOk
            | BlobMessage::BlobData { .. }
            | BlobMessage::BlobPresent { .. } => {}
            other => {
                framed_write_blob(
                    send,
                    &BlobMessage::BlobError {
                        message: format!("unexpected {other:?}"),
                    },
                )
                .await?;
            }
        }
    }
    Ok(())
}

/// Resolve a blob path for tests without constructing the full node.
pub fn blob_path_for(blobs_dir: &Path, chunk_id: &str) -> PathBuf {
    let hex = if chunk_id.chars().all(|c| c.is_ascii_hexdigit()) && chunk_id.len() >= 2 {
        chunk_id.to_lowercase()
    } else {
        hex::encode(blake3::hash(chunk_id.as_bytes()).as_bytes())
    };
    blobs_dir.join(&hex[..2]).join(&hex)
}
