//! Space replication over Iroh (sprint 42). Behaviour-only Automerge + Iroh.

mod session;
mod status;
mod wire;

pub use session::{accept_session, handle_inbound_stream, Replicator, SyncSummary};
pub use status::{ObjectSyncState, SpaceSyncStatus, StatusMap};
pub use wire::{framed_read, framed_write, SyncMessage, MAX_FRAME_BYTES, SPACE_SYNC_ALPN};
