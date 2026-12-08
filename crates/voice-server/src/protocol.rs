//! Dewey: `VC.LX.AG.010.001` — OpenAI Realtime event protocol (JSON over WebSocket).
//!
//! Parses client events and builds server events. Both the GA vocabulary
//! (`response.output_audio.delta`, `session.audio.input.turn_detection`) and
//! the beta one (`response.audio.delta`, `session.turn_detection`) are
//! accepted on input; output uses the configured [`Dialect`].

use serde_json::{json, Map, Value};

/// Which server event names to emit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    /// `response.output_audio.delta`, … (what hermes-talk reads).
    Ga,
    /// `response.audio.delta`, … (OpenAI Realtime beta).
    Beta,
}

impl Dialect {
    /// Map a GA event name to this dialect.
    pub fn name(self, ga: &'static str) -> &'static str {
        match self {
            Dialect::Ga => ga,
            Dialect::Beta => match ga {
                "response.output_audio.delta" => "response.audio.delta",
                "response.output_audio.done" => "response.audio.done",
                "response.output_audio_transcript.delta" => "response.audio_transcript.delta",
                "response.output_audio_transcript.done" => "response.audio_transcript.done",
                "response.output_text.delta" => "response.text.delta",
                "response.output_text.done" => "response.text.done",
                "conversation.item.added" => "conversation.item.created",
                other => other,
            },
        }
    }

    fn audio_part_type(self) -> &'static str {
        match self {
            Dialect::Ga => "output_audio",
            Dialect::Beta => "audio",
        }
    }

    fn text_part_type(self) -> &'static str {
        match self {
            Dialect::Ga => "output_text",
            Dialect::Beta => "text",
        }
    }
}

/// A parsed client event.
#[derive(Debug, Clone, PartialEq)]
pub enum ClientEvent {
    SessionUpdate { session: Value },
    InputAudioAppend { audio: String },
    InputAudioCommit,
    InputAudioClear,
    ItemCreate { item: Value },
    ItemTruncate { item_id: String, audio_end_ms: u64 },
    ItemDelete { item_id: String },
    ResponseCreate { response: Value },
    ResponseCancel { response_id: Option<String> },
    Unknown { kind: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProtocolError {
    pub code: &'static str,
    pub message: String,
}

impl ProtocolError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// Parse one text frame. Returns the client `event_id` (if any) alongside.
pub fn parse_client_event(text: &str) -> Result<(Option<String>, ClientEvent), ProtocolError> {
    let value: Value = serde_json::from_str(text)
        .map_err(|e| ProtocolError::new("invalid_json", format!("invalid JSON: {e}")))?;
    let obj = value
        .as_object()
        .ok_or_else(|| ProtocolError::new("invalid_event", "event must be a JSON object"))?;
    let event_id = obj
        .get("event_id")
        .and_then(Value::as_str)
        .map(str::to_string);
    let kind = obj
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| ProtocolError::new("missing_type", "event has no `type`"))?;
    let str_field = |name: &str| obj.get(name).and_then(Value::as_str).map(str::to_string);
    let event = match kind {
        "session.update" => ClientEvent::SessionUpdate {
            session: obj.get("session").cloned().unwrap_or(Value::Null),
        },
        "input_audio_buffer.append" => ClientEvent::InputAudioAppend {
            audio: str_field("audio").ok_or_else(|| {
                ProtocolError::new("missing_audio", "input_audio_buffer.append needs `audio`")
            })?,
        },
        "input_audio_buffer.commit" => ClientEvent::InputAudioCommit,
        "input_audio_buffer.clear" => ClientEvent::InputAudioClear,
        "conversation.item.create" => ClientEvent::ItemCreate {
            item: obj.get("item").cloned().unwrap_or(Value::Null),
        },
        "conversation.item.truncate" => ClientEvent::ItemTruncate {
            item_id: str_field("item_id").unwrap_or_default(),
            audio_end_ms: obj.get("audio_end_ms").and_then(Value::as_u64).unwrap_or(0),
        },
        "conversation.item.delete" => ClientEvent::ItemDelete {
            item_id: str_field("item_id").unwrap_or_default(),
        },
        "response.create" => ClientEvent::ResponseCreate {
            response: obj.get("response").cloned().unwrap_or(Value::Null),
        },
        "response.cancel" => ClientEvent::ResponseCancel {
            response_id: str_field("response_id"),
        },
        other => ClientEvent::Unknown {
            kind: other.to_string(),
        },
    };
    Ok((event_id, event))
}

/// Server VAD settings negotiated through `session.update`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TurnDetection {
    pub silence_ms: u32,
    pub prefix_padding_ms: u32,
    pub threshold: Option<f32>,
    pub create_response: bool,
    pub interrupt_response: bool,
}

