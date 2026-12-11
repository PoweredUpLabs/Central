//! Dewey: `VC.LX.AG.010.001` — one Realtime WebSocket session.
//!
//! A single actor owns the session state. It selects over client frames and
//! internal events (finished transcriptions, reply pipeline output), so state
//! is never shared across tasks. Reply audio from a cancelled response is
//! dropped by response id, which is how barge-in flushes queued output.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::voice::core::audio::pcm::{pcm16_from_base64, pcm16_to_base64};
use crate::voice::core::llm::client::ChatMessage;
use crate::voice::core::session::barge_in::BargeInPolicy;
use crate::voice::core::session::input::{InputConfig, InputEvent, InputPipeline};
use crate::voice::core::session::response::{
    run_response, ResponseConfig, ResponseEvent, ResponseStatus,
};
use crate::voice::core::session::{SessionState, VoiceSession};
use axum08::extract::ws::{Message, WebSocket};
use futures_util::stream::SplitSink;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::sync::mpsc;

use crate::voice::server::protocol::{
    message_text, parse_client_event, parse_item_payload, ClientEvent, EventBuilder, ItemPayload,
    ProtocolError, SessionSettings, TurnDetection,
};
use crate::voice::server::AppState;

static CONNECTIONS: AtomicU64 = AtomicU64::new(0);

enum Internal {
    Transcribed {
        item_id: String,
        result: Result<String, String>,
        respond: bool,
    },
    Response {
        response_id: String,
        event: ResponseEvent,
    },
}

struct ActiveResponse {
    id: String,
    item_id: String,
    audio: bool,
    text: String,
    /// Append the reply to the shared conversation (`conversation: "none"` doesn't).
    record: bool,
}

struct Connection {
    sink: SplitSink<WebSocket, Message>,
    app: AppState,
    events: EventBuilder,
    settings: SessionSettings,
    session: VoiceSession,
    input: InputPipeline,
    barge_in: BargeInPolicy,
    history: Vec<(String, ChatMessage)>,
    active: Option<ActiveResponse>,
    current_input_item: Option<String>,
    last_item: Option<String>,
    internal_tx: mpsc::Sender<Internal>,
}

pub async fn handle_socket(socket: WebSocket, app: AppState, peer: Option<SocketAddr>) {
    let n = CONNECTIONS.fetch_add(1, Ordering::Relaxed) + 1;
    let session_id = format!("sess_{n:06}");
    app.runtime.register(&session_id, peer, "local_pipeline");
    let (sink, mut stream) = socket.split();
    let (internal_tx, mut internal_rx) = mpsc::channel(512);
    let config = &app.config;
    let settings = SessionSettings {
        id: session_id.clone(),
        model: config.model.clone(),
        instructions: config.instructions.clone(),
        voice: None,
        output_audio: true,
        turn_detection: Some(TurnDetection {
            silence_ms: config.input.silence_ms,
            prefix_padding_ms: config.input.prefix_padding_ms,
            threshold: None,
            create_response: true,
            interrupt_response: true,
        }),
        tools: Vec::new(),
        tool_choice: None,
    };
    let input = match InputPipeline::new(config.input) {
        Ok(input) => input,
        Err(e) => {
            tracing::error!(error = %e, "input pipeline init failed");
            return;
        }
    };
    let mut conn = Connection {
        sink,
        events: EventBuilder::new(config.dialect, format!("{n}x")),
        barge_in: BargeInPolicy {
            enabled: true,
            min_speech_ms: config.input.barge_in_ms,
        },
        app: app.clone(),
        settings,
        session: VoiceSession::new(),
        input,
        history: Vec::new(),
        active: None,
        current_input_item: None,
        last_item: None,
        internal_tx,
    };
    tracing::info!(session = %conn.settings.id, peer = ?peer, "realtime session opened");

    let created = json!({"session": conn.settings.to_json(conn.events.dialect)});
    if conn.emit("session.created", created).await.is_err() {
        return;
    }

    loop {
        let keep_going = tokio::select! {
            frame = stream.next() => match frame {
                Some(Ok(Message::Text(text))) => conn.on_client_text(text.as_str()).await,
                Some(Ok(Message::Binary(_))) => {
                    conn.send_error("invalid_request_error", "binary_not_supported",
                        "send JSON text frames", None).await
                }
                Some(Ok(Message::Close(_))) | None => false,
                Some(Ok(_)) => true,
                Some(Err(e)) => {
                    tracing::debug!(error = %e, "websocket read failed");
                    false
                }
            },
            Some(internal) = internal_rx.recv() => conn.on_internal(internal).await,
        };
        if !keep_going {
            break;
        }
    }
    let closed = conn.settings.id.clone();
    conn.session.shutdown();
    conn.app.runtime.unregister(&closed);
    tracing::info!(session = %closed, "realtime session closed");
}

