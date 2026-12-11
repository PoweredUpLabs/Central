//! xAI Grok Voice upstream (`wss://api.x.ai/v1/realtime`) relay and event
//! translation (OpenAI GA ↔ Grok). Dewey support for remote provider seam.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use axum08::extract::ws::{Message as ClientMessage, WebSocket};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio_tungstenite::{
    connect_async, tungstenite::client::IntoClientRequest, tungstenite::http::HeaderValue,
    tungstenite::Message as UpstreamMessage,
};
use tracing::warn;

use crate::voice::server::config::GrokConfig;
use crate::voice::server::protocol::Dialect;
use crate::voice::server::AppState;

/// Map a handful of OpenAI voice names to Grok defaults.
fn map_voice(voice: Option<&str>) -> String {
    match voice.unwrap_or("eve") {
        "alloy" | "ash" | "marin" | "cedar" | "en-GB-SoniaNeural" => "eve".into(),
        "" => "eve".into(),
        other => other.to_string(),
    }
}

/// Client → upstream: apply Grok deltas from `docs/grok-voice-api.md`.
pub fn translate_client(mut value: Value) -> Option<Value> {
    let Some(obj) = value.as_object_mut() else {
        return Some(value);
    };
    let kind = obj.get("type").and_then(Value::as_str)?;
    if kind != "session.update" {
        return Some(value);
    }
    let session = obj.get_mut("session").and_then(Value::as_object_mut)?;
    session.remove("type");
    let mut nested_turn = None;
    if let Some(audio) = session.get_mut("audio").and_then(Value::as_object_mut) {
        if let Some(input) = audio.get_mut("input").and_then(Value::as_object_mut) {
            nested_turn = input.remove("turn_detection");
        }
        if let Some(output) = audio.get_mut("output").and_then(Value::as_object_mut) {
            if let Some(voice) = output.get("voice").and_then(Value::as_str) {
                output.insert("voice".into(), json!(map_voice(Some(voice))));
            }
        }
    }
    if let Some(turn) = nested_turn.or_else(|| session.remove("turn_detection")) {
        let normalized = if turn
            .as_object()
            .is_some_and(|t| t.get("type").and_then(Value::as_str) == Some("semantic_vad"))
        {
            json!({"type": "server_vad"})
        } else {
            turn
        };
        session.insert("turn_detection".into(), normalized);
    }
    let mapped_voice = map_voice(session.get("voice").and_then(Value::as_str).or_else(|| {
        session
            .get("audio")
            .and_then(|a| a.get("output"))
            .and_then(|o| o.get("voice"))
            .and_then(Value::as_str)
    }));
    session.insert("voice".into(), json!(mapped_voice));
    let audio = session
        .entry("audio")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .expect("audio");
    let output = audio
        .entry("output")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .expect("audio.output");
    output.insert("voice".into(), json!(mapped_voice));
    Some(value)
}

/// Upstream → client: re-insert GA session fields hermes-talk expects.
pub fn translate_server(mut value: Value, dialect: Dialect) -> Vec<Value> {
    let Some(kind) = value
        .get("type")
        .and_then(Value::as_str)
        .map(str::to_string)
    else {
        return vec![value];
    };
    if kind == "session.created" || kind == "session.updated" {
        if let Some(session) = value.get_mut("session").and_then(Value::as_object_mut) {
            if dialect == Dialect::Ga {
                session
                    .entry("type".to_string())
                    .or_insert(json!("realtime"));
            }
            if let Some(turn) = session.remove("turn_detection") {
                let audio = session
                    .entry("audio")
                    .or_insert_with(|| json!({}))
                    .as_object_mut()
                    .expect("audio object");
                let input = audio
                    .entry("input")
                    .or_insert_with(|| json!({}))
                    .as_object_mut()
                    .expect("audio.input");
                input.insert("turn_detection".into(), turn);
            }
        }
    }
    if kind == "response.output_text.delta" && dialect == Dialect::Ga {
        let mut copy = value.clone();
        if let Some(obj) = copy.as_object_mut() {
            obj.insert(
                "type".into(),
                json!("response.output_audio_transcript.delta"),
            );
        }
        return vec![value, copy];
    }
    vec![value]
}

fn grok_url(config: &GrokConfig) -> String {
    format!("wss://api.x.ai/v1/realtime?model={}", config.model)
}

pub async fn try_connect(
    config: &GrokConfig,
) -> Result<
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
    String,
> {
    let mut req = grok_url(config)
        .into_client_request()
        .map_err(|e| e.to_string())?;
    req.headers_mut().insert(
        "Authorization",
        HeaderValue::from_str(&format!("Bearer {}", config.api_key)).map_err(|e| e.to_string())?,
    );
    connect_async(req)
        .await
        .map(|(ws, _)| ws)
        .map_err(|e| e.to_string())
}

