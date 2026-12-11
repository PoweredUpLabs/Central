//! Embedded Central Talk: in-process `voice-server` on the default loopback bind.

use std::net::SocketAddr;
use std::sync::{Arc, OnceLock, RwLock};

use crate::voice::server::config::ServerConfig;
use crate::voice::server::{serve, AppState};
use tokio::task::JoinHandle;

struct EmbeddedVoice {
    addr: SocketAddr,
    state: Arc<AppState>,
    abort: tokio::task::AbortHandle,
}

static EMBEDDED: OnceLock<RwLock<Option<EmbeddedVoice>>> = OnceLock::new();

fn embedded_slot() -> &'static RwLock<Option<EmbeddedVoice>> {
    EMBEDDED.get_or_init(|| RwLock::new(None))
}

/// When `CENTRAL_VOICE_EMBEDDED=1`, start `voice-server` inside this process.
pub fn embedded_enabled() -> bool {
    std::env::var("CENTRAL_VOICE_EMBEDDED")
        .ok()
        .is_some_and(|v| matches!(v.trim(), "1" | "true" | "yes"))
}

/// In-process `AppState` when embedded mode is active.
pub fn embedded_app_state() -> Option<Arc<AppState>> {
    embedded_slot()
        .read()
        .ok()
        .and_then(|guard| guard.as_ref().map(|e| e.state.clone()))
}

/// Loopback address for HTTP status polling when embedded.
pub fn embedded_listen_addr() -> Option<SocketAddr> {
    embedded_slot()
        .read()
        .ok()
        .and_then(|guard| guard.as_ref().map(|e| e.addr))
}

/// Spawn the Realtime WebSocket server (default `127.0.0.1:8765`).
pub async fn spawn_embedded_voice_server() -> Result<(SocketAddr, JoinHandle<()>), String> {
    let config = ServerConfig::from_env().map_err(|e| e.to_string())?;
    let bind = config.bind_addr.clone();
    let state = Arc::new(AppState::from_config(config));
    let listener = tokio::net::TcpListener::bind(&bind)
        .await
        .map_err(|e| format!("bind {bind}: {e}"))?;
    let addr = listener.local_addr().map_err(|e| e.to_string())?;
    let serve_state = (*state).clone();
    let handle = tokio::spawn(async move {
        if let Err(e) = serve(listener, serve_state).await {
            tracing::error!(error = %e, "embedded voice-server stopped");
        }
    });
    if let Ok(mut guard) = embedded_slot().write() {
        if let Some(old) = guard.take() {
            old.abort.abort();
        }
        *guard = Some(EmbeddedVoice {
            addr,
            state: state.clone(),
            abort: handle.abort_handle(),
        });
    }
    tracing::info!(%addr, "embedded voice-server listening (CENTRAL_VOICE_EMBEDDED)");
    Ok((addr, handle))
}

/// Restart embedded server after settings save; no-op when not embedded.
pub fn restart_embedded_voice_if_enabled() -> bool {
    if !embedded_enabled() {
        return false;
    }
    if let Ok(mut guard) = embedded_slot().write() {
        if let Some(old) = guard.take() {
            old.abort.abort();
        }
    }
    tokio::spawn(async {
        match spawn_embedded_voice_server().await {
            Ok((addr, _)) => tracing::info!(%addr, "embedded voice-server restarted"),
            Err(err) => tracing::error!(error = %err, "embedded voice restart failed"),
        }
    });
    true
}

/// Optional hook for `main` when embedded mode is enabled.
pub fn spawn_embedded_voice_if_enabled() {
    if !embedded_enabled() {
        return;
    }
    tokio::spawn(async {
        match spawn_embedded_voice_server().await {
            Ok((addr, _)) => tracing::info!(%addr, "Central Talk embedded voice ready"),
            Err(err) => tracing::error!(error = %err, "embedded voice-server failed"),
        }
    });
}
