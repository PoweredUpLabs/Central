//! Dewey: `VC.LX.SP.003.002` — Edge TTS via `msedge-tts` (primary).
//!
//! Uses the crate's default blocking client on a `spawn_blocking` thread (one
//! WebSocket per sentence) so no second async runtime stack is pulled in.
//! Edge returns 24 kHz mono MP3, decoded with symphonia (`VC.LX.SP.001.002`).

use futures_util::future::BoxFuture;
use futures_util::FutureExt;
use msedge_tts::tts::client::connect;
use msedge_tts::tts::SpeechConfig;

use crate::voice::core::audio::mp3::decode_mp3;
use crate::voice::core::tts::{TtsAudio, TtsEngine, TtsError};

pub const DEFAULT_EDGE_VOICE: &str = "en-US-AriaNeural";
pub const EDGE_AUDIO_FORMAT: &str = "audio-24khz-48kbitrate-mono-mp3";

/// Microsoft Edge Read Aloud TTS backend.
#[derive(Debug, Clone)]
pub struct EdgeTtsEngine {
    pub voice: String,
    /// Percent change, e.g. `10` for +10%.
    pub rate: i32,
    /// Hz change.
    pub pitch: i32,
    pub volume: i32,
}

impl Default for EdgeTtsEngine {
    fn default() -> Self {
        Self::new(DEFAULT_EDGE_VOICE)
    }
}

impl EdgeTtsEngine {
    pub fn new(voice: impl Into<String>) -> Self {
        Self {
            voice: voice.into(),
            rate: 0,
            pitch: 0,
            volume: 0,
        }
    }

    /// Realtime clients send OpenAI voice ids (`alloy`, `marin`); only names
    /// that look like Edge voices (`en-US-AriaNeural`) override the default.
    pub fn resolve_voice<'a>(&'a self, requested: Option<&'a str>) -> &'a str {
        match requested {
            Some(v) if is_edge_voice_name(v) => v,
            _ => &self.voice,
        }
    }

    fn speech_config(&self, voice: &str) -> SpeechConfig {
        SpeechConfig {
            voice_name: voice.to_string(),
            audio_format: EDGE_AUDIO_FORMAT.to_string(),
            pitch: self.pitch,
            rate: self.rate,
            volume: self.volume,
        }
    }
}

pub fn is_edge_voice_name(voice: &str) -> bool {
    voice.ends_with("Neural")
        && voice.split('-').count() >= 3
        && voice.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// `msedge-tts` interpolates text into SSML verbatim; escape markup.
pub fn escape_ssml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

impl TtsEngine for EdgeTtsEngine {
    fn name(&self) -> &'static str {
        "edge"
    }

    fn synthesize<'a>(
        &'a self,
        text: &'a str,
        voice: Option<&'a str>,
    ) -> BoxFuture<'a, Result<TtsAudio, TtsError>> {
        let config = self.speech_config(self.resolve_voice(voice));
        let ssml_text = escape_ssml(text);
        async move {
            let mp3 = tokio::task::spawn_blocking(move || {
                let mut client = connect().map_err(|e| TtsError::Request(e.to_string()))?;
                client
                    .synthesize(&ssml_text, &config)
                    .map(|audio| audio.audio_bytes)
                    .map_err(|e| TtsError::Request(e.to_string()))
            })
            .await
            .map_err(|e| TtsError::Request(format!("edge worker: {e}")))??;
            if mp3.is_empty() {
                return Err(TtsError::Empty);
            }
            let decoded = decode_mp3(&mp3)?;
            Ok(TtsAudio {
                samples: decoded.samples,
                sample_rate: decoded.sample_rate,
            })
        }
        .boxed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_markup() {
        assert_eq!(
            escape_ssml("a < b & \"c\" > d's"),
            "a &lt; b &amp; &quot;c&quot; &gt; d&apos;s"
        );
    }

    #[test]
    fn maps_openai_voice_ids_to_default() {
        let edge = EdgeTtsEngine::default();
        assert_eq!(edge.resolve_voice(Some("alloy")), DEFAULT_EDGE_VOICE);
        assert_eq!(edge.resolve_voice(None), DEFAULT_EDGE_VOICE);
        assert_eq!(
            edge.resolve_voice(Some("en-GB-SoniaNeural")),
            "en-GB-SoniaNeural"
        );
        assert_eq!(
            edge.resolve_voice(Some("x'/><evil-Neural")),
            DEFAULT_EDGE_VOICE
        );
    }

    /// Live network smoke test: `cargo test -p voice-core -- --ignored edge_live`.
    #[tokio::test]
    #[ignore = "needs network access to speech.platform.bing.com"]
    async fn edge_live_synthesizes_24khz() {
        let audio = EdgeTtsEngine::default()
            .synthesize("Hello from poweredup voice.", None)
            .await
            .unwrap();
        assert_eq!(audio.sample_rate, 24_000);
        assert!(audio.samples.len() > 12_000);
    }
}
