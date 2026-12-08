//! Dewey: `VC.LX.SP.002.001` — whisper-rs STT.
//!
//! `whisper-rs` sits behind the optional `whisper` feature so default builds
//! need neither cmake nor a C++ toolchain. Without it, [`WhisperStt::new`]
//! returns [`SttError::NotCompiled`].
//!
//! Feature instances (acceleration backends):
//! - `cpu` → `VC.LX.SP.002.001-001`
//! - `cuda` → `VC.LX.SP.002.001-002`
//! - `vulkan` → `VC.LX.SP.002.001-003`
//! - `metal` → `VC.AP.SP.002.001-004` (Apple platform address)

use std::path::PathBuf;

/// Which whisper-rs backend this build selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SttBackend {
    Cpu,
    Cuda,
    Vulkan,
    Metal,
}

impl SttBackend {
    /// Resolve the compiled backend from cargo features.
    pub fn compiled() -> Self {
        // GPU features are additive on top of default `cpu`; prefer the GPU
        // instance when one is enabled.
        if cfg!(feature = "cuda") {
            SttBackend::Cuda
        } else if cfg!(feature = "vulkan") {
            SttBackend::Vulkan
        } else if cfg!(feature = "metal") {
            SttBackend::Metal
        } else {
            SttBackend::Cpu
        }
    }

    pub fn uses_gpu(self) -> bool {
        match self {
            SttBackend::Cpu => false,
            SttBackend::Cuda | SttBackend::Vulkan | SttBackend::Metal => true,
        }
    }

    /// Dewey instance address for this backend.
    pub fn dewey_code(self) -> &'static str {
        match self {
            SttBackend::Cpu => "VC.LX.SP.002.001-001",
            SttBackend::Cuda => "VC.LX.SP.002.001-002",
            SttBackend::Vulkan => "VC.LX.SP.002.001-003",
            SttBackend::Metal => "VC.AP.SP.002.001-004",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SttError {
    #[error("whisper STT not compiled in; rebuild with `--features whisper`")]
    NotCompiled,
    #[error("whisper model load failed: {0}")]
    Model(String),
    #[error("transcription failed: {0}")]
    Transcribe(String),
}

/// Blocking speech-to-text over 16 kHz mono PCM. Callers run it on a
/// blocking thread (`tokio::task::spawn_blocking`).
pub trait SpeechToText: Send + Sync {
    fn transcribe(&self, pcm_16k: &[f32]) -> Result<String, SttError>;
}

/// Whisper settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhisperConfig {
    /// Path to a ggml model, e.g. `ggml-base.en.bin`.
    pub model_path: PathBuf,
    /// ISO language code, or `None` for auto-detect.
    pub language: Option<String>,
    pub threads: usize,
}

impl WhisperConfig {
    pub fn new(model_path: impl Into<PathBuf>) -> Self {
        Self {
            model_path: model_path.into(),
            language: Some("en".into()),
            threads: std::thread::available_parallelism()
                .map(|n| n.get().min(8))
                .unwrap_or(4),
        }
    }
}

/// Whisper STT engine (`whisper` feature).
pub struct WhisperStt {
    #[cfg(feature = "whisper")]
    ctx: whisper_rs::WhisperContext,
    #[cfg(feature = "whisper")]
    config: WhisperConfig,
}

impl std::fmt::Debug for WhisperStt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WhisperStt")
            .field("backend", &SttBackend::compiled())
            .finish()
    }
}

#[cfg(not(feature = "whisper"))]
impl WhisperStt {
    pub fn new(_config: WhisperConfig) -> Result<Self, SttError> {
        Err(SttError::NotCompiled)
    }
}

#[cfg(not(feature = "whisper"))]
impl SpeechToText for WhisperStt {
    fn transcribe(&self, _pcm_16k: &[f32]) -> Result<String, SttError> {
        Err(SttError::NotCompiled)
    }
}

#[cfg(feature = "whisper")]
impl WhisperStt {
    pub fn new(config: WhisperConfig) -> Result<Self, SttError> {
        // Without a whisper-rs log backend feature this drops whisper.cpp / GGML
        // stderr chatter (per-token debug lines in debug builds).
        whisper_rs::install_logging_hooks();
        let mut params = whisper_rs::WhisperContextParameters::default();
        params.use_gpu(SttBackend::compiled().uses_gpu());
        let path = config
            .model_path
            .to_str()
            .ok_or_else(|| SttError::Model("model path is not UTF-8".into()))?;
        let ctx = whisper_rs::WhisperContext::new_with_params(path, params)
            .map_err(|e| SttError::Model(e.to_string()))?;
        Ok(Self { ctx, config })
    }
}

#[cfg(feature = "whisper")]
impl SpeechToText for WhisperStt {
    fn transcribe(&self, pcm_16k: &[f32]) -> Result<String, SttError> {
        use whisper_rs::{FullParams, SamplingStrategy};

        let mut state = self
            .ctx
            .create_state()
            .map_err(|e| SttError::Transcribe(e.to_string()))?;
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_language(self.config.language.as_deref());
        params.set_n_threads(self.config.threads as i32);
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_suppress_blank(true);
        params.set_single_segment(true);
        state
            .full(params, pcm_16k)
            .map_err(|e| SttError::Transcribe(e.to_string()))?;
        let mut text = String::new();
        for segment in state.as_iter() {
            let piece = segment
                .to_str_lossy()
                .map_err(|e| SttError::Transcribe(e.to_string()))?;
            text.push_str(&piece);
        }
        Ok(text.trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_build_backend_is_cpu() {
        if !cfg!(any(feature = "cuda", feature = "vulkan", feature = "metal")) {
            assert_eq!(SttBackend::compiled(), SttBackend::Cpu);
            assert_eq!(SttBackend::compiled().dewey_code(), "VC.LX.SP.002.001-001");
        }
    }

    #[cfg(not(feature = "whisper"))]
    #[test]
    fn whisper_reports_not_compiled() {
        assert!(matches!(
            WhisperStt::new(WhisperConfig::new("model.bin")),
            Err(SttError::NotCompiled)
        ));
    }

    /// Edge TTS → MP3 decode → 16 kHz → Whisper. Needs network and a model:
    /// `WHISPER_TEST_MODEL=ggml-tiny.en.bin cargo test -p voice-core --features whisper -- --ignored whisper_live`
    #[cfg(feature = "whisper")]
    #[tokio::test]
    #[ignore = "needs network (Edge TTS) and WHISPER_TEST_MODEL"]
    async fn whisper_live_transcribes_edge_speech() {
        use crate::audio::PIPELINE_SAMPLE_RATE;
        use crate::tts::edge::EdgeTtsEngine;
        use crate::tts::TtsEngine;

        let model = std::env::var("WHISPER_TEST_MODEL").expect("set WHISPER_TEST_MODEL");
        let audio = EdgeTtsEngine::default()
            .synthesize("The quick brown fox jumps over the lazy dog.", None)
            .await
            .unwrap();
        let pcm_16k = audio.resampled_to(PIPELINE_SAMPLE_RATE).unwrap();
        let stt = WhisperStt::new(WhisperConfig::new(model)).unwrap();
        let text = stt.transcribe(&pcm_16k).unwrap().to_lowercase();
        assert!(text.contains("quick brown fox"), "transcript: {text}");
    }

    #[cfg(feature = "whisper")]
    #[test]
    fn whisper_reports_missing_model() {
        assert!(matches!(
            WhisperStt::new(WhisperConfig::new("/nonexistent/ggml.bin")),
            Err(SttError::Model(_))
        ));
    }
}