/// Per-connection Realtime session settings.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionSettings {
    pub id: String,
    pub model: String,
    pub instructions: String,
    pub voice: Option<String>,
    pub output_audio: bool,
    /// `None` = manual commits only (`turn_detection: null`).
    pub turn_detection: Option<TurnDetection>,
    /// OpenAI Realtime `tools` array (function definitions).
    pub tools: Vec<Value>,
    pub tool_choice: Option<Value>,
}

impl SessionSettings {
    /// Apply a `session.update` payload (GA or beta shape).
    pub fn apply_update(&mut self, session: &Value) -> Result<(), ProtocolError> {
        let Some(session) = session.as_object() else {
            return Err(ProtocolError::new(
                "invalid_session",
                "session.update needs a `session` object",
            ));
        };
        if let Some(instructions) = session.get("instructions").and_then(Value::as_str) {
            self.instructions = instructions.to_string();
        }
        let audio = session.get("audio").and_then(Value::as_object);
        let input = audio
            .and_then(|a| a.get("input"))
            .and_then(Value::as_object);
        let output = audio
            .and_then(|a| a.get("output"))
            .and_then(Value::as_object);

        for format in [
            input.and_then(|i| i.get("format")),
            output.and_then(|o| o.get("format")),
            session.get("input_audio_format"),
            session.get("output_audio_format"),
        ]
        .into_iter()
        .flatten()
        {
            check_audio_format(format)?;
        }

        let voice = output
            .and_then(|o| o.get("voice"))
            .or_else(|| session.get("voice"));
        if let Some(voice) = voice {
            self.voice = voice.as_str().map(str::to_string);
        }

        let modalities = session
            .get("output_modalities")
            .or_else(|| session.get("modalities"))
            .and_then(Value::as_array);
        if let Some(modalities) = modalities {
            self.output_audio = modalities.iter().any(|m| m.as_str() == Some("audio"));
        }

        let turn = input
            .and_then(|i| i.get("turn_detection"))
            .or_else(|| session.get("turn_detection"));
        if let Some(turn) = turn {
            self.turn_detection = parse_turn_detection(turn, self.turn_detection)?;
        }
        if let Some(tools) = session.get("tools").and_then(Value::as_array) {
            self.tools = tools.clone();
        }
        if let Some(choice) = session.get("tool_choice") {
            self.tool_choice = Some(choice.clone());
        }
        Ok(())
    }

