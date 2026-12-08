//! `voice-server` binary: OpenAI-Realtime-compatible `/v1/realtime` for
//! hermes-talk (`TALK_PROVIDER=local`). Dewey `VC.LX.AG.010.001` / `.002`.

use std::sync::Arc;

use tracing_subscriber::EnvFilter;
use voice_core::stt::SttBackend;
use voice_server::config::ServerConfig;
use voice_server::{router, AppState, Engines};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = match ServerConfig::from_env() {
        Ok(config) => config,
        Err(e) => {
            eprintln!("voice-server: {e}");
            std::process::exit(2);
        }
    };
    let engines = Engines::from_config(&config);
    let bind = config.bind_addr.clone();
    tracing::info!(
        %bind,
        llm = %config.llm.base_url,
        stt = SttBackend::compiled().dewey_code(),
        whisper_model = ?config.whisper_model,
        edge_voice = %config.edge_voice,
        piper_fallback = config.piper_model.is_some(),
        "voice-server listening on ws://{bind}/v1/realtime"
    );
    let state = AppState {
        config: Arc::new(config),
        engines,
    };
    let listener = match tokio::net::TcpListener::bind(&bind).await {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("voice-server: cannot bind {bind}: {e}");
            std::process::exit(1);
        }
    };
    if let Err(e) = axum::serve(listener, router(state)).await {
        eprintln!("voice-server: {e}");
        std::process::exit(1);
    }
}
