//! Drives `/v1/realtime` with a fake client over a real WebSocket. The LLM,
//! TTS and STT are fakes, so this runs offline.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use central_plugin_ai::voice::core::llm::client::{
    ChatBackend, ChatMessage, LlmError, StreamEvent,
};
use central_plugin_ai::voice::core::stt::{SpeechToText, SttError};
use central_plugin_ai::voice::core::tts::{TtsAudio, TtsEngine, TtsError};
use central_plugin_ai::voice::server::config::ServerConfig;
use central_plugin_ai::voice::server::protocol::Dialect;
use central_plugin_ai::voice::server::{AppState, Engines};
use futures_util::future::BoxFuture;
use futures_util::stream::BoxStream;
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{stream, FutureExt, SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};

/// Replies "You said: <last user message>. Done." token by token.
struct EchoLlm {
    token_delay: Duration,
}

impl ChatBackend for EchoLlm {
    fn stream(
        &self,
        messages: Vec<ChatMessage>,
        _tools: Option<Vec<Value>>,
    ) -> BoxFuture<'_, Result<BoxStream<'static, Result<StreamEvent, LlmError>>, LlmError>> {
        let last = messages
            .iter()
            .rev()
            .find(|m| m.role == "user")
            .map(|m| m.content.clone())
            .unwrap_or_default();
        let delay = self.token_delay;
        async move {
            let tokens = vec!["You said: ".to_string(), last, ".".into(), " Done.".into()];
            let stream = stream::iter(tokens).then(move |t| async move {
                tokio::time::sleep(delay).await;
                Ok(StreamEvent::Token(t))
            });
            Ok(stream.boxed())
        }
        .boxed()
    }
}

/// `ms_per_sentence` of quiet tone at 24 kHz per sentence.
struct ToneTts {
    ms_per_sentence: usize,
}

impl TtsEngine for ToneTts {
    fn name(&self) -> &'static str {
        "tone"
    }

    fn synthesize<'a>(
        &'a self,
        _text: &'a str,
        _voice: Option<&'a str>,
    ) -> BoxFuture<'a, Result<TtsAudio, TtsError>> {
        let samples = 24 * self.ms_per_sentence;
        async move {
            Ok(TtsAudio {
                samples: (0..samples)
                    .map(|i| ((i as f32) * 0.05).sin() * 0.1)
                    .collect(),
                sample_rate: 24_000,
            })
        }
        .boxed()
    }
}

struct FixedStt;

impl SpeechToText for FixedStt {
    fn transcribe(&self, pcm_16k: &[f32]) -> Result<String, SttError> {
        assert!(!pcm_16k.is_empty());
        Ok("hello world".into())
    }
}

struct Setup {
    config: ServerConfig,
    token_delay_ms: u64,
    tts_ms: usize,
}

impl Default for Setup {
    fn default() -> Self {
        let mut config = ServerConfig::default();
        config.response.pace_lead_ms = None;
        Self {
            config,
            token_delay_ms: 0,
            tts_ms: 200,
        }
    }
}

async fn start(setup: Setup) -> SocketAddr {
    let engines = Engines {
        llm: Arc::new(EchoLlm {
            token_delay: Duration::from_millis(setup.token_delay_ms),
        }),
        tts: Arc::new(ToneTts {
            ms_per_sentence: setup.tts_ms,
        }),
        stt: Arc::new(FixedStt),
    };
    let state = AppState {
        config: Arc::new(setup.config),
        engines,
        runtime: central_plugin_ai::voice::server::registry::RuntimeTelemetry::default(),
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        central_plugin_ai::voice::server::serve(listener, state)
            .await
            .unwrap()
    });
    addr
}

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;

struct Client {
    tx: SplitSink<Ws, Message>,
    rx: SplitStream<Ws>,
    seen: Vec<Value>,
}

impl Client {
    async fn connect(addr: SocketAddr) -> Self {
        let (ws, _) = connect_async(format!("ws://{addr}/v1/realtime?model=local"))
            .await
            .expect("connect");
        let (tx, rx) = ws.split();
        Self {
            tx,
            rx,
            seen: Vec::new(),
        }
    }

