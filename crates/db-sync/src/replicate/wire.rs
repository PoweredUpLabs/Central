//! Framed sync wire protocol (`central/sync/1`).

use db_core::Envelope;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::SyncError;

/// ALPN for sealed space replication (sprint 42).
pub const SPACE_SYNC_ALPN: &[u8] = b"central/sync/1";

/// Maximum frame payload (16 MiB).
pub const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SyncMessage {
    Hello {
        account_public: [u8; 32],
        device_cert: Vec<u8>,
        spaces: Vec<String>,
    },
    /// Sync-node auth (sprint 46). Vault peers never send this.
    Challenge {
        nonce: [u8; 32],
    },
    /// Device signature over the challenge nonce, plus the device certificate.
    ChallengeResponse {
        signature: Vec<u8>,
        device_cert: Vec<u8>,
    },
    Digest {
        space_id: String,
        page: Vec<(String, [u8; 32])>,
        done: bool,
    },
    WantChanges {
        space_id: String,
        object_id: String,
        have_heads: Vec<[u8; 32]>,
    },
    Changes {
        envelopes: Vec<Envelope>,
    },
    Done,
}

pub async fn framed_write<W: AsyncWriteExt + Unpin>(
    writer: &mut W,
    msg: &SyncMessage,
) -> Result<(), SyncError> {
    let bytes = serde_json::to_vec(msg)?;
    if bytes.len() > MAX_FRAME_BYTES {
        return Err(SyncError::IrohTransport(format!(
            "frame exceeds {} bytes",
            MAX_FRAME_BYTES
        )));
    }
    let len = (bytes.len() as u32).to_be_bytes();
    writer
        .write_all(&len)
        .await
        .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
    writer
        .write_all(&bytes)
        .await
        .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
    writer
        .flush()
        .await
        .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
    Ok(())
}

pub async fn framed_read<R: AsyncReadExt + Unpin>(
    reader: &mut R,
) -> Result<SyncMessage, SyncError> {
    let mut len_buf = [0u8; 4];
    reader
        .read_exact(&mut len_buf)
        .await
        .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
    let len = u32::from_be_bytes(len_buf) as usize;
    if len > MAX_FRAME_BYTES {
        return Err(SyncError::IrohTransport(format!(
            "frame length {len} exceeds cap"
        )));
    }
    let mut buf = vec![0u8; len];
    reader
        .read_exact(&mut buf)
        .await
        .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
    Ok(serde_json::from_slice(&buf)?)
}