type Sent = Result<(), ()>;

impl Connection {
    async fn send(&mut self, value: Value) -> Sent {
        self.sink
            .send(Message::Text(value.to_string().into()))
            .await
            .map_err(|e| tracing::debug!(error = %e, "websocket send failed"))
    }

    async fn emit(&mut self, ga_type: &'static str, fields: Value) -> Sent {
        let event = self.events.event(ga_type, fields);
        self.send(event).await
    }

    async fn send_error(
        &mut self,
        kind: &str,
        code: &str,
        message: &str,
        event_id: Option<&str>,
    ) -> bool {
        let event = self.events.error(kind, code, message, event_id);
        self.send(event).await.is_ok()
    }

    async fn protocol_error(&mut self, err: ProtocolError, event_id: Option<&str>) -> bool {
        self.send_error("invalid_request_error", err.code, &err.message, event_id)
            .await
    }

    fn input_config(&self) -> InputConfig {
        let base = self.app.config.input;
        match self.settings.turn_detection {
            Some(t) => InputConfig {
                vad_enabled: true,
                silence_ms: t.silence_ms,
                prefix_padding_ms: t.prefix_padding_ms,
                vad_threshold: t.threshold.map_or(base.vad_threshold, |th| {
                    // OpenAI thresholds are 0..1 probabilities; map onto RMS.
                    (th * 0.03).max(0.002)
                }),
                ..base
            },
            None => InputConfig {
                vad_enabled: false,
                ..base
            },
        }
    }