    /// The session object echoed in `session.created` / `session.updated`.
    pub fn to_json(&self, dialect: Dialect) -> Value {
        let format = json!({"type": "audio/pcm", "rate": 24_000});
        let turn = match &self.turn_detection {
            Some(t) => json!({
                "type": "server_vad",
                "threshold": t.threshold,
                "prefix_padding_ms": t.prefix_padding_ms,
                "silence_duration_ms": t.silence_ms,
                "create_response": t.create_response,
                "interrupt_response": t.interrupt_response,
            }),
            None => Value::Null,
        };
        let modalities = if self.output_audio {
            json!(["audio"])
        } else {
            json!(["text"])
        };
        let tools = Value::Array(self.tools.clone());
        let tool_choice = self.tool_choice.clone().unwrap_or(Value::Null);
        match dialect {
            Dialect::Ga => json!({
                "id": self.id,
                "object": "realtime.session",
                "type": "realtime",
                "model": self.model,
                "instructions": self.instructions,
                "output_modalities": modalities,
                "tools": tools,
                "tool_choice": tool_choice,
                "audio": {
                    "input": {"format": format, "turn_detection": turn},
                    "output": {"format": format, "voice": self.voice},
                },
            }),
            Dialect::Beta => json!({
                "id": self.id,
                "object": "realtime.session",
                "model": self.model,
                "instructions": self.instructions,
                "modalities": if self.output_audio { json!(["audio", "text"]) } else { json!(["text"]) },
                "voice": self.voice,
                "input_audio_format": "pcm16",
                "output_audio_format": "pcm16",
                "turn_detection": turn,
            }),
        }
    }
}

fn check_audio_format(format: &Value) -> Result<(), ProtocolError> {
    let ok = match format {
        Value::String(s) => s == "pcm16",
        Value::Object(obj) => {
            let kind_ok = obj
                .get("type")
                .and_then(Value::as_str)
                .is_none_or(|t| t == "audio/pcm");
            let rate_ok = obj
                .get("rate")
                .and_then(Value::as_u64)
                .is_none_or(|r| r == 24_000);
            kind_ok && rate_ok
        }
        Value::Null => true,
        _ => false,
    };
    if ok {
        Ok(())
    } else {
        Err(ProtocolError::new(
            "unsupported_audio_format",
            format!("only 24 kHz mono PCM16 (audio/pcm, rate 24000) is supported, got {format}"),
        ))
    }
}

fn parse_turn_detection(
    value: &Value,
    current: Option<TurnDetection>,
) -> Result<Option<TurnDetection>, ProtocolError> {
    if value.is_null() {
        return Ok(None);
    }
    let obj = value.as_object().ok_or_else(|| {
        ProtocolError::new(
            "invalid_turn_detection",
            "turn_detection must be an object or null",
        )
    })?;
    match obj
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("server_vad")
    {
        "server_vad" => {}
        other => {
            return Err(ProtocolError::new(
                "unsupported_turn_detection",
                format!("turn_detection type `{other}` is not supported; use `server_vad` or null"),
            ))
        }
    }
    let mut turn = current.unwrap_or(TurnDetection {
        silence_ms: 500,
        prefix_padding_ms: 300,
        threshold: None,
        create_response: true,
        interrupt_response: true,
    });
    let u32_field = |name: &str| {
        obj.get(name)
            .and_then(Value::as_u64)
            .map(|v| v.min(u64::from(u32::MAX)) as u32)
    };
    if let Some(v) = u32_field("silence_duration_ms") {
        turn.silence_ms = v;
    }
    if let Some(v) = u32_field("prefix_padding_ms") {
        turn.prefix_padding_ms = v;
    }
    if let Some(v) = obj.get("threshold").and_then(Value::as_f64) {
        turn.threshold = Some(v as f32);
    }
    if let Some(v) = obj.get("create_response").and_then(Value::as_bool) {
        turn.create_response = v;
    }
    if let Some(v) = obj.get("interrupt_response").and_then(Value::as_bool) {
        turn.interrupt_response = v;
    }
    Ok(Some(turn))
}

/// Text of a `message` item (`input_text` / `text` / `output_text` parts, or
/// an `input_audio` part's transcript).
pub fn message_text(item: &Value) -> Option<(String, String)> {
    let obj = item.as_object()?;
    if obj.get("type").and_then(Value::as_str).unwrap_or("message") != "message" {
        return None;
    }
    let role = obj
        .get("role")
        .and_then(Value::as_str)
        .unwrap_or("user")
        .to_string();
    let parts = obj.get("content").and_then(Value::as_array)?;
    let text: Vec<&str> = parts
        .iter()
        .filter_map(|p| p.get("text").or_else(|| p.get("transcript")))
        .filter_map(Value::as_str)
        .collect();
    Some((role, text.join(" ")))
}

