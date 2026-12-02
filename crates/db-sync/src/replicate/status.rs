//! Per-space and per-object sync status (sprint 42).

use std::collections::HashMap;
use std::sync::Mutex;

use db_core::{SpaceSyncDetail, SyncPhase};

/// Sync status for one space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpaceSyncStatus {
    Unknown,
    Offline,
    Syncing { pending: usize },
    Synced { at_ms: i64 },
    Error(String),
}

impl SpaceSyncStatus {
    pub fn as_phase(&self) -> SyncPhase {
        match self {
            Self::Unknown => SyncPhase::Unknown,
            Self::Offline => SyncPhase::Offline,
            Self::Syncing { .. } => SyncPhase::Syncing,
            Self::Synced { .. } => SyncPhase::Synced,
            Self::Error(_) => SyncPhase::Error,
        }
    }

    pub fn to_space_sync_detail(&self) -> SpaceSyncDetail {
        SpaceSyncDetail {
            phase: self.as_phase(),
            relay: 0,
            lan: match self {
                Self::Syncing { .. } | Self::Synced { .. } => 1,
                _ => 0,
            },
            direct: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectSyncState {
    pub in_sync: bool,
    pub last_peer_digest: Option<[u8; 32]>,
}

#[derive(Default)]
pub struct StatusMap {
    spaces: Mutex<HashMap<String, SpaceSyncStatus>>,
    objects: Mutex<HashMap<String, ObjectSyncState>>,
}

impl StatusMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_space(&self, space_id: &str, status: SpaceSyncStatus) {
        if let Ok(mut map) = self.spaces.lock() {
            map.insert(space_id.to_string(), status);
        }
    }

    pub fn space(&self, space_id: &str) -> SpaceSyncStatus {
        self.spaces
            .lock()
            .ok()
            .and_then(|m| m.get(space_id).cloned())
            .unwrap_or(SpaceSyncStatus::Unknown)
    }

    pub fn set_object(&self, object_id: &str, state: ObjectSyncState) {
        if let Ok(mut map) = self.objects.lock() {
            map.insert(object_id.to_string(), state);
        }
    }

    pub fn object(&self, object_id: &str) -> ObjectSyncState {
        self.objects
            .lock()
            .ok()
            .and_then(|m| m.get(object_id).cloned())
            .unwrap_or(ObjectSyncState {
                in_sync: false,
                last_peer_digest: None,
            })
    }
}
