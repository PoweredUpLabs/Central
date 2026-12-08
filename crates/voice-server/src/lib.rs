//! Thin axum WebSocket server for `poweredup-voice`.
//!
//! - Dewey: `VC.LX.AG.010.001` — `/v1/realtime` WebSocket server ([`connection`], [`protocol`])
//! - Dewey: `VC.LX.AG.010.002` — hermes-talk binding, `TALK_PROVIDER=local` ([`config`])

use std::sync::Arc;

use axum::extract::{State, WebSocketUpgrade};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use voice_core::llm::client::{ChatBackend, LlmClient};
use voice_core::stt::{SpeechToText, SttError, WhisperConfig, WhisperStt};
use voice_core::tts::edge::EdgeTtsEngine;
use voice_core::tts::piper::PiperTtsEngine;
use voice_core::tts::{FallbackTts, TtsEngine};

pub mod config;
pub mod connection;
pub mod grok;
pub mod protocol;

use config::ServerConfig;

/// The pipeline backends. Tests substitute fakes.
#[derive(Clone)]
pub struct Engines {
    pub llm: Arc<dyn ChatBackend>,
    pub tts: Arc<dyn TtsEngine>,
    pub stt: Arc<dyn SpeechToText>,
}

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<ServerConfig>,
    pub engines: Engines,
}

/// STT placeholder when Whisper is not compiled in or has no model.
struct UnavailableStt(String);

impl SpeechToText for UnavailableStt {
    fn transcribe(&self, _pcm_16k: &[f32]) -> Result<String, SttError> {
        Err(SttError::Transcribe(self.0.clone()))
    }
}

impl Engines {
    /// Real backends: HTTP LLM, Edge TTS with optional Piper fallback, Whisper.
    pub fn from_config(config: &ServerConfig) -> Self {
        let llm: Arc<dyn ChatBackend> = Arc::new(LlmClient::new(config.llm.clone()));

        let edge: Arc<dyn TtsEngine> = Arc::new(EdgeTtsEngine::new(config.edge_voice.clone()));
        let piper = config.piper_model.as_ref().map(|model| {
            Arc::new(PiperTtsEngine::new(
                config.piper_bin.clone(),
                model.clone(),
                config.piper_config.clone(),
            )) as Arc<dyn TtsEngine>
        });
        let tts: Arc<dyn TtsEngine> = Arc::new(FallbackTts::new(edge, piper));

        let stt: Arc<dyn SpeechToText> = match &config.whisper_model {
            None => Arc::new(UnavailableStt(
                "WHISPER_MODEL_PATH is not set; audio turns cannot be transcribed".into(),
            )),
            Some(path) => {
                let mut whisper = WhisperConfig::new(path);
                whisper.language = config.whisper_language.clone();
                match WhisperStt::new(whisper) {
                    Ok(stt) => Arc::new(stt),
                    Err(e) => {
                        tracing::error!(error = %e, "whisper STT unavailable");
                        Arc::new(UnavailableStt(e.to_string()))
                    }
                }
            }
        };
        Self { llm, tts, stt }
    }
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/v1/realtime", get(realtime_upgrade))
        .route("/healthz", get(|| async { "ok" }))
        .with_state(state)
}

/// Dewey: `VC.LX.AG.010.001` — upgrade to the Realtime WebSocket.
async fn realtime_upgrade(
    State(state): State<AppState>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    if let Some(expected) = &state.config.api_key {
        let presented = headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "));
        if presented != Some(expected.as_str()) {
            return (StatusCode::UNAUTHORIZED, "invalid or missing bearer token").into_response();
        }
    }
    ws.on_upgrade(move |socket| async move {
        if state.config.provider.uses_grok() {
            grok::handle_socket(socket, state).await;
        } else {
            connection::handle_socket(socket, state).await;
        }
    })
}