/// Parsed `conversation.item.create` payload.
#[derive(Debug, Clone, PartialEq)]
pub enum ItemPayload {
    Message {
        role: String,
        text: String,
    },
    FunctionCall {
        call_id: String,
        name: String,
        arguments: String,
    },
    FunctionCallOutput {
        call_id: String,
        output: String,
    },
}

pub fn parse_item_payload(item: &Value) -> Option<ItemPayload> {
    let obj = item.as_object()?;
    match obj.get("type").and_then(Value::as_str).unwrap_or("message") {
        "message" => message_text(item).map(|(role, text)| ItemPayload::Message { role, text }),
        "function_call" => {
            let call_id = obj.get("call_id").and_then(Value::as_str)?.to_string();
            let name = obj.get("name").and_then(Value::as_str)?.to_string();
            let arguments = obj
                .get("arguments")
                .and_then(Value::as_str)
                .unwrap_or("{}")
                .to_string();
            Some(ItemPayload::FunctionCall {
                call_id,
                name,
                arguments,
            })
        }
        "function_call_output" => {
            let call_id = obj.get("call_id").and_then(Value::as_str)?.to_string();
            let output = obj.get("output").and_then(Value::as_str)?.to_string();
            Some(ItemPayload::FunctionCallOutput { call_id, output })
        }
        _ => None,
    }
}

/// Builds server events with fresh `event_id`s.
#[derive(Debug)]
pub struct EventBuilder {
    pub dialect: Dialect,
    prefix: String,
    next: u64,
}

impl EventBuilder {
    pub fn new(dialect: Dialect, prefix: impl Into<String>) -> Self {
        Self {
            dialect,
            prefix: prefix.into(),
            next: 0,
        }
    }

    pub fn id(&mut self, kind: &str) -> String {
        self.next += 1;
        format!("{kind}_{}{:04}", self.prefix, self.next)
    }

    /// `{type, event_id, ...fields}` with the type mapped to the dialect.
    pub fn event(&mut self, ga_type: &'static str, fields: Value) -> Value {
        let mut obj = Map::new();
        obj.insert("type".into(), json!(self.dialect.name(ga_type)));
        obj.insert("event_id".into(), json!(self.id("event")));
        if let Value::Object(fields) = fields {
            obj.extend(fields);
        }
        Value::Object(obj)
    }

    pub fn error(
        &mut self,
        kind: &str,
        code: &str,
        message: &str,
        client_event_id: Option<&str>,
    ) -> Value {
        self.event(
            "error",
            json!({
                "error": {
                    "type": kind,
                    "code": code,
                    "message": message,
                    "param": null,
                    "event_id": client_event_id,
                }
            }),
        )
    }

