//! Dewey: `VC.LX.SP.003.001` — TTS engine trait.
//!
//! Submodules:
//! - [`edge`]: Dewey `VC.LX.SP.003.002` (primary)
//! - [`piper`]: Dewey `VC.LX.SP.003.003` (offline fallback)

use std::sync::Arc;

use futures_util::future::BoxFuture;
use futures_util::FutureExt;

use crate::voice::core::audio::resample::resample;
use crate::voice::core::audio::AudioError;

pub mod edge;
pub mod openai;
pub mod piper;

use openai::{openai_tts_config_from_env, OpenAiTtsConfig, OpenAiTtsEngine};

#[derive(Debug, thiserror::Error)]
pub enum TtsError {
    #[error("TTS request failed: {0}")]
    Request(String),
    #[error("TTS audio decode failed: {0}")]
    Audio(#[from] AudioError),
    #[error("TTS process failed: {0}")]
    Process(String),
    #[error("TTS returned no audio")]
    Empty,
}

/// Synthesized mono PCM at the engine's native rate.
#[derive(Debug, Clone, PartialEq)]
pub struct TtsAudio {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

impl TtsAudio {
    /// Convert to `rate` Hz (no-op when already there).
    pub fn resampled_to(self, rate: u32) -> Result<Vec<f32>, AudioError> {
        if self.sample_rate == rate {
            return Ok(self.samples);
        }
        resample(&self.samples, self.sample_rate, rate)
    }
}

/// Text-to-speech backend. Object-safe so engines can be chosen at runtime.
pub trait TtsEngine: Send + Sync {
    fn name(&self) -> &'static str;

    /// Synthesize one sentence. `voice` is an engine-specific override.
    fn synthesize<'a>(
        &'a self,
        text: &'a str,
        voice: Option<&'a str>,
    ) -> BoxFuture<'a, Result<TtsAudio, TtsError>>;
}

/// Tries `primary` (Edge), then `fallback` (Piper) when the primary fails.
pub struct FallbackTts {
    primary: Arc<dyn TtsEngine>,
    fallback: Option<Arc<dyn TtsEngine>>,
}

impl FallbackTts {
    pub fn new(primary: Arc<dyn TtsEngine>, fallback: Option<Arc<dyn TtsEngine>>) -> Self {
        Self { primary, fallback }
    }
}

/// Edge → Piper chain, optionally prefixed with OpenAI HTTP TTS.
pub fn build_voice_tts(
    edge: Arc<dyn TtsEngine>,
    piper: Option<Arc<dyn TtsEngine>>,
    openai_tts: Option<OpenAiTtsConfig>,
) -> Arc<dyn TtsEngine> {
    let edge_chain: Arc<dyn TtsEngine> = Arc::new(FallbackTts::new(edge, piper));
    let openai_tts = openai_tts.or_else(openai_tts_config_from_env);
    if let Some(config) = openai_tts {
        let openai = Arc::new(OpenAiTtsEngine::new(config));
        Arc::new(FallbackTts::new(openai, Some(edge_chain)))
    } else {
        edge_chain
    }
}

impl TtsEngine for FallbackTts {
    fn name(&self) -> &'static str {
        "fallback"
    }

    fn synthesize<'a>(
        &'a self,
        text: &'a str,
        voice: Option<&'a str>,
    ) -> BoxFuture<'a, Result<TtsAudio, TtsError>> {
        async move {
            match self.primary.synthesize(text, voice).await {
                Ok(audio) => Ok(audio),
                Err(primary_err) => {
                    let Some(fallback) = &self.fallback else {
                        return Err(primary_err);
                    };
                    tracing::warn!(
                        primary = self.primary.name(),
                        fallback = fallback.name(),
                        error = %primary_err,
                        "primary TTS failed; using fallback"
                    );
                    // The primary's voice name is engine-specific; let the fallback use its own.
                    fallback.synthesize(text, None).await
                }
            }
        }
        .boxed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Fixed {
        ok: bool,
        calls: AtomicUsize,
    }

    impl TtsEngine for Fixed {
        fn name(&self) -> &'static str {
            "fixed"
        }

        fn synthesize<'a>(
            &'a self,
            _text: &'a str,
            _voice: Option<&'a str>,
        ) -> BoxFuture<'a, Result<TtsAudio, TtsError>> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let ok = self.ok;
            async move {
                if ok {
                    Ok(TtsAudio {
                        samples: vec![0.0; 10],
                        sample_rate: 24_000,
                    })
                } else {
                    Err(TtsError::Request("offline".into()))
                }
            }
            .boxed()
        }
    }

    fn engine(ok: bool) -> Arc<Fixed> {
        Arc::new(Fixed {
            ok,
            calls: AtomicUsize::new(0),
        })
    }

    #[tokio::test]
    async fn uses_fallback_only_on_failure() {
        let (primary, fallback) = (engine(true), engine(true));
        let tts = FallbackTts::new(primary.clone(), Some(fallback.clone()));
        tts.synthesize("hi", None).await.unwrap();
        assert_eq!(primary.calls.load(Ordering::SeqCst), 1);
        assert_eq!(fallback.calls.load(Ordering::SeqCst), 0);

        let (primary, fallback) = (engine(false), engine(true));
        let tts = FallbackTts::new(primary.clone(), Some(fallback.clone()));
        tts.synthesize("hi", None).await.unwrap();
        assert_eq!(fallback.calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn without_fallback_returns_primary_error() {
        let tts = FallbackTts::new(engine(false), None);
        assert!(tts.synthesize("hi", None).await.is_err());
    }

    #[test]
    fn resampled_to_converts_rate() {
        let audio = TtsAudio {
            samples: vec![0.0; 22_050],
            sample_rate: 22_050,
        };
        // rubato rounds `len * ratio` up with an f64 ratio, so allow one extra sample.
        let len = audio.resampled_to(24_000).unwrap().len();
        assert!((24_000..=24_001).contains(&len), "{len}");
    }
}
