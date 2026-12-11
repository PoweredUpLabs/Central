//! Read-only voice pipeline status for local dashboard consumers (`GET /v1/voice/status`).

use crate::voice::core::stt::SttBackend as WhisperAccel;
use serde_json::{json, Value};

use crate::voice::server::config::{ServerConfig, SttEngineChoice, VoiceProvider};
use crate::voice::server::protocol::Dialect;
use crate::voice::server::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentHealth {
    Ok,
    Degraded,
    Error,
}

impl ComponentHealth {
    fn as_str(self) -> &'static str {
        match self {
            ComponentHealth::Ok => "ok",
            ComponentHealth::Degraded => "degraded",
            ComponentHealth::Error => "error",
        }
    }
}

fn component(id: &str, name: &str, health: ComponentHealth, code: &str, detail: &str) -> Value {
    json!({
        "id": id,
        "name": name,
        "state": health.as_str(),
        "error_code": code,
        "detail": detail,
    })
}

/// Build the JSON payload echoed by [`super::voice_status`].
pub fn status_json(state: &AppState) -> Value {
    let config = &state.config;
    let components = vec![
        vad_component(config),
        stt_component(config, &state.engines),
        tts_component(config),
        llm_component(config),
        websocket_component(config),
    ];
    json!({
        "bind_addr": config.bind_addr,
        "provider": provider_label(config.provider),
        "dialect": dialect_label(config.dialect),
        "edge_voice": config.edge_voice,
        "stt_engine": config.stt_engine.env_value(),
        "whisper_accel": state
            .engines
            .stt
            .whisper_active_backend()
            .unwrap_or_else(WhisperAccel::compiled)
            .dewey_code(),
        "components": components,
        "connection": connection_section(config, &state.runtime),
    })
}

fn dialect_label(dialect: Dialect) -> &'static str {
    match dialect {
        Dialect::Ga => "ga",
        Dialect::Beta => "beta",
    }
}

fn provider_label(provider: VoiceProvider) -> &'static str {
    match provider {
        VoiceProvider::Local => "local",
        VoiceProvider::Grok => "grok",
        VoiceProvider::GrokThenLocal => "grok-then-local",
    }
}

fn parse_port(bind_addr: &str) -> Value {
    bind_addr
        .rsplit_once(':')
        .and_then(|(_, port)| port.parse::<u16>().ok())
        .map(|p| json!(p))
        .unwrap_or(json!("unknown"))
}

fn http_host(bind_addr: &str) -> String {
    bind_addr
        .rsplit_once(':')
        .map(|(host, port)| format!("http://{host}:{port}"))
        .unwrap_or_else(|| format!("http://{bind_addr}"))
}

fn connection_section(
    config: &ServerConfig,
    runtime: &crate::voice::server::registry::RuntimeTelemetry,
) -> Value {
    let bind = &config.bind_addr;
    let http_base = http_host(bind);
    let bearer_configured = config.api_key.is_some();
    let clients = runtime.clients_json();
    let last_error = runtime.last_error();
    let grok_upstream = config
        .grok
        .as_ref()
        .map(|g| format!("wss://api.x.ai/v1/realtime?model={}", g.model))
        .unwrap_or_else(|| "unknown".to_string());

    json!({
        "where": {
            "bind_addr": bind,
            "healthz_url": format!("{http_base}/healthz"),
            "status_url": format!("{http_base}/v1/voice/status"),
            "realtime_ws_url": format!("ws://{bind}/v1/realtime"),
            "llm_base_url": if config.llm.base_url.is_empty() { "unknown" } else { config.llm.base_url.as_str() },
            "grok_upstream_url": grok_upstream,
        },
        "how": {
            "realtime_protocol": "ws",
            "realtime_tls": false,
            "grok_upstream_protocol": if config.provider.uses_grok() { "wss" } else { "unknown" },
            "port": parse_port(bind),
            "dialect_env": dialect_label(config.dialect),
            "voice_event_dialect": dialect_label(config.dialect),
            "bearer_auth_configured": bearer_configured,
            "bearer_auth_required": bearer_configured,
        },
        "who": {
            "active_connections": runtime.active_count(),
            "clients": if clients.is_empty() { json!([]) } else { json!(clients) },
        },
        "network": {
            "peer_addr_source": "axum ConnectInfo on /v1/realtime upgrade",
            "note": "Each client entry includes peer_addr when the OS exposes it; otherwise unknown",
        },
        "integrations": {
            "hermes_talk": {
                "talk_provider": "unknown",
                "talk_local_url": "unknown",
                "talk_local_api_key_configured": "unknown",
                "voice_server_matches_default": format!("ws://{bind}/v1/realtime"),
                "note": "TALK_PROVIDER and TALK_LOCAL_URL are read by external hermes-talk, not voice-server; compare client env manually",
            },
            "hermes_mcp_server": {
                "status": "unknown",
                "endpoint": "unknown",
                "note": "No in-repo Hermes MCP server runtime hook wired to voice-server",
            },
            "plugin_agent": {
                "status": "unknown",
                "note": "Central agent/MCP surfaces are separate from the Realtime voice process",
            },
            "last_runtime_error": if last_error == "unknown" { json!("unknown") } else { json!(last_error) },
        },
    })
}

