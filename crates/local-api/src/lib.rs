//! Loopback HTTP API and in-process MCP for Central.
//!
//! All vault reads and writes go through [`db_core::VaultManager`] query and
//! mutation helpers with a [`db_core::QueryCapability`] derived from the API key.
//! Never open SQLite from this crate.

pub mod auth;
pub mod mcp;
pub mod routes;

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};

use axum::Router;
use db_core::VaultManager;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

pub use auth::{AuthState, PairingChallenge};
pub use mcp::{McpService, MCP_TOOL_NAMES};
pub use routes::AppState;

/// Default loopback bind from decision D13.
pub const DEFAULT_BIND: SocketAddr =
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 31009);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalApiConfig {
    pub bind: SocketAddr,
    pub enabled: bool,
}

impl Default for LocalApiConfig {
    fn default() -> Self {
        Self {
            bind: DEFAULT_BIND,
            enabled: false,
        }
    }
}

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("{0}")]
    Message(String),
    #[error("local API bind must be loopback; refused {0}")]
    NonLoopback(SocketAddr),
    #[error("local API is disabled")]
    Disabled,
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// Running loopback HTTP server plus shared pairing challenge.
pub struct LocalApiServer {
    pub local_addr: SocketAddr,
    pub auth: AuthState,
    pub cfg: LocalApiConfig,
    shutdown: Option<oneshot::Sender<()>>,
    join: Option<JoinHandle<()>>,
}

impl std::fmt::Debug for LocalApiServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LocalApiServer")
            .field("local_addr", &self.local_addr)
            .field("cfg", &self.cfg)
            .field("running", &self.join.is_some())
            .finish()
    }
}

impl LocalApiServer {
    /// Start the Axum listener. Refuses non-loopback binds (`ENG.SRV.050.201.SVR`).
    pub async fn start(
        vault: Arc<Mutex<VaultManager>>,
        cfg: LocalApiConfig,
    ) -> Result<Self, ApiError> {
        if !cfg.enabled {
            return Err(ApiError::Disabled);
        }
        if !cfg.bind.ip().is_loopback() {
            return Err(ApiError::NonLoopback(cfg.bind));
        }

        let auth = AuthState::new();
        let state = AppState {
            vault: vault.clone(),
            auth: auth.clone(),
        };
        let app = routes::router(state);

        let listener = tokio::net::TcpListener::bind(cfg.bind).await?;
        let local_addr = listener.local_addr()?;
        let (tx, rx) = oneshot::channel::<()>();
        let join = tokio::spawn(async move {
            let server = axum::serve(listener, app).with_graceful_shutdown(async {
                let _ = rx.await;
            });
            if let Err(err) = server.await {
                tracing::warn!("local API server stopped: {err}");
            }
        });

        Ok(Self {
            local_addr,
            auth,
            cfg,
            shutdown: Some(tx),
            join: Some(join),
        })
    }

    /// MCP service sharing the same vault process and configuration story.
    pub fn mcp_stdio(vault: Arc<Mutex<VaultManager>>) -> McpService {
        McpService::new(vault)
    }

    pub fn challenge(&self) -> String {
        self.auth.current_challenge()
    }

    pub async fn stop(mut self) {
        if let Some(tx) = self.shutdown.take() {
            let _ = tx.send(());
        }
        if let Some(join) = self.join.take() {
            let _ = join.await;
        }
    }
}

/// Build a test router without binding a socket.
pub fn test_router(vault: Arc<Mutex<VaultManager>>, auth: AuthState) -> Router {
    routes::router(AppState { vault, auth })
}