static GROK_SESSIONS: AtomicU64 = AtomicU64::new(0);

/// Relay hermes-talk ↔ xAI when `VOICE_PROVIDER=grok` (or fall back to local).
pub async fn handle_socket(socket: WebSocket, app: AppState, peer: Option<SocketAddr>) {
    let grok = match &app.config.grok {
        Some(config) => config.clone(),
        None => {
            warn!("VOICE_PROVIDER requires XAI_API_KEY; falling back to local pipeline");
            app.runtime
                .record_error("grok provider selected but XAI_API_KEY missing");
            return crate::voice::server::connection::handle_socket(socket, app, peer).await;
        }
    };
    let upstream = match try_connect(&grok).await {
        Ok(ws) => ws,
        Err(err) => {
            app.runtime
                .record_error(format!("grok upstream connect failed: {err}"));
            if app.config.provider.fallback_local() {
                warn!(error = %err, "grok connect failed; using local pipeline");
                return crate::voice::server::connection::handle_socket(socket, app, peer).await;
            }
            warn!(error = %err, "grok connect failed");
            return;
        }
    };
    let n = GROK_SESSIONS.fetch_add(1, Ordering::Relaxed) + 1;
    let session_id = format!("grok_{n:06}");
    app.runtime.register(&session_id, peer, "grok_relay");
    relay(socket, upstream, app.config.dialect).await;
    app.runtime.unregister(&session_id);
}

async fn relay(
    client: WebSocket,
    upstream: tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
    dialect: Dialect,
) {
    let (client_tx, mut client_rx) = client.split();
    let (upstream_tx, mut upstream_rx) = upstream.split();
    let client_tx = Arc::new(tokio::sync::Mutex::new(client_tx));
    let upstream_tx = Arc::new(tokio::sync::Mutex::new(upstream_tx));

    let to_upstream = {
        let upstream_tx = upstream_tx.clone();
        async move {
            while let Some(frame) = client_rx.next().await {
                match frame {
                    Ok(ClientMessage::Text(text)) => {
                        let parsed: Value = match serde_json::from_str(text.as_str()) {
                            Ok(v) => v,
                            Err(_) => continue,
                        };
                        let out = translate_client(parsed).unwrap_or(Value::Null);
                        if out.is_null() {
                            continue;
                        }
                        let _ = upstream_tx
                            .lock()
                            .await
                            .send(UpstreamMessage::Text(out.to_string().into()))
                            .await;
                    }
                    Ok(ClientMessage::Close(_)) | Err(_) => break,
                    _ => {}
                }
            }
        }
    };

    let to_client = {
        let client_tx = client_tx.clone();
        async move {
            while let Some(frame) = upstream_rx.next().await {
                match frame {
                    Ok(UpstreamMessage::Text(text)) => {
                        let parsed: Value = match serde_json::from_str(text.as_str()) {
                            Ok(v) => v,
                            Err(_) => continue,
                        };
                        for event in translate_server(parsed, dialect) {
                            let _ = client_tx
                                .lock()
                                .await
                                .send(ClientMessage::Text(event.to_string().into()))
                                .await;
                        }
                    }
                    Ok(UpstreamMessage::Binary(bytes)) => {
                        // Binary transport is rare for hermes-talk; forward as-is.
                        let _ = client_tx
                            .lock()
                            .await
                            .send(ClientMessage::Binary(bytes))
                            .await;
                    }
                    Ok(UpstreamMessage::Close(_)) | Err(_) => break,
                    _ => {}
                }
            }
        }
    };

    tokio::join!(to_upstream, to_client);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn client_session_update_moves_turn_detection_for_grok() {
        let input = json!({
            "type": "session.update",
            "session": {
                "type": "realtime",
                "audio": {
                    "input": {
                        "turn_detection": {"type": "server_vad", "silence_duration_ms": 500}
                    }
                },
                "voice": "alloy"
            }
        });
        let out = translate_client(input).unwrap();
        assert!(out["session"].get("type").is_none());
        assert_eq!(out["session"]["turn_detection"]["type"], "server_vad");
        assert_eq!(out["session"]["audio"]["output"]["voice"], "eve");
    }

    #[test]
    fn server_session_created_restores_ga_shape() {
        let upstream = json!({
            "type": "session.created",
            "session": {
                "turn_detection": {"type": "server_vad"},
                "model": "grok-voice-3.0"
            }
        });
        let events = translate_server(upstream, Dialect::Ga);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0]["session"]["type"], "realtime");
        assert!(events[0]["session"]["audio"]["input"]["turn_detection"].is_object());
    }
}
