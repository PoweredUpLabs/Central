//! Embedded Central Talk: in-process `voice-server` on the default loopback bind.

use std::net::SocketAddr;
use std::sync::Arc;

use tokio::task::JoinHandle;
use voice_server::config::ServerConfig;
use voice_server::{router, AppState, Engines};

/// When `CENTRAL_VOICE_EMBEDDED=1`, start `voice-server` inside this process.
pub fn embedded_enabled() -> bool {
    std::env::var("CENTRAL_VOICE_EMBEDDED")
        .ok()
        .is_some_and(|v| matches!(v.trim(), "1" | "true" | "yes"))
}

/// Spawn the Realtime WebSocket server (default `127.0.0.1:8765`).
pub async fn spawn_embedded_voice_server() -> Result<(SocketAddr, JoinHandle<()>), String> {
    let config = ServerConfig::from_env().map_err(|e| e.to_string())?;
    let bind = config.bind_addr.clone();
    let engines = Engines::from_config(&config);
    let state = AppState {
        config: Arc::new(config),
        engines,
    };
    let listener = tokio::net::TcpListener::bind(&bind)
        .await
        .map_err(|e| format!("bind {bind}: {e}"))?;
    let addr = listener.local_addr().map_err(|e| e.to_string())?;
    let handle = tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, router(state)).await {
            tracing::error!(error = %e, "embedded voice-server stopped");
        }
    });
    tracing::info!(%addr, "embedded voice-server listening (CENTRAL_VOICE_EMBEDDED)");
    Ok((addr, handle))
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