    async fn send(&mut self, event: Value) {
        self.tx
            .send(Message::Text(event.to_string().into()))
            .await
            .unwrap();
    }

    async fn next(&mut self) -> Value {
        loop {
            let frame = tokio::time::timeout(Duration::from_secs(5), self.rx.next())
                .await
                .expect("timed out waiting for a server event")
                .expect("socket closed")
                .expect("socket error");
            if let Message::Text(text) = frame {
                let value: Value = serde_json::from_str(text.as_str()).unwrap();
                self.seen.push(value.clone());
                return value;
            }
        }
    }

    /// Read until an event of `kind` arrives; returns it.
    async fn until(&mut self, kind: &str) -> Value {
        loop {
            let event = self.next().await;
            if event["type"] == kind {
                return event;
            }
            assert_ne!(
                event["type"], "error",
                "unexpected error while waiting for {kind}: {event}"
            );
        }
    }

    fn types(&self) -> Vec<String> {
        self.seen
            .iter()
            .map(|e| e["type"].as_str().unwrap().to_string())
            .collect()
    }

    async fn append_pcm(&mut self, samples: &[f32]) {
        for chunk in samples.chunks(960) {
            let bytes: Vec<u8> = chunk
                .iter()
                .flat_map(|s| ((s * 32767.0) as i16).to_le_bytes())
                .collect();
            self.send(
                json!({"type": "input_audio_buffer.append", "audio": STANDARD.encode(bytes)}),
            )
            .await;
        }
    }
}

fn tone(ms: usize) -> Vec<f32> {
    (0..24 * ms)
        .map(|i| (2.0 * std::f32::consts::PI * 220.0 * i as f32 / 24_000.0).sin() * 0.4)
        .collect()
}

fn silence(ms: usize) -> Vec<f32> {
    vec![0.0; 24 * ms]
}

/// hermes-talk's local-lane session.update (talk_local_realtime.build_session_update).
fn hermes_session_update() -> Value {
    json!({
        "type": "session.update",
        "session": {
            "type": "realtime",
            "instructions": "You are Hermes. Be brief.",
            "audio": {
                "input": {
                    "turn_detection": {"type": "server_vad", "silence_duration_ms": 500,
                                        "prefix_padding_ms": 300, "create_response": true,
                                        "interrupt_response": true},
                    "format": {"type": "audio/pcm", "rate": 24000}
                },
                "output": {"format": {"type": "audio/pcm", "rate": 24000}}
            }
        }
    })
}

#[tokio::test]
async fn voice_turn_round_trip_like_hermes_talk() {
    let addr = start(Setup::default()).await;
    let mut client = Client::connect(addr).await;

    let created = client.until("session.created").await;
    assert_eq!(
        created["session"]["audio"]["input"]["format"]["rate"],
        24000
    );
    client.send(hermes_session_update()).await;
    let updated = client.until("session.updated").await;
    assert_eq!(
        updated["session"]["instructions"],
        "You are Hermes. Be brief."
    );

    client.append_pcm(&silence(300)).await;
    client.append_pcm(&tone(600)).await;
    client.append_pcm(&silence(700)).await;

    let started = client.until("input_audio_buffer.speech_started").await;
    let item_id = started["item_id"].as_str().unwrap().to_string();
    let stopped = client.until("input_audio_buffer.speech_stopped").await;
    assert_eq!(stopped["item_id"], item_id.as_str());
    assert!(
        stopped["audio_end_ms"].as_u64().unwrap() > started["audio_start_ms"].as_u64().unwrap()
    );
    let committed = client.until("input_audio_buffer.committed").await;
    assert_eq!(committed["item_id"], item_id.as_str());
    let transcript = client
        .until("conversation.item.input_audio_transcription.completed")
        .await;
    assert_eq!(transcript["transcript"], "hello world");

    let created = client.until("response.created").await;
    let response_id = created["response"]["id"].as_str().unwrap().to_string();

    let mut audio_bytes = 0;
    let mut transcript = String::new();
    let done = loop {
        let event = client.next().await;
        match event["type"].as_str().unwrap() {
            "response.output_audio.delta" => {
                assert_eq!(event["response_id"], response_id.as_str());
                let pcm = STANDARD.decode(event["delta"].as_str().unwrap()).unwrap();
                // 20 ms of 24 kHz PCM16.
                assert_eq!(pcm.len(), 960);
                audio_bytes += pcm.len();
            }
            "response.output_audio_transcript.delta" => {
                transcript.push_str(event["delta"].as_str().unwrap())
            }
            "response.done" => break event,
            "error" => panic!("error event: {event}"),
            _ => {}
        }
    };
    assert_eq!(transcript, "You said: hello world. Done.");
    assert_eq!(done["response"]["status"], "completed");
    assert_eq!(
        done["response"]["output"][0]["content"][0]["transcript"],
        "You said: hello world. Done."
    );
    // Two sentences × 200 ms = 400 ms = 20 frames.
    assert_eq!(audio_bytes, 20 * 960);

    let types = client.types();
    for expected in [
        "response.output_item.added",
        "response.content_part.added",
        "response.output_audio.done",
        "response.output_audio_transcript.done",
        "response.content_part.done",
        "response.output_item.done",
    ] {
        assert!(types.iter().any(|t| t == expected), "missing {expected}");
    }
    let pos = |name: &str| types.iter().position(|t| t == name).unwrap();
    assert!(pos("response.output_audio.done") < pos("response.done"));
}

