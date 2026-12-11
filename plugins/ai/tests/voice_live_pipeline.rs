//! Live voice pipeline with mock HTTP STT/TTS and agent.

use std::collections::BTreeMap;

use axum::body::Bytes;
use axum::extract::Request;
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::post;
use axum::Router;
use central_plugin_ai::agent::provider::{
    AgentProvider, ProviderCapabilities, ProviderEvent, ProviderRequest, ProviderStream,
    ProviderWire,
};
use central_plugin_ai::voice::app::grantees::VoiceGrantees;
use central_plugin_ai::voice::app::turn_loop::{TurnError, TurnLoop, TurnLoopConfig};
use central_plugin_ai::voice::core::stt::{SpeechToText, SttError};
use central_plugin_ai::voice::core::tts::{TtsAudio, TtsEngine, TtsError};
use central_plugin_sdk::{serde_json::Value, Host, HostError, ObjectQuery, Seam, SettingValue};
use futures_util::FutureExt;
use http_body_util::BodyExt;
use serde_json::json;
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;

struct MockVoiceHost {
    stt_on: bool,
    tts_on: bool,
    stt_key: Option<String>,
    tts_key: Option<String>,
}

impl MockVoiceHost {
    fn all_on() -> Self {
        Self {
            stt_on: true,
            tts_on: true,
            stt_key: Some("test-stt-key".into()),
            tts_key: Some("test-tts-key".into()),
        }
    }
}

impl Host for MockVoiceHost {
    fn query(
        &self,
        _q: &ObjectQuery,
    ) -> Result<Vec<central_plugin_sdk::ObjectSnapshot>, HostError> {
        Ok(Vec::new())
    }

    fn secret(&self, key: &str) -> Result<Option<String>, HostError> {
        Ok(match key {
            "voice.stt.api_key" => self.stt_key.clone(),
            "voice.tts.api_key" => self.tts_key.clone(),
            _ => None,
        })
    }

    fn setting(&self, key: &str) -> Option<SettingValue> {
        if key == "model_choice" {
            return Some(SettingValue::Text("remote".into()));
        }
        None
    }

    fn contributed_grantee_enabled(&self, key: &str) -> Result<bool, HostError> {
        Ok(match key {
            "ai:voice-stt" => self.stt_on,
            "ai:voice-tts" => self.tts_on,
            _ => true,
        })
    }

    fn create_object(
        &self,
        _space_id: &str,
        _type_key: &str,
        _props: BTreeMap<String, Value>,
    ) -> Result<String, HostError> {
        Ok("msg-1".into())
    }
    fn update_properties(&self, _: &str, _: BTreeMap<String, Value>) -> Result<(), HostError> {
        Ok(())
    }
    fn object_type(&self, _: &str) -> Result<Option<String>, HostError> {
        Ok(None)
    }
    fn set_secret(&self, _: &str, _: &str) -> Result<(), HostError> {
        Ok(())
    }
    fn refresh(&self, _: Seam) {}
    fn open_panel(&self, _: &str) {}
    fn mcp_catalog(&self) -> Result<Vec<central_plugin_sdk::RegisteredMcpTool>, HostError> {
        Ok(vec![])
    }
    fn call_mcp(&self, _: &str, _: Value) -> Result<Value, HostError> {
        Ok(Value::Null)
    }
}

struct MockStt;
impl SpeechToText for MockStt {
    fn transcribe(&self, _pcm: &[f32]) -> Result<String, SttError> {
        Ok("ignored".into())
    }
}

struct MockTts;
impl TtsEngine for MockTts {
    fn name(&self) -> &'static str {
        "mock"
    }
    fn synthesize<'a>(
        &'a self,
        _text: &'a str,
        _voice: Option<&'a str>,
    ) -> futures_util::future::BoxFuture<'a, Result<TtsAudio, TtsError>> {
        async move {
            Ok(TtsAudio {
                samples: vec![0.0; 4],
                sample_rate: 24_000,
            })
        }
        .boxed()
    }
}