    async fn on_client_text(&mut self, text: &str) -> bool {
        let (event_id, event) = match parse_client_event(text) {
            Ok(parsed) => parsed,
            Err(err) => return self.protocol_error(err, None).await,
        };
        let event_id = event_id.as_deref();
        match event {
            ClientEvent::SessionUpdate { session } => {
                let before = self.input_config();
                if let Err(err) = self.settings.apply_update(&session) {
                    return self.protocol_error(err, event_id).await;
                }
                let after = self.input_config();
                if before != after {
                    if let Err(e) = self.input.reconfigure(after) {
                        return self
                            .send_error(
                                "server_error",
                                "input_reconfigure_failed",
                                &e.to_string(),
                                event_id,
                            )
                            .await;
                    }
                }
                self.app
                    .runtime
                    .record_session_update(&self.settings.id, &self.settings);
                let session = self.settings.to_json(self.events.dialect);
                self.emit("session.updated", json!({"session": session}))
                    .await
                    .is_ok()
            }
            ClientEvent::InputAudioAppend { audio } => {
                let pcm = match pcm16_from_base64(&audio) {
                    Ok(pcm) => pcm,
                    Err(e) => {
                        return self
                            .send_error(
                                "invalid_request_error",
                                "invalid_audio",
                                &e.to_string(),
                                event_id,
                            )
                            .await
                    }
                };
                match self.input.push_pcm16(&pcm) {
                    Ok(events) => {
                        for event in events {
                            if !self.on_input_event(event).await {
                                return false;
                            }
                        }
                        true
                    }
                    Err(e) => {
                        self.send_error(
                            "invalid_request_error",
                            "invalid_audio",
                            &e.to_string(),
                            event_id,
                        )
                        .await
                    }
                }
            }
            ClientEvent::InputAudioCommit => {
                let audio = self.input.commit();
                if audio.len() < 1600 {
                    return self
                        .send_error(
                            "invalid_request_error",
                            "input_audio_buffer_commit_empty",
                            "buffer too small: commit needs at least 100 ms of audio",
                            event_id,
                        )
                        .await;
                }
                let respond = self
                    .settings
                    .turn_detection
                    .is_some_and(|t| t.create_response);
                self.commit_audio(audio, None, respond).await
            }
            ClientEvent::InputAudioClear => {
                self.input.clear();
                self.current_input_item = None;
                if self.session.state() == SessionState::Listening {
                    let _ = self.session.transition(SessionState::Idle);
                }
                self.emit("input_audio_buffer.cleared", json!({}))
                    .await
                    .is_ok()
            }
            ClientEvent::ItemCreate { item } => {
                let Some(payload) = parse_item_payload(&item) else {
                    return self
                        .send_error(
                            "invalid_request_error",
                            "unsupported_item",
                            "supported items: message, function_call, function_call_output",
                            event_id,
                        )
                        .await;
                };
                let item_id = item
                    .get("id")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| self.events.id("item"));
                let (wire, history_msg): (Value, Option<ChatMessage>) = match payload {
                    ItemPayload::Message { role, text } => {
                        let role = match role.as_str() {
                            "system" | "assistant" => role,
                            _ => "user".to_string(),
                        };
                        let part_type = if role == "assistant" {
                            "output_text"
                        } else {
                            "input_text"
                        };
                        let wire = json!({
                            "id": item_id, "object": "realtime.item", "type": "message",
                            "status": "completed", "role": role,
                            "content": [{"type": part_type, "text": text}],
                        });
                        (
                            wire,
                            Some(ChatMessage {
                                role: role.clone(),
                                content: text,
                            }),
                        )
                    }
                    ItemPayload::FunctionCall {
                        call_id,
                        name,
                        arguments,
                    } => {
                        let wire = json!({
                            "id": item_id, "object": "realtime.item", "type": "function_call",
                            "status": "completed", "call_id": call_id, "name": name,
                            "arguments": arguments,
                        });
                        (wire, None)
                    }
                    ItemPayload::FunctionCallOutput { call_id, output } => {
                        let wire = json!({
                            "id": item_id, "object": "realtime.item", "type": "function_call_output",
                            "status": "completed", "call_id": call_id, "output": output.clone(),
                        });
                        (
                            wire,
                            Some(ChatMessage {
                                role: "tool".into(),
                                content: format!(
                                    "{{\"call_id\":\"{call_id}\",\"output\":{output}}}"
                                ),
                            }),
                        )
                    }
                };
                if let Some(message) = history_msg {
                    self.history.push((item_id.clone(), message));
                }
                let previous = self.last_item.replace(item_id);
                self.emit(
                    "conversation.item.added",
                    json!({"previous_item_id": previous, "item": wire}),
                )
                .await
                .is_ok()
            }
            ClientEvent::ItemTruncate {
                item_id,
                audio_end_ms,
            } => self
                .emit(
                    "conversation.item.truncated",
                    json!({"item_id": item_id, "content_index": 0, "audio_end_ms": audio_end_ms}),
                )
                .await
                .is_ok(),
            ClientEvent::ItemDelete { item_id } => {
                self.history.retain(|(id, _)| *id != item_id);
                self.emit("conversation.item.deleted", json!({"item_id": item_id}))
                    .await
                    .is_ok()
            }
            ClientEvent::ResponseCreate { response } => {
                if self.active.is_some() {
                    return self
                        .send_error(
                            "invalid_request_error",
                            "conversation_already_has_active_response",
                            "a response is already in progress",
                            event_id,
                        )
                        .await;
                }
                self.start_response(&response).await
            }
            ClientEvent::ResponseCancel { response_id } => {
                let matches = match (&self.active, &response_id) {
                    (Some(active), Some(id)) => active.id == *id,
                    (Some(_), None) => true,
                    (None, _) => false,
                };
                if !matches {
                    return self
                        .send_error(
                            "invalid_request_error",
                            "response_cancel_not_active",
                            "no active response to cancel",
                            event_id,
                        )
                        .await;
                }
                self.cancel_active("client_cancelled").await
            }
            ClientEvent::Unknown { kind } => {
                self.send_error(
                    "invalid_request_error",
                    "unknown_event",
                    &format!("unsupported event type `{kind}`"),
                    event_id,
                )
                .await
            }
        }
    }

    async fn on_input_event(&mut self, event: InputEvent) -> bool {
        match event {
            InputEvent::SpeechStarted { audio_start_ms } => {
                let item_id = self.events.id("item");
                self.current_input_item = Some(item_id.clone());
                if matches!(
                    self.session.state(),
                    SessionState::Idle | SessionState::Thinking
                ) && self.active.is_none()
                {
                    let _ = self.session.transition(SessionState::Listening);
                }
                self.emit(
                    "input_audio_buffer.speech_started",
                    json!({"audio_start_ms": audio_start_ms, "item_id": item_id}),
                )
                .await
                .is_ok()
            }
            InputEvent::BargeIn { speech_ms } => {
                let interrupt = self
                    .settings
                    .turn_detection
                    .is_some_and(|t| t.interrupt_response);
                let policy = BargeInPolicy {
                    enabled: self.barge_in.enabled && interrupt,
                    ..self.barge_in
                };
                if policy.should_interrupt(
                    self.session.state(),
                    self.session.response_active(),
                    speech_ms,
                ) {
                    tracing::debug!(speech_ms, "barge-in");
                    return self.cancel_active("turn_detected").await;
                }
                true
            }
            InputEvent::SpeechStopped {
                audio_end_ms,
                audio,
            } => {
                let item_id = self
                    .current_input_item
                    .take()
                    .unwrap_or_else(|| self.events.id("item"));
                if self
                    .emit(
                        "input_audio_buffer.speech_stopped",
                        json!({"audio_end_ms": audio_end_ms, "item_id": item_id}),
                    )
                    .await
                    .is_err()
                {
                    return false;
                }
                let respond = self
                    .settings
                    .turn_detection
                    .is_some_and(|t| t.create_response);
                self.commit_audio(audio, Some(item_id), respond).await
            }
        }
    }

    /// Emit commit/item events and transcribe off-thread.
    async fn commit_audio(
        &mut self,
        audio: Vec<f32>,
        item_id: Option<String>,
        respond: bool,
    ) -> bool {
        let item_id = item_id
            .or_else(|| self.current_input_item.take())
            .unwrap_or_else(|| self.events.id("item"));
        let previous = self.last_item.replace(item_id.clone());
        if self
            .emit(
                "input_audio_buffer.committed",
                json!({"previous_item_id": previous, "item_id": item_id}),
            )
            .await
            .is_err()
        {
            return false;
        }
        let item = json!({
            "id": item_id, "object": "realtime.item", "type": "message",
            "status": "completed", "role": "user",
            "content": [{"type": "input_audio", "transcript": null}],
        });
        if self
            .emit(
                "conversation.item.added",
                json!({"previous_item_id": previous, "item": item}),
            )
            .await
            .is_err()
        {
            return false;
        }
        if self.session.state() == SessionState::Listening {
            let _ = self.session.transition(SessionState::Thinking);
        }
        let stt = self.app.engines.stt.clone();
        let tx = self.internal_tx.clone();
        tokio::spawn(async move {
            let started = std::time::Instant::now();
            let samples = audio.len();
            let result = tokio::task::spawn_blocking(move || stt.transcribe(&audio))
                .await
                .inspect(|_| {
                    tracing::debug!(
                        samples,
                        elapsed_ms = started.elapsed().as_millis() as u64,
                        "transcribed"
                    )
                })
                .map_err(|e| e.to_string())
                .and_then(|r| r.map_err(|e| e.to_string()));
            let _ = tx
                .send(Internal::Transcribed {
                    item_id,
                    result,
                    respond,
                })
                .await;
        });
        true
    }

    async fn on_internal(&mut self, internal: Internal) -> bool {
        match internal {
            Internal::Transcribed {
                item_id,
                result,
                respond,
            } => match result {
                Ok(transcript) => {
                    if self
                        .emit(
                            "conversation.item.input_audio_transcription.completed",
                            json!({"item_id": item_id, "content_index": 0, "transcript": transcript}),
                        )
                        .await
                        .is_err()
                    {
                        return false;
                    }
                    if transcript.trim().is_empty() {
                        if self.active.is_none() && self.session.state() == SessionState::Thinking {
                            self.session.finish_response();
                        }
                        return true;
                    }
                    self.history.push((item_id, ChatMessage::user(transcript)));
                    if respond && self.active.is_none() && !self.input.in_turn() {
                        return self.start_response(&Value::Null).await;
                    }
                    if self.active.is_none() && self.session.state() == SessionState::Thinking {
                        self.session.finish_response();
                    }
                    true
                }
                Err(message) => {
                    if self.session.state() == SessionState::Thinking && self.active.is_none() {
                        self.session.finish_response();
                    }
                    let error = json!({"type": "transcription_error", "code": "stt_failed", "message": message});
                    if self
                        .emit(
                            "conversation.item.input_audio_transcription.failed",
                            json!({"item_id": item_id, "content_index": 0, "error": error}),
                        )
                        .await
                        .is_err()
                    {
                        return false;
                    }
                    self.send_error("server_error", "stt_failed", &message, None)
                        .await
                }
            },
            Internal::Response { response_id, event } => {
                let is_active = self.active.as_ref().is_some_and(|a| a.id == response_id);
                if !is_active {
                    // Output from a cancelled reply: drop it (barge-in flush).
                    return true;
                }
                self.on_response_event(event).await
            }
        }
    }

    async fn start_response(&mut self, request: &Value) -> bool {
        let instructions = request
            .get("instructions")
            .and_then(Value::as_str)
            .unwrap_or(&self.settings.instructions)
            .to_string();
        let modalities = request
            .get("output_modalities")
            .or_else(|| request.get("modalities"))
            .and_then(Value::as_array);
        let audio = modalities.map_or(self.settings.output_audio, |m| {
            m.iter().any(|v| v.as_str() == Some("audio"))
        });
        let record = request.get("conversation").and_then(Value::as_str) != Some("none");
        let voice = request
            .pointer("/audio/output/voice")
            .or_else(|| request.get("voice"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| self.settings.voice.clone());
        let metadata = request.get("metadata").cloned().unwrap_or(Value::Null);

        let mut messages = vec![ChatMessage::system(instructions)];
        match request.get("input").and_then(Value::as_array) {
            Some(input) => messages.extend(input.iter().filter_map(|item| {
                message_text(item).map(|(role, content)| ChatMessage { role, content })
            })),
            None if record || request.is_null() => {
                messages.extend(self.history.iter().map(|(_, m)| m.clone()))
            }
            None => {}
        }

        let token = match self.session.begin_response() {
            Ok(token) => token,
            Err(_) => {
                // Listening → Thinking is fine; any other edge means a stale state.
                self.session.cancel_response();
                let _ = self.session.transition(SessionState::Idle);
                match self.session.begin_response() {
                    Ok(token) => token,
                    Err(e) => {
                        return self
                            .send_error("server_error", "session_state", &e.to_string(), None)
                            .await
                    }
                }
            }
        };

        let response_id = self.events.id("resp");
        let item_id = self.events.id("item");
        let part_type = if audio {
            self.events.audio_part_type()
        } else {
            self.events.text_part_type()
        };
        let response = json!({
            "id": response_id, "object": "realtime.response", "status": "in_progress",
            "status_details": null, "output": [], "metadata": metadata, "usage": null,
            "output_modalities": if audio { json!(["audio"]) } else { json!(["text"]) },
        });
        let item = json!({
            "id": item_id, "object": "realtime.item", "type": "message",
            "status": "in_progress", "role": "assistant", "content": [],
        });
        let part = if audio {
            json!({"type": part_type, "transcript": ""})
        } else {
            json!({"type": part_type, "text": ""})
        };
        let ok = self
            .emit("response.created", json!({"response": response}))
            .await
            .is_ok()
            && self
                .emit(
                    "response.output_item.added",
                    json!({"response_id": response_id, "output_index": 0, "item": item}),
                )
                .await
                .is_ok()
            && self
                .emit(
                    "response.content_part.added",
                    json!({"response_id": response_id, "item_id": item_id,
                           "output_index": 0, "content_index": 0, "part": part}),
                )
                .await
                .is_ok();
        if !ok {
            return false;
        }

        self.active = Some(ActiveResponse {
            id: response_id.clone(),
            item_id,
            audio,
            text: String::new(),
            record,
        });

        let config = ResponseConfig {
            audio,
            voice,
            ..self.app.config.response.clone()
        };
        let tools = if self.settings.tools.is_empty() {
            None
        } else {
            Some(self.settings.tools.clone())
        };
        let llm = self.app.engines.llm.clone();
        let tts = self.app.engines.tts.clone();
        let internal = self.internal_tx.clone();
        tokio::spawn(async move {
            let (tx, mut rx) = mpsc::channel(64);
            let run = run_response(llm, tts, messages, tools, config, token, tx);
            let forward = async {
                while let Some(event) = rx.recv().await {
                    let msg = Internal::Response {
                        response_id: response_id.clone(),
                        event,
                    };
                    if internal.send(msg).await.is_err() {
                        break;
                    }
                }
            };
            tokio::join!(run, forward);
        });
        true
    }

    async fn on_response_event(&mut self, event: ResponseEvent) -> bool {
        let Some(active) = self.active.as_mut() else {
            return true;
        };
        let (response_id, item_id) = (active.id.clone(), active.item_id.clone());
        let ids = json!({"response_id": response_id, "item_id": item_id, "output_index": 0, "content_index": 0});
        match event {
            ResponseEvent::TextDelta(delta) => {
                active.text.push_str(&delta);
                let kind = if active.audio {
                    "response.output_audio_transcript.delta"
                } else {
                    "response.output_text.delta"
                };
                self.emit(kind, with(ids, "delta", json!(delta)))
                    .await
                    .is_ok()
            }
            ResponseEvent::FunctionCallArgumentsDelta {
                call_id,
                name,
                delta,
            } => self
                .emit(
                    "response.function_call_arguments.delta",
                    json!({
                        "response_id": response_id,
                        "item_id": item_id,
                        "output_index": 0,
                        "call_id": call_id,
                        "name": name,
                        "delta": delta,
                    }),
                )
                .await
                .is_ok(),
            ResponseEvent::FunctionCallDone {
                call_id,
                name,
                arguments,
            } => {
                let call_item = json!({
                    "id": self.events.id("item"),
                    "object": "realtime.item",
                    "type": "function_call",
                    "status": "completed",
                    "call_id": call_id.clone(),
                    "name": name.clone(),
                    "arguments": arguments.clone(),
                });
                self.emit(
                    "response.function_call_arguments.done",
                    json!({
                        "response_id": response_id,
                        "item_id": item_id,
                        "output_index": 0,
                        "call_id": call_id.clone(),
                        "name": name.clone(),
                        "arguments": arguments.clone(),
                    }),
                )
                .await
                .is_ok()
                    && self
                        .emit(
                            "response.output_item.added",
                            json!({"response_id": response_id, "output_index": 1, "item": call_item}),
                        )
                        .await
                        .is_ok()
            }
            ResponseEvent::Audio(frame) => {
                if self.session.state() == SessionState::Thinking {
                    let _ = self.session.mark_speaking();
                }
                let delta = pcm16_to_base64(&frame);
                self.emit(
                    "response.output_audio.delta",
                    with(ids, "delta", json!(delta)),
                )
                .await
                .is_ok()
            }
            ResponseEvent::Error(message) => {
                self.send_error("server_error", "response_failed", &message, None)
                    .await
            }
            ResponseEvent::Done { text, status } => {
                let status = match status {
                    ResponseStatus::Completed => "completed",
                    ResponseStatus::Cancelled => "cancelled",
                    ResponseStatus::Failed => "failed",
                };
                self.finish_active(text, status, None).await
            }
        }
    }

    /// Barge-in or `response.cancel`: cancel the pipeline and close the reply now.
    async fn cancel_active(&mut self, reason: &str) -> bool {
        let Some(active) = self.active.as_ref() else {
            return true;
        };
        let text = active.text.clone();
        if reason == "turn_detected" {
            self.session.barge_in();
        } else {
            self.session.cancel_response();
        }
        self.finish_active(text, "cancelled", Some(reason)).await
    }

    async fn finish_active(&mut self, text: String, status: &str, reason: Option<&str>) -> bool {
        let Some(active) = self.active.take() else {
            return true;
        };
        if status != "cancelled" || reason.is_none() {
            self.session.finish_response();
        }
        let ids = json!({"response_id": active.id, "item_id": active.item_id,
                         "output_index": 0, "content_index": 0});
        let (part, events): (Value, [(&'static str, Value); 1]) = if active.audio {
            (
                json!({"type": self.events.audio_part_type(), "transcript": text}),
                [(
                    "response.output_audio_transcript.done",
                    with(ids.clone(), "transcript", json!(text)),
                )],
            )
        } else {
            (
                json!({"type": self.events.text_part_type(), "text": text}),
                [(
                    "response.output_text.done",
                    with(ids.clone(), "text", json!(text)),
                )],
            )
        };
        if active.audio
            && self
                .emit("response.output_audio.done", ids.clone())
                .await
                .is_err()
        {
            return false;
        }
        for (kind, fields) in events {
            if self.emit(kind, fields).await.is_err() {
                return false;
            }
        }
        if self
            .emit(
                "response.content_part.done",
                with(ids, "part", part.clone()),
            )
            .await
            .is_err()
        {
            return false;
        }
        let item_status = if status == "completed" {
            "completed"
        } else {
            "incomplete"
        };
        let item = json!({
            "id": active.item_id, "object": "realtime.item", "type": "message",
            "status": item_status, "role": "assistant", "content": [part],
        });
        if self
            .emit(
                "response.output_item.done",
                json!({"response_id": active.id, "output_index": 0, "item": item}),
            )
            .await
            .is_err()
        {
            return false;
        }
        let status_details = match reason {
            Some(reason) => json!({"type": status, "reason": reason}),
            None => Value::Null,
        };
        let response = json!({
            "id": active.id, "object": "realtime.response", "status": status,
            "status_details": status_details, "output": [item], "usage": null,
        });
        if active.record && !text.trim().is_empty() {
            self.history
                .push((active.item_id.clone(), ChatMessage::assistant(text)));
            self.last_item = Some(active.item_id);
        }
        self.emit("response.done", json!({"response": response}))
            .await
            .is_ok()
    }
}

fn with(mut base: Value, key: &str, value: Value) -> Value {
    if let Value::Object(obj) = &mut base {
        obj.insert(key.to_string(), value);
    }
    base
}
