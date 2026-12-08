//! Thin axum WebSocket server for `poweredup-voice`.
//!
//! - Dewey: `VC.LX.AG.010.001` — `/v1/realtime` WebSocket server
//! - Dewey: `VC.LX.AG.010.002` — hermes-talk binding (`TALK_PROVIDER=local`)
//!
//! Scaffolding only. The upgrade path is wired; the Realtime protocol is not.

use axum::extract::ws::{WebSocket, WebSocketUpgrade};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;
use tracing::info;

// Declared so the pinned crates stay in the graph; protocol is not wired yet.
use base64 as _;
use futures_util as _;
use serde as _;
use serde_json as _;
use tokio_tungstenite as _;
use voice_core as _;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let bind = std::env::var("VOICE_BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8787".to_string());
    let app = Router::new().route("/v1/realtime", get(realtime_upgrade));

    info!(%bind, "voice-server stub listening (hermes-talk TALK_PROVIDER=local)");
    let listener = tokio::net::TcpListener::bind(&bind)
        .await
        .expect("bind voice-server");
    axum::serve(listener, app)
        .await
        .expect("serve voice-server");
}

/// Dewey: `VC.LX.AG.010.001` — upgrade to the Realtime WebSocket.
async fn realtime_upgrade(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_realtime)
}

/// Dewey: `VC.LX.AG.010.002` — per-connection handler for hermes-talk.
async fn handle_realtime(_socket: WebSocket) {
    todo!("OpenAI-Realtime-compatible session for hermes-talk TALK_PROVIDER=local")
}
