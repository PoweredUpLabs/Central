//! Space replication over Iroh (sprint 42). Behaviour-only Automerge + Iroh.
//! Sealed blob transfer over `central/blob/1` (sprint 49).

mod blobs;
mod restore;
mod session;
mod status;
mod wire;

pub use blobs::{
    fetch_blob_from_peer, handle_inbound_blob_stream, resume_blob_fetch, store_opaque_sealed_chunk,
    BlobServeBinding, BlobStream, MAX_BLOB_FRAME_BYTES,
};
pub use restore::restore_account_from_node;
pub use session::{accept_session, handle_inbound_stream, Replicator, SyncSummary};
pub use status::{ObjectSyncState, SpaceSyncStatus, StatusMap};
pub use wire::{framed_read, framed_write, SyncMessage, MAX_FRAME_BYTES, SPACE_SYNC_ALPN};
