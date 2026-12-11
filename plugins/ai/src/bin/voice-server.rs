//! `voice-server` binary: OpenAI-Realtime-compatible `/v1/realtime` for
//! hermes-talk (`TALK_PROVIDER=local`). Dewey `VC.LX.AG.010.001` / `.002`.

use central_plugin_ai::voice::core::stt::SttBackend;
use central_plugin_ai::voice::server::config::ServerConfig;
use central_plugin_ai::voice::server::{serve, AppState};
use tracing_subscriber::EnvFilter;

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
    let state = AppState::from_config(config);
    let listener = match tokio::net::TcpListener::bind(&bind).await {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("voice-server: cannot bind {bind}: {e}");
            std::process::exit(1);
        }
    };
    if let Err(e) = serve(listener, state).await {
        eprintln!("voice-server: {e}");
        std::process::exit(1);
    }
}
