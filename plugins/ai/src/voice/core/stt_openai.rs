//! Dewey: `PLG.AIX.610.103.COR` — OpenAI-compatible HTTP speech-to-text.
//!
//! Uploads a mono 16 kHz WAV segment to `POST /v1/audio/transcriptions`.

use std::time::Duration;

use crate::voice::core::audio::pcm::f32_to_pcm16_le;
use crate::voice::core::audio::PIPELINE_SAMPLE_RATE;
use crate::voice::core::stt::{SpeechToText, SttError};

pub const DEFAULT_OPENAI_STT_MODEL: &str = "whisper-1";

/// Remote STT endpoint configuration (non-secrets may also live in `voice.env`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenAiSttConfig {
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
}

impl OpenAiSttConfig {
    pub fn transcribe_url(&self) -> String {
        let base = self.base_url.trim_end_matches('/');
        format!("{base}/audio/transcriptions")
    }
}

/// Build config when `STT_BASE_URL` and `STT_MODEL` are set (`STT_API_KEY` optional).
pub fn openai_stt_config_from_env() -> Option<OpenAiSttConfig> {
    let base_url = std::env::var("STT_BASE_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())?;
    let model = std::env::var("STT_MODEL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_OPENAI_STT_MODEL.into());
    let api_key = std::env::var("STT_API_KEY")
        .ok()
        .filter(|v| !v.trim().is_empty());
    Some(OpenAiSttConfig {
        base_url: base_url.trim().to_string(),
        model,
        api_key,
    })
}

pub struct OpenAiStt {
    config: OpenAiSttConfig,
    agent: ureq::Agent,
}

impl std::fmt::Debug for OpenAiStt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenAiStt")
            .field("base_url", &self.config.base_url)
            .field("model", &self.config.model)
            .field("has_api_key", &self.config.api_key.is_some())
            .finish()
    }
}

impl OpenAiStt {
    pub fn new(config: OpenAiSttConfig) -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(30))
            .timeout_read(Duration::from_secs(120))
            .build();
        Self { config, agent }
    }

    pub fn config(&self) -> &OpenAiSttConfig {
        &self.config
    }

    pub fn encode_pcm16_wav(pcm_16k: &[f32], sample_rate: u32) -> Vec<u8> {
        let pcm_bytes = f32_to_pcm16_le(pcm_16k);
        wav_from_pcm16_le(&pcm_bytes, sample_rate, 1)
    }

    fn post_transcription(&self, wav: &[u8]) -> Result<String, SttError> {
        let url = self.config.transcribe_url();
        let boundary = "----CentralOpenAiSttBoundary7MA4YWxk";
        let mut body = Vec::new();
        append_multipart_file(&mut body, boundary, "file", "segment.wav", "audio/wav", wav);
        append_multipart_field(&mut body, boundary, "model", &self.config.model);
        body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());

        let mut request = self.agent.post(&url).set(
            "Content-Type",
            &format!("multipart/form-data; boundary={boundary}"),
        );
        if let Some(key) = &self.config.api_key {
            request = request.set("Authorization", &format!("Bearer {key}"));
        }
        let response = request
            .send_bytes(&body)
            .map_err(|e| SttError::Transcribe(e.to_string()))?;
        let status = response.status();
        let text = response
            .into_string()
            .map_err(|e| SttError::Transcribe(e.to_string()))?;
        if !(200..300).contains(&status) {
            return Err(SttError::Transcribe(format!("HTTP {status}: {text}")));
        }
        parse_transcription_json(&text).map_err(|e| SttError::Transcribe(e))
    }
}

impl SpeechToText for OpenAiStt {
    fn transcribe(&self, pcm_16k: &[f32]) -> Result<String, SttError> {
        let wav = Self::encode_pcm16_wav(pcm_16k, PIPELINE_SAMPLE_RATE);
        self.post_transcription(&wav)
    }
}

pub fn parse_transcription_json(body: &str) -> Result<String, String> {
    let value: serde_json::Value =
        serde_json::from_str(body).map_err(|e| format!("invalid JSON: {e}"))?;
    if let Some(text) = value.get("text").and_then(|t| t.as_str()) {
        return Ok(text.trim().to_string());
    }
    if let Some(err) = value
        .get("error")
        .and_then(|e| e.get("message"))
        .and_then(|m| m.as_str())
    {
        return Err(err.to_string());
    }
    Err("response missing `text`".into())
}

fn wav_from_pcm16_le(pcm: &[u8], sample_rate: u32, channels: u16) -> Vec<u8> {
    let data_len = pcm.len() as u32;
    let byte_rate = sample_rate * u32::from(channels) * 2;
    let block_align = channels * 2;
    let riff_size = 36 + data_len;
    let mut out = Vec::with_capacity(44 + pcm.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.extend_from_slice(pcm);
    out
}

fn append_multipart_field(body: &mut Vec<u8>, boundary: &str, name: &str, value: &str) {
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(
        format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(),
    );
    body.extend_from_slice(value.as_bytes());
    body.extend_from_slice(b"\r\n");
}

fn append_multipart_file(
    body: &mut Vec<u8>,
    boundary: &str,
    field: &str,
    filename: &str,
    content_type: &str,
    bytes: &[u8],
) {
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(
        format!("Content-Disposition: form-data; name=\"{field}\"; filename=\"{filename}\"\r\n")
            .as_bytes(),
    );
    body.extend_from_slice(format!("Content-Type: {content_type}\r\n\r\n").as_bytes());
    body.extend_from_slice(bytes);
    body.extend_from_slice(b"\r\n");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_matches_pcm_length() {
        let pcm = f32_to_pcm16_le(&[0.0, 0.5, -0.5]);
        let wav = wav_from_pcm16_le(&pcm, 16_000, 1);
        assert!(wav.starts_with(b"RIFF"));
        assert!(wav.windows(4).any(|w| w == b"data"));
        assert_eq!(&wav[44..], pcm);
    }

    #[test]
    fn parses_transcription_text_field() {
        assert_eq!(
            parse_transcription_json(r#"{"text":"  hello  "}"#).unwrap(),
            "hello"
        );
        assert!(parse_transcription_json(r#"{"error":{"message":"nope"}}"#)
            .unwrap_err()
            .contains("nope"));
    }
}