fn vad_component(_config: &ServerConfig) -> Value {
    component(
        "vad",
        "Voice activity (energy VAD)",
        ComponentHealth::Ok,
        "",
        "Energy VAD active (Silero deferred)",
    )
}

fn stt_component(config: &ServerConfig, engines: &crate::voice::server::Engines) -> Value {
    let probe = engines.stt.transcribe(&[]);
    match config.stt_engine {
        SttEngineChoice::SuperWhisper => match &config.whisper_model {
            None => component(
                "stt",
                "Speech-to-text",
                ComponentHealth::Error,
                "WHISPER_MODEL_PATH_UNSET",
                "Super Whisper selected; set WHISPER_MODEL_PATH and rebuild with --features whisper",
            ),
            Some(path) => match probe {
                Ok(_) => component(
                    "stt",
                    "Speech-to-text",
                    ComponentHealth::Ok,
                    "",
                    &format!("Super Whisper (whisper-rs) · model: {}", path.display()),
                ),
                Err(e) => {
                    let code = if format!("{e}").contains("not compiled") {
                        "WHISPER_FEATURE_DISABLED"
                    } else {
                        "WHISPER_LOAD_FAILED"
                    };
                    component(
                        "stt",
                        "Speech-to-text",
                        ComponentHealth::Error,
                        code,
                        &e.to_string(),
                    )
                }
            },
        },
        SttEngineChoice::FasterWhisper => component(
            "stt",
            "Speech-to-text",
            ComponentHealth::Error,
            "FASTER_WHISPER_STUB",
            "STT_BACKEND=faster-whisper: adapter not wired; use super-whisper or external faster-whisper CLI",
        ),
        SttEngineChoice::Piper => component(
            "stt",
            "Speech-to-text",
            ComponentHealth::Error,
            "PIPER_TTS_ONLY",
            "Piper is configured for offline TTS only; choose Super Whisper or Faster Whisper for STT",
        ),
    }
}

fn tts_component(config: &ServerConfig) -> Value {
    let piper = config
        .piper_model
        .as_ref()
        .map(|p| format!(" · Piper fallback: {}", p.display()))
        .unwrap_or_default();
    component(
        "tts",
        "Text-to-speech",
        ComponentHealth::Ok,
        "",
        &format!("Edge TTS voice: {}{}", config.edge_voice, piper),
    )
}

fn llm_component(config: &ServerConfig) -> Value {
    let detail = format!("{} · model {}", config.llm.base_url, config.llm.model);
    let health = if config.llm.base_url.is_empty() {
        ComponentHealth::Error
    } else if config.llm.base_url.contains("127.0.0.1") || config.llm.base_url.contains("localhost")
    {
        ComponentHealth::Degraded
    } else {
        ComponentHealth::Ok
    };
    let code = match health {
        ComponentHealth::Error => "LLM_BASE_URL_MISSING",
        ComponentHealth::Degraded => "LLM_LOCAL_UNVERIFIED",
        ComponentHealth::Ok => "",
    };
    component("llm", "LLM bridge", health, code, &detail)
}

fn websocket_component(config: &ServerConfig) -> Value {
    component(
        "websocket",
        "Realtime WebSocket",
        ComponentHealth::Ok,
        "",
        &format!("ws://{}/v1/realtime", config.bind_addr),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::server::config::ServerConfig;

    #[test]
    fn status_lists_five_components_and_connection() {
        let state = AppState::from_config(ServerConfig::default());
        let json = status_json(&state);
        let comps = json["components"].as_array().unwrap();
        assert_eq!(comps.len(), 5);
        assert!(json.get("connection").is_some());
        assert_eq!(json["connection"]["how"]["realtime_protocol"], "ws");
    }
}
