//! Sprint 32 sync — local-only peer mode and file fetch policy.
//!
//! Dewey: `ENG.SYN.210.403.COR`, `ENG.SYN.220.201.COR`.
//! Sprint 49 rebind: [`FileFetchPolicy`] maps onto [`storage_cas::FetchPolicy`].

use crate::{FoundOwnerDevice, OwnerAnnouncement, SyncError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::net::IpAddr;
use storage_cas::{FetchPolicy, DEFAULT_AUTO_DOWNLOAD_UNDER_BYTES};

/// Dewey: `ENG.SYN.210.403.COR`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncReach {
    /// Sync with any reachable peer (local network, direct path, or relay).
    Open,
    /// Sync only with peers on the local network.
    LocalOnly,
}

impl SyncReach {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::LocalOnly => "local_only",
        }
    }
}

/// Dewey: `ENG.SYN.220.201.COR` (re-backed by sprint 49 [`FetchPolicy`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileFetchPolicy {
    /// User must fetch each file by hand.
    Manual,
    /// Automatically download files at or under `max_auto_bytes`.
    SizeCap { max_auto_bytes: u64 },
    /// Automatically download every file.
    Unlimited,
}

impl FileFetchPolicy {
    pub fn allows_automatic(&self, byte_len: u64) -> bool {
        match self {
            Self::Manual => false,
            Self::SizeCap { max_auto_bytes } => byte_len <= *max_auto_bytes,
            Self::Unlimited => true,
        }
    }

    /// Map onto the sprint-49 offline-access policy (default auto cap is 5 MiB).
    ///
    /// `Manual` uses `auto_download_under_bytes = 0` and relies on pins only;
    /// callers must not treat size-0 as an automatic download under Manual.
    pub fn to_fetch_policy(&self, pin_ids: BTreeSet<String>) -> FetchPolicy {
        let auto_download_under_bytes = match self {
            Self::Manual => 0,
            Self::SizeCap { max_auto_bytes } => *max_auto_bytes,
            Self::Unlimited => u64::MAX,
        };
        FetchPolicy {
            auto_download_under_bytes,
            pin_ids,
        }
    }

    /// Default size-cap policy matching sprint 49 (`5 MiB`).
    pub fn default_size_cap() -> Self {
        Self::SizeCap {
            max_auto_bytes: DEFAULT_AUTO_DOWNLOAD_UNDER_BYTES,
        }
    }
}

/// True when the address is on a local / private network.
pub fn is_local_network_addr(addr: IpAddr) -> bool {
    match addr {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.octets()[0] == 169 && v4.octets()[1] == 254
        }
        IpAddr::V6(v6) => {
            v6.is_loopback() || v6.is_unique_local() || (v6.segments()[0] & 0xffc0) == 0xfe80
        }
    }
}

/// Filters owner-device announcements down to peers this reach mode may sync with.
///
/// Dewey: `ENG.SYN.210.403.COR`.
pub fn peers_for_sync_reach(
    announcements: &[OwnerAnnouncement],
    owner_pubkey: &str,
    seeker_device_id: &str,
    reach: SyncReach,
) -> Vec<FoundOwnerDevice> {
    announcements
        .iter()
        .filter(|announcement| {
            announcement.owner_pubkey == owner_pubkey
                && announcement.device_id != seeker_device_id
                && announcement.local_network.port() != 0
        })
        .filter(|announcement| match reach {
            SyncReach::Open => {
                announcement.local_network.port() != 0 || announcement.direct_path.port() != 0
            }
            SyncReach::LocalOnly => is_local_network_addr(announcement.local_network.ip()),
        })
        .map(|announcement| {
            let via_local = is_local_network_addr(announcement.local_network.ip());
            let via_direct = match reach {
                SyncReach::LocalOnly => false,
                SyncReach::Open => announcement.direct_path.port() != 0,
            };
            FoundOwnerDevice {
                device_id: announcement.device_id.clone(),
                via_local_network: via_local,
                via_direct_path: via_direct,
                relay_used: false,
                local_dial: iroh::NodeAddr::from_parts(
                    announcement.node_id,
                    None,
                    vec![announcement.local_network],
                ),
                direct_dial: iroh::NodeAddr::from_parts(
                    announcement.node_id,
                    None,
                    if matches!(reach, SyncReach::LocalOnly) {
                        vec![announcement.local_network]
                    } else {
                        vec![announcement.direct_path]
                    },
                ),
            }
        })
        .collect()
}

/// Decides whether a missing file should be fetched under the active policy.
pub fn should_fetch_file(policy: FileFetchPolicy, byte_len: u64) -> bool {
    policy.allows_automatic(byte_len)
}

/// Rejects a remote peer when local-only mode is on and the peer is off-LAN.
pub fn assert_peer_allowed(reach: SyncReach, peer_ip: IpAddr) -> Result<(), SyncError> {
    match reach {
        SyncReach::Open => Ok(()),
        SyncReach::LocalOnly if is_local_network_addr(peer_ip) => Ok(()),
        SyncReach::LocalOnly => Err(SyncError::IrohTransport(
            "local-only mode refuses peers outside the local network".to_string(),
        )),
    }
}