struct ScriptAgent(&'static str);

impl AgentProvider for ScriptAgent {
    fn wire(&self) -> ProviderWire {
        ProviderWire::OpenAiCompat
    }
    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities::default()
    }
    fn start(
        &self,
        _request: ProviderRequest,
    ) -> Result<ProviderStream, central_plugin_ai::agent::provider::ProviderError> {
        Ok(ProviderStream::from_events(vec![ProviderEvent::TextDelta(
            self.0.to_string(),
        )]))
    }
    fn cancel(&self) {}
}

async fn read_body(request: Request) -> Bytes {
    request.into_body().collect().await.unwrap().to_bytes()
}

async fn spawn_mocks() -> (String, String) {
    let stt_app = Router::new().route(
        "/v1/audio/transcriptions",
        post(|_headers: HeaderMap, request: Request| async move {
            let body = read_body(request).await;
            assert!(String::from_utf8_lossy(&body).contains("segment.wav"));
            (StatusCode::OK, axum::Json(json!({"text": "hello live"}))).into_response()
        }),
    );
    let tts_app = Router::new().route(
        "/v1/audio/speech",
        post(|_headers: HeaderMap, request: Request| async move {
            let body = read_body(request).await;
            let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(value["input"], "Hi there.");
            (
                StatusCode::OK,
                include_bytes!("fixtures-voice-core/sine-24k.mp3").to_vec(),
            )
                .into_response()
        }),
    );
    let stt_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let tts_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let stt_addr = stt_listener.local_addr().unwrap();
    let tts_addr = tts_listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(stt_listener, stt_app).await.unwrap();
    });
    tokio::spawn(async move {
        axum::serve(tts_listener, tts_app).await.unwrap();
    });
    (
        format!("http://{stt_addr}/v1"),
        format!("http://{tts_addr}/v1"),
    )
}

/// Dewey: `PLG.AIX.650.104.COR`
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn plg_aix_650_104_live_turn_mock_http() {
    let (stt_base, tts_base) = spawn_mocks().await;
    std::env::set_var("STT_BASE_URL", &stt_base);
    std::env::set_var("STT_MODEL", "whisper-1");
    std::env::set_var("TTS_BASE_URL", &tts_base);
    std::env::set_var("TTS_MODEL", "tts-1");
    std::env::set_var("TTS_VOICE", "marin");

    let host = MockVoiceHost::all_on();
    let loop_ = TurnLoop::new(TurnLoopConfig::default());
    let pcm: Vec<f32> = (0..3200)
        .map(|i| ((i as f32) * 0.002).sin() * 0.05)
        .collect();

    let engines = central_plugin_ai::voice::app::live_turn::build_live_engines(&host).unwrap();
    let stt = engines.stt.clone();
    let tts = engines.tts.clone();
    let result = loop_
        .run_utterance(
            stt.as_ref(),
            &ScriptAgent("Hi there."),
            tts.as_ref(),
            &pcm,
            VoiceGrantees::all_enabled(),
            false,
            CancellationToken::new(),
        )
        .await
        .unwrap();
    assert_eq!(result.user_text, "hello live");
    assert_eq!(result.assistant_text, "Hi there.");
}

/// Dewey: `PLG.AIX.650.105.COR`
#[tokio::test]
async fn plg_aix_650_105_live_turn_grantee_block() {
    let host = MockVoiceHost {
        stt_on: false,
        tts_on: true,
        stt_key: None,
        tts_key: None,
    };
    let grantees = VoiceGrantees::from_host(&host).unwrap();
    let loop_ = TurnLoop::new(TurnLoopConfig::default());
    let err = loop_
        .run_utterance(
            &MockStt,
            &ScriptAgent("nope"),
            &MockTts,
            &[],
            grantees,
            false,
            CancellationToken::new(),
        )
        .await;
    assert!(matches!(err, Err(TurnError::Blocked(_))));
}
