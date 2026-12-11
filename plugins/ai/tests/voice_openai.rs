//! Mock HTTP coverage for OpenAI-compatible voice adapters (#144 phase A).

use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::Request;
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::post;
use axum::Router;
use central_plugin_ai::voice::core::stt::{SpeechToText, SttError};
use central_plugin_ai::voice::core::stt_openai::{OpenAiStt, OpenAiSttConfig};
use central_plugin_ai::voice::core::tts::edge::EdgeTtsEngine;
use central_plugin_ai::voice::core::tts::openai::{OpenAiTtsConfig, OpenAiTtsEngine};
use central_plugin_ai::voice::core::tts::{build_voice_tts, FallbackTts, TtsEngine};
use futures_util::future::BoxFuture;
use futures_util::FutureExt;
use http_body_util::BodyExt;
use serde_json::json;
use tower::ServiceExt;

const MP3_FIXTURE: &[u8] = include_bytes!("fixtures-voice-core/sine-24k.mp3");

struct SilenceTts;

impl TtsEngine for SilenceTts {
    fn name(&self) -> &'static str {
        "silence-stub"
    }

    fn synthesize<'a>(
        &'a self,
        _text: &'a str,
        _voice: Option<&'a str>,
    ) -> BoxFuture<
        'a,
        Result<
            central_plugin_ai::voice::core::tts::TtsAudio,
            central_plugin_ai::voice::core::tts::TtsError,
        >,
    > {
        async move {
            Ok(central_plugin_ai::voice::core::tts::TtsAudio {
                samples: vec![0.0; 8],
                sample_rate: 24_000,
            })
        }
        .boxed()
    }
}

async fn read_body(request: Request) -> Bytes {
    request.into_body().collect().await.unwrap().to_bytes()
}

/// Dewey: `PLG.AIX.610.103.COR`
#[tokio::test]
async fn plg_aix_610_103_openai_stt_mock_http() {
    let app = Router::new().route(
        "/v1/audio/transcriptions",
        post(|headers: HeaderMap, request: Request| async move {
            assert_eq!(
                headers.get("authorization").and_then(|v| v.to_str().ok()),
                Some("Bearer test-stt-key")
            );
            let body = read_body(request).await;
            let text = String::from_utf8_lossy(&body);
            assert!(text.contains("name=\"file\""));
            assert!(text.contains("segment.wav"));
            assert!(text.contains("whisper-large-v3"));
            (
                StatusCode::OK,
                axum::Json(json!({"text": "hello from mock stt"})),
            )
                .into_response()
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let stt = OpenAiStt::new(OpenAiSttConfig {
        base_url: format!("http://{addr}/v1"),
        model: "whisper-large-v3".into(),
        api_key: Some("test-stt-key".into()),
    });
    let pcm: Vec<f32> = (0..1600).map(|i| (i as f32 * 0.002).sin() * 0.1).collect();
    let pcm_fail = pcm.clone();
    let text = tokio::task::spawn_blocking(move || stt.transcribe(&pcm))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(text, "hello from mock stt");
    let missing = OpenAiStt::new(OpenAiSttConfig {
        base_url: "http://127.0.0.1:1".into(),
        model: "m".into(),
        api_key: None,
    });
    let err = tokio::task::spawn_blocking(move || missing.transcribe(&pcm_fail))
        .await
        .unwrap();
    assert!(matches!(err, Err(SttError::Transcribe(_))));
}

/// Dewey: `PLG.AIX.630.104.COR`
#[tokio::test]
async fn plg_aix_630_104_openai_tts_mock_http() {
    let app = Router::new().route(
        "/v1/audio/speech",
        post(|headers: HeaderMap, request: Request| async move {
            assert_eq!(
                headers.get("authorization").and_then(|v| v.to_str().ok()),
                Some("Bearer test-tts-key")
            );
            let body = read_body(request).await;
            let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(value["input"], "Say hi.");
            assert_eq!(value["voice"], "marin");
            assert_eq!(value["response_format"], "mp3");
            (StatusCode::OK, MP3_FIXTURE).into_response()
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let engine = OpenAiTtsEngine::new(OpenAiTtsConfig {
        base_url: format!("http://{addr}/v1"),
        model: "tts-1".into(),
        voice: "alloy".into(),
        api_key: Some("test-tts-key".into()),
    });
    let audio = engine
        .synthesize_to_audio("Say hi.", Some("marin"))
        .await
        .unwrap();
    assert!(!audio.samples.is_empty());
    assert!(audio.sample_rate > 0);

    let chain = build_voice_tts(
        Arc::new(SilenceTts),
        None,
        Some(OpenAiTtsConfig {
            base_url: format!("http://{addr}/v1"),
            model: "tts-1".into(),
            voice: "alloy".into(),
            api_key: Some("test-tts-key".into()),
        }),
    );
    chain.synthesize("Say hi.", Some("marin")).await.unwrap();

    let edge_primary: Arc<dyn TtsEngine> =
        Arc::new(FallbackTts::new(Arc::new(EdgeTtsEngine::default()), None));
    let _ = build_voice_tts(edge_primary, None, None);
}