    pub fn audio_part_type(&self) -> &'static str {
        self.dialect.audio_part_type()
    }

    pub fn text_part_type(&self) -> &'static str {
        self.dialect.text_part_type()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> SessionSettings {
        SessionSettings {
            id: "sess_1".into(),
            model: "m".into(),
            instructions: "be brief".into(),
            voice: None,
            output_audio: true,
            tools: Vec::new(),
            tool_choice: None,
            turn_detection: Some(TurnDetection {
                silence_ms: 500,
                prefix_padding_ms: 300,
                threshold: None,
                create_response: true,
                interrupt_response: true,
            }),
        }
    }

    #[test]
    fn parses_client_events() {
        let (id, event) = parse_client_event(
            r#"{"type":"input_audio_buffer.append","event_id":"e1","audio":"AAA="}"#,
        )
        .unwrap();
        assert_eq!(id.as_deref(), Some("e1"));
        assert_eq!(
            event,
            ClientEvent::InputAudioAppend {
                audio: "AAA=".into()
            }
        );
        assert_eq!(
            parse_client_event(r#"{"type":"response.cancel"}"#)
                .unwrap()
                .1,
            ClientEvent::ResponseCancel { response_id: None }
        );
        assert_eq!(
            parse_client_event(r#"{"type":"bogus"}"#).unwrap().1,
            ClientEvent::Unknown {
                kind: "bogus".into()
            }
        );
        assert_eq!(parse_client_event("nope").unwrap_err().code, "invalid_json");
        assert_eq!(parse_client_event("{}").unwrap_err().code, "missing_type");
        assert_eq!(
            parse_client_event(r#"{"type":"input_audio_buffer.append"}"#)
                .unwrap_err()
                .code,
            "missing_audio"
        );
    }

    #[test]
    fn applies_hermes_talk_ga_session_update() {
        // Shape produced by hermes-talk talk_local_realtime.build_session_update.
        let update = json!({
            "type": "realtime",
            "instructions": "You are Hermes.",
            "audio": {
                "input": {
                    "turn_detection": {"type": "server_vad", "silence_duration_ms": 700,
                                        "prefix_padding_ms": 200, "create_response": true,
                                        "interrupt_response": true},
                    "format": {"type": "audio/pcm", "rate": 24000}
                },
                "output": {"format": {"type": "audio/pcm", "rate": 24000}}
            },
            "tools": [{"type": "function", "name": "delegate_task"}],
            "tool_choice": "auto"
        });
        let mut s = settings();
        s.apply_update(&update).unwrap();
        assert_eq!(s.instructions, "You are Hermes.");
        let turn = s.turn_detection.unwrap();
        assert_eq!(turn.silence_ms, 700);
        assert_eq!(turn.prefix_padding_ms, 200);
        assert!(s.output_audio);
        assert_eq!(s.tools.len(), 1);
        assert_eq!(s.tools[0]["name"], "delegate_task");
    }

    #[test]
    fn applies_beta_session_update() {
        let mut s = settings();
        s.apply_update(&json!({
            "modalities": ["text"],
            "voice": "en-GB-SoniaNeural",
            "input_audio_format": "pcm16",
            "turn_detection": null
        }))
        .unwrap();
        assert!(!s.output_audio);
        assert_eq!(s.voice.as_deref(), Some("en-GB-SoniaNeural"));
        assert!(s.turn_detection.is_none());
    }

    #[test]
    fn rejects_unsupported_formats_and_vad() {
        let mut s = settings();
        let err = s
            .apply_update(
                &json!({"audio": {"input": {"format": {"type": "audio/pcm", "rate": 16000}}}}),
            )
            .unwrap_err();
        assert_eq!(err.code, "unsupported_audio_format");
        let err = s
            .apply_update(&json!({"input_audio_format": "g711_ulaw"}))
            .unwrap_err();
        assert_eq!(err.code, "unsupported_audio_format");
        let err = s
            .apply_update(&json!({"turn_detection": {"type": "semantic_vad"}}))
            .unwrap_err();
        assert_eq!(err.code, "unsupported_turn_detection");
    }

    #[test]
    fn dialect_maps_event_names() {
        assert_eq!(
            Dialect::Ga.name("response.output_audio.delta"),
            "response.output_audio.delta"
        );
        assert_eq!(
            Dialect::Beta.name("response.output_audio.delta"),
            "response.audio.delta"
        );
        assert_eq!(
            Dialect::Beta.name("response.output_audio_transcript.done"),
            "response.audio_transcript.done"
        );
        assert_eq!(Dialect::Beta.name("response.done"), "response.done");
        let mut events = EventBuilder::new(Dialect::Beta, "t");
        let event = events.event("response.output_audio.done", json!({"response_id": "r"}));
        assert_eq!(event["type"], "response.audio.done");
        assert_eq!(event["response_id"], "r");
        assert!(event["event_id"].as_str().unwrap().starts_with("event_"));
    }

    #[test]
    fn extracts_message_text() {
        let item = json!({"type": "message", "role": "user",
                          "content": [{"type": "input_text", "text": "hello"}]});
        assert_eq!(message_text(&item), Some(("user".into(), "hello".into())));
        assert_eq!(message_text(&json!({"type": "function_call_output"})), None);
    }
}
