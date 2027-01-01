//! Node configuration: TOML file plus `CENTRAL_NODE_*` / legacy env overrides.

use std::net::SocketAddr;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{NodeConfig, NodeError};

const DEFAULT_QUOTA_BYTES: u64 = 10 * 1024 * 1024 * 1024; // 10 GiB

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ConfigFile {
    pub data_dir: Option<PathBuf>,
    pub listen: Option<String>,
    pub public_addrs: Option<Vec<String>>,
    pub default_quota_bytes: Option<u64>,
}

impl NodeConfig {
    /// Load from an optional TOML path, then apply environment overrides.
    ///
    /// Legacy: `CENTRAL_BIND_ADDR`, `CENTRAL_CAS_DIR` remain supported.
    pub fn load(toml_path: Option<&std::path::Path>) -> Result<Self, NodeError> {
        let mut file = ConfigFile::default();
        if let Some(path) = toml_path {
            let raw = std::fs::read_to_string(path)
                .map_err(|e| NodeError::Config(format!("read {}: {e}", path.display())))?;
            file = toml::from_str(&raw)
                .map_err(|e| NodeError::Config(format!("parse {}: {e}", path.display())))?;
        }

        let data_dir = std::env::var("CENTRAL_NODE_DATA_DIR")
            .ok()
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var("CENTRAL_CAS_DIR").ok().map(|cas| {
                    // Legacy CAS dir: use parent as data dir when it ends with /cas.
                    let p = PathBuf::from(cas);
                    p.parent()
                        .filter(|_| p.file_name().and_then(|n| n.to_str()) == Some("cas"))
                        .map(|parent| parent.to_path_buf())
                        .unwrap_or(p)
                })
            })
            .or(file.data_dir)
            .unwrap_or_else(|| PathBuf::from("./data"));

        let listen_str = std::env::var("CENTRAL_NODE_LISTEN")
            .ok()
            .or_else(|| std::env::var("CENTRAL_BIND_ADDR").ok())
            .or(file.listen)
            .unwrap_or_else(|| {
                // Dev and test builds (CENTRAL_BIND_LOOPBACK) stay on localhost.
                if db_sync::loopback_only() {
                    "127.0.0.1:8080".to_string()
                } else {
                    "0.0.0.0:8080".to_string()
                }
            });
        let listen: SocketAddr = listen_str
            .parse()
            .map_err(|e| NodeError::Config(format!("listen addr '{listen_str}': {e}")))?;

        let public_addrs = std::env::var("CENTRAL_NODE_PUBLIC_ADDRS")
            .ok()
            .map(|s| {
                s.split(',')
                    .map(str::trim)
                    .filter(|p| !p.is_empty())
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .or(file.public_addrs)
            .unwrap_or_default();

        let default_quota_bytes = std::env::var("CENTRAL_NODE_QUOTA_BYTES")
            .ok()
            .and_then(|s| s.parse().ok())
            .or(file.default_quota_bytes)
            .unwrap_or(DEFAULT_QUOTA_BYTES);

        Ok(Self {
            data_dir,
            listen,
            public_addrs,
            default_quota_bytes,
        })
    }
}