#[tokio::test]
async fn barge_in_cancels_reply_and_flushes_audio() {
    let mut setup = Setup::default();
    // Real-time pacing so most reply audio is still queued when the user interrupts.
    setup.config.response.pace_lead_ms = Some(100);
    setup.tts_ms = 3000;
    let addr = start(setup).await;
    let mut client = Client::connect(addr).await;
    client.until("session.created").await;

    client.append_pcm(&tone(500)).await;
    client.append_pcm(&silence(600)).await;
    let created = client.until("response.created").await;
    let first_id = created["response"]["id"].as_str().unwrap().to_string();
    client.until("response.output_audio.delta").await;

    // User talks over the assistant for 400 ms (> 200 ms barge-in threshold).
    client.append_pcm(&tone(400)).await;
    let done = client.until("response.done").await;
    assert_eq!(done["response"]["id"], first_id.as_str());
    assert_eq!(done["response"]["status"], "cancelled");
    assert_eq!(
        done["response"]["status_details"]["reason"],
        "turn_detected"
    );

    let frames_for_first = client
        .seen
        .iter()
        .filter(|e| {
            e["type"] == "response.output_audio.delta" && e["response_id"] == first_id.as_str()
        })
        .count();
    // 6 s of reply audio would be 300 frames; pacing + cancel keeps it far below that.
    assert!(
        frames_for_first < 60,
        "sent {frames_for_first} frames before barge-in"
    );

    // Finish the new turn; a fresh response starts and the old one stays silent.
    client.append_pcm(&silence(700)).await;
    let created = client.until("response.created").await;
    let second_id = created["response"]["id"].as_str().unwrap().to_string();
    assert_ne!(second_id, first_id);
    client.until("response.output_audio.delta").await;
    client.send(json!({"type": "response.cancel"})).await;
    let done = client.until("response.done").await;
    assert_eq!(done["response"]["id"], second_id.as_str());
    assert_eq!(done["response"]["status"], "cancelled");

    tokio::time::sleep(Duration::from_millis(200)).await;
    client
        .send(json!({"type": "input_audio_buffer.clear"}))
        .await;
    client.until("input_audio_buffer.cleared").await;
    let stale = client
        .seen
        .iter()
        .skip_while(|e| e["type"] != "response.done")
        .filter(|e| {
            e["type"] == "response.output_audio.delta" && e["response_id"] == first_id.as_str()
        });
    assert_eq!(stale.count(), 0, "cancelled reply kept streaming");
}

