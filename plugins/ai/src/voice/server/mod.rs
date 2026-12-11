//! Thin axum WebSocket server for `poweredup-voice`.
//!
//! - Dewey: `VC.LX.AG.010.001` — `/v1/realtime` WebSocket server ([`connection`], [`protocol`])
//! - Dewey: `VC.LX.AG.010.002` — hermes-talk binding, `TALK_PROVIDER=local` ([`config`])

use std::net::SocketAddr;
use std::sync::Arc;

use crate::voice::core::llm::client::{ChatBackend, LlmClient};
use crate::voice::core::stt::{SpeechToText, SttError, WhisperConfig, WhisperStt};
use crate::voice::core::stt_openai::OpenAiStt;
use crate::voice::core::tts::edge::EdgeTtsEngine;
use crate::voice::core::tts::piper::PiperTtsEngine;
use crate::voice::core::tts::{build_voice_tts, TtsEngine};
use axum08::extract::{ConnectInfo, State, WebSocketUpgrade};
use axum08::http::{header, HeaderMap, StatusCode};
use axum08::response::{IntoResponse, Response};
use axum08::routing::get;
use axum08::Json;
use axum08::Router;
use serde_json::Value;

pub mod config;
pub mod connection;
pub mod grok;
pub mod protocol;
pub mod registry;
pub mod status;

use config::{ServerConfig, SttEngineChoice};
use registry::RuntimeTelemetry;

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
    pub runtime: RuntimeTelemetry,
}

impl AppState {
    pub fn from_config(config: ServerConfig) -> Self {
        let engines = Engines::from_config(&config);
        Self {
            config: Arc::new(config),
            engines,
            runtime: RuntimeTelemetry::default(),
        }
    }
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
        let tts: Arc<dyn TtsEngine> = build_voice_tts(edge, piper, config.openai_tts_config());

        let stt: Arc<dyn SpeechToText> = if let Some(stt_cfg) = config.openai_stt_config() {
            Arc::new(OpenAiStt::new(stt_cfg))
        } else {
            match config.stt_engine {
            SttEngineChoice::FasterWhisper => Arc::new(UnavailableStt(
                "STT_BACKEND=faster-whisper: faster-whisper adapter is not wired in this build; \
                 set STT_BACKEND=super-whisper or run an external faster-whisper service"
                    .into(),
            )),
            SttEngineChoice::Piper => Arc::new(UnavailableStt(
                "STT_BACKEND=piper: Piper is offline TTS only (VC.LX.SP.003.003); \
                 choose Super Whisper or Faster Whisper for speech-to-text"
                    .into(),
            )),
            SttEngineChoice::SuperWhisper => match &config.whisper_model {
                None => Arc::new(UnavailableStt(
                    "WHISPER_MODEL_PATH is not set; audio turns cannot be transcribed".into(),
                )),
                Some(path) => {
                    let mut whisper = WhisperConfig::new(path);
                    whisper.language = config.whisper_language.clone();
                    whisper.use_gpu = config.whisper_use_gpu;
                    whisper.gpu_backend_check = config.whisper_gpu_backend;
                    whisper.gpu_device = config.whisper_gpu_device;
                    match WhisperStt::new(whisper) {
                        Ok(stt) => Arc::new(stt),
                        Err(e) => {
                            tracing::error!(error = %e, "whisper STT unavailable");
                            Arc::new(UnavailableStt(e.to_string()))
                        }
                    }
                }
            },
        }
        };
        Self { llm, tts, stt }
    }
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/v1/realtime", get(realtime_upgrade))
        .route("/v1/voice/status", get(voice_status))
        .route("/healthz", get(|| async { "ok" }))
        .with_state(state)
}

/// Serve with loopback-aware routing (`ConnectInfo` for `/v1/voice/status`).
pub async fn serve(
    listener: tokio::net::TcpListener,
    state: AppState,
) -> Result<(), std::io::Error> {
    axum08::serve(
        listener,
        router(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
}

async fn voice_status(
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    State(state): State<AppState>,
) -> Response {
    if !peer.ip().is_loopback() {
        return (StatusCode::FORBIDDEN, Json(json_local_only())).into_response();
    }
    Json(status::status_json(&state)).into_response()
}

fn json_local_only() -> Value {
    serde_json::json!({
        "error": "forbidden",
        "detail": "/v1/voice/status is loopback-only",
    })
}

/// Dewey: `VC.LX.AG.010.001` — upgrade to the Realtime WebSocket.
async fn realtime_upgrade(
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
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
            state
                .runtime
                .record_error("realtime_upgrade: invalid or missing bearer token");
            return (StatusCode::UNAUTHORIZED, "invalid or missing bearer token").into_response();
        }
    }
    ws.on_upgrade(move |socket| async move {
        if state.config.provider.uses_grok() {
            grok::handle_socket(socket, state, Some(peer)).await;
        } else {
            connection::handle_socket(socket, state, Some(peer)).await;
        }
    })
}
