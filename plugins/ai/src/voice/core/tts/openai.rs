//! Dewey: `PLG.AIX.630.104.COR` — OpenAI-compatible HTTP text-to-speech.
//!
//! `POST /v1/audio/speech` with JSON body; decodes MP3 via symphonia.

use futures_util::future::BoxFuture;
use futures_util::FutureExt;
use serde::Serialize;

use crate::voice::core::audio::mp3::decode_mp3;
use crate::voice::core::tts::{TtsAudio, TtsEngine, TtsError};

pub const DEFAULT_OPENAI_TTS_MODEL: &str = "tts-1";
pub const DEFAULT_OPENAI_TTS_VOICE: &str = "alloy";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenAiTtsConfig {
    pub base_url: String,
    pub model: String,
    pub voice: String,
    pub api_key: Option<String>,
}

impl OpenAiTtsConfig {
    pub fn speech_url(&self) -> String {
        let base = self.base_url.trim_end_matches('/');
        format!("{base}/audio/speech")
    }
}

/// When `TTS_BASE_URL` is set; model defaults to `tts-1`, voice to `alloy`.
pub fn openai_tts_config_from_env() -> Option<OpenAiTtsConfig> {
    let base_url = std::env::var("TTS_BASE_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())?;
    let model = std::env::var("TTS_MODEL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_OPENAI_TTS_MODEL.into());
    let voice = std::env::var("TTS_VOICE")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_OPENAI_TTS_VOICE.into());
    let api_key = std::env::var("TTS_API_KEY")
        .ok()
        .filter(|v| !v.trim().is_empty());
    Some(OpenAiTtsConfig {
        base_url: base_url.trim().to_string(),
        model,
        voice,
        api_key,
    })
}

#[derive(Debug, Clone, Serialize)]
struct SpeechRequest<'a> {
    model: &'a str,
    input: &'a str,
    voice: &'a str,
    response_format: &'static str,
}

pub struct OpenAiTtsEngine {
    config: OpenAiTtsConfig,
    client: reqwest::Client,
}

impl std::fmt::Debug for OpenAiTtsEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenAiTtsEngine")
            .field("base_url", &self.config.base_url)
            .field("model", &self.config.model)
            .field("voice", &self.config.voice)
            .field("has_api_key", &self.config.api_key.is_some())
            .finish()
    }
}

impl OpenAiTtsEngine {
    pub fn new(config: OpenAiTtsConfig) -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(120))
            .build()
            .expect("reqwest client");
        Self { config, client }
    }

    pub fn config(&self) -> &OpenAiTtsConfig {
        &self.config
    }

    fn resolve_voice<'a>(&'a self, requested: Option<&'a str>) -> &'a str {
        requested
            .filter(|v| !v.trim().is_empty())
            .unwrap_or(&self.config.voice)
    }

    pub async fn synthesize_to_audio(
        &self,
        text: &str,
        voice: Option<&str>,
    ) -> Result<TtsAudio, TtsError> {
        let voice = self.resolve_voice(voice);
        let body = SpeechRequest {
            model: &self.config.model,
            input: text,
            voice,
            response_format: "mp3",
        };
        let mut request = self
            .client
            .post(self.config.speech_url())
            .header("Content-Type", "application/json")
            .json(&body);
        if let Some(key) = &self.config.api_key {
            request = request.header("Authorization", format!("Bearer {key}"));
        }
        let response = request
            .send()
            .await
            .map_err(|e| TtsError::Request(e.to_string()))?;
        let status = response.status();
        let bytes = response
            .bytes()
            .await
            .map_err(|e| TtsError::Request(e.to_string()))?;
        if !status.is_success() {
            let detail = String::from_utf8_lossy(&bytes);
            return Err(TtsError::Request(format!(
                "HTTP {}: {detail}",
                status.as_u16()
            )));
        }
        if bytes.is_empty() {
            return Err(TtsError::Empty);
        }
        let decoded = decode_mp3(&bytes)?;
        Ok(TtsAudio {
            samples: decoded.samples,
            sample_rate: decoded.sample_rate,
        })
    }
}

impl TtsEngine for OpenAiTtsEngine {
    fn name(&self) -> &'static str {
        "openai-http"
    }

    fn synthesize<'a>(
        &'a self,
        text: &'a str,
        voice: Option<&'a str>,
    ) -> BoxFuture<'a, Result<TtsAudio, TtsError>> {
        async move { self.synthesize_to_audio(text, voice).await }.boxed()
    }
}