#[tokio::test]
async fn manual_commit_and_text_items() {
    let addr = start(Setup::default()).await;
    let mut client = Client::connect(addr).await;
    client.until("session.created").await;
    client
        .send(json!({"type": "session.update", "session": {"audio": {"input": {"turn_detection": null}}}}))
        .await;
    let updated = client.until("session.updated").await;
    assert!(updated["session"]["audio"]["input"]["turn_detection"].is_null());

    client
        .send(json!({"type": "input_audio_buffer.commit", "event_id": "c0"}))
        .await;
    let error = client.next().await;
    assert_eq!(error["type"], "error");
    assert_eq!(error["error"]["code"], "input_audio_buffer_commit_empty");
    assert_eq!(error["error"]["event_id"], "c0");

    client.append_pcm(&tone(500)).await;
    client
        .send(json!({"type": "input_audio_buffer.commit"}))
        .await;
    client.until("input_audio_buffer.committed").await;
    client
        .until("conversation.item.input_audio_transcription.completed")
        .await;

    client
        .send(json!({"type": "conversation.item.create", "item": {
            "type": "message", "role": "user",
            "content": [{"type": "input_text", "text": "and also this"}]}}))
        .await;
    client.until("conversation.item.added").await;

    client
        .send(json!({"type": "response.create", "response": {"output_modalities": ["text"]}}))
        .await;
    let mut text = String::new();
    loop {
        let event = client.next().await;
        match event["type"].as_str().unwrap() {
            "response.output_text.delta" => text.push_str(event["delta"].as_str().unwrap()),
            "response.output_audio.delta" => panic!("text-only response produced audio"),
            "response.done" => {
                assert_eq!(event["response"]["status"], "completed");
                break;
            }
            _ => {}
        }
    }
    assert_eq!(text, "You said: and also this. Done.");

    client.send(json!({"type": "response.cancel"})).await;
    let error = client.until("error").await;
    assert_eq!(error["error"]["code"], "response_cancel_not_active");
}

#[tokio::test]
async fn protocol_errors_keep_the_session_open() {
    let addr = start(Setup::default()).await;
    let mut client = Client::connect(addr).await;
    client.until("session.created").await;

    for (frame, code) in [
        ("not json".to_string(), "invalid_json"),
        (json!({"type": "nope.nope"}).to_string(), "unknown_event"),
        (
            json!({"type": "input_audio_buffer.append", "audio": "@@@"}).to_string(),
            "invalid_audio",
        ),
        (
            json!({"type": "session.update", "session": {"audio": {"input": {"format": {"type": "audio/pcm", "rate": 16000}}}}}).to_string(),
            "unsupported_audio_format",
        ),
    ] {
        client.tx.send(Message::Text(frame.into())).await.unwrap();
        let event = client.next().await;
        assert_eq!(event["type"], "error");
        assert_eq!(event["error"]["code"], code);
    }
    client
        .send(json!({"type": "input_audio_buffer.clear"}))
        .await;
    client.until("input_audio_buffer.cleared").await;
}

#[tokio::test]
async fn beta_dialect_uses_beta_event_names() {
    let mut setup = Setup::default();
    setup.config.dialect = Dialect::Beta;
    let addr = start(setup).await;
    let mut client = Client::connect(addr).await;
    client.until("session.created").await;
    client
        .send(json!({"type": "conversation.item.create", "item": {
            "type": "message", "role": "user", "content": [{"type": "input_text", "text": "hi"}]}}))
        .await;
    client.until("conversation.item.created").await;
    client.send(json!({"type": "response.create"})).await;
    client.until("response.audio_transcript.delta").await;
    client.until("response.audio.delta").await;
    client.until("response.audio.done").await;
    client.until("response.done").await;
    // `response.output_item.*` is the same in both dialects; audio/text names differ.
    assert!(!client
        .types()
        .iter()
        .any(|t| t.starts_with("response.output_audio") || t.starts_with("response.output_text")));
}

#[tokio::test]
async fn bearer_token_is_enforced_when_configured() {
    let mut setup = Setup::default();
    setup.config.api_key = Some("s3cret".into());
    let addr = start(setup).await;

    let url = format!("ws://{addr}/v1/realtime");
    assert!(connect_async(url.as_str()).await.is_err());

    let mut request = url.into_client_request().unwrap();
    request
        .headers_mut()
        .insert("Authorization", "Bearer s3cret".parse().unwrap());
    let (ws, _) = connect_async(request).await.expect("authorized connect");
    let (_tx, mut rx) = ws.split();
    let first = tokio::time::timeout(Duration::from_secs(5), rx.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(first.to_text().unwrap().contains("session.created"));
}
