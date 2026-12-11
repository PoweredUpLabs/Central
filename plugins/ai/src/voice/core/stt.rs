//! Dewey: `VC.LX.SP.002.001` — whisper-rs STT.
//!
//! `whisper-rs` sits behind the optional `whisper` feature so default builds
//! need neither cmake nor a C++ toolchain. Without it, [`WhisperStt::new`]
//! returns [`SttError::NotCompiled`].
//!
//! ## Acceleration (compile-time + runtime)
//!
//! The **GGML backend** (CPU vs CUDA vs Vulkan vs Metal) is selected at **build**
//! time via Cargo features (`cpu`, `cuda`, `vulkan`, `metal`). Only one GPU
//! backend can be linked per binary. On Linux with an NVIDIA GPU, prefer
//! `--features whisper,cuda`; on Linux/Windows with Vulkan, `--features whisper,vulkan`.
//!
//! **Runtime** control (when `whisper` is enabled):
//!
//! | Variable | Meaning |
//! |----------|---------|
//! | `WHISPER_USE_GPU` | `auto` (default), `true`/`1`, or `false`/`0`. When true/auto and the build includes a GPU backend, Whisper tries GPU first and **falls back to CPU** if initialization fails. When false, CPU only. |
//! | `WHISPER_GPU_BACKEND` | Optional sanity check: `cpu`, `cuda`, `vulkan`, or `metal`. Must match the Cargo feature used at build time (except `cpu`, which always matches). |
//! | `WHISPER_GPU_DEVICE` | CUDA/Vulkan device index (default `0`). |
//!
//! Feature instances (Dewey):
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

    pub fn as_str(self) -> &'static str {
        match self {
            SttBackend::Cpu => "cpu",
            SttBackend::Cuda => "cuda",
            SttBackend::Vulkan => "vulkan",
            SttBackend::Metal => "metal",
        }
    }

    /// Parse `WHISPER_GPU_BACKEND` (case-insensitive).
    pub fn parse_env(raw: &str) -> Result<Self, SttConfigError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "auto" => Ok(SttBackend::compiled()),
            "cpu" => Ok(SttBackend::Cpu),
            "cuda" | "nvidia" => Ok(SttBackend::Cuda),
            "vulkan" | "vk" => Ok(SttBackend::Vulkan),
            "metal" => Ok(SttBackend::Metal),
            other => Err(SttConfigError::UnknownGpuBackend {
                value: other.to_string(),
            }),
        }
    }

    /// Returns an error when `requested` does not match what this binary was built with.
    pub fn ensure_compiled(requested: Self) -> Result<(), SttConfigError> {
        let compiled = Self::compiled();
        if requested == SttBackend::Cpu || requested == compiled {
            return Ok(());
        }
        Err(SttConfigError::GpuBackendMismatch {
            requested: requested.as_str().into(),
            compiled: compiled.as_str().into(),
        })
    }
}

/// Parse `WHISPER_GPU_DEVICE` (non-negative integer).
pub fn parse_whisper_gpu_device(raw: &str) -> Result<i32, SttConfigError> {
    let value: i32 = raw
        .trim()
        .parse::<i32>()
        .map_err(
            |e: std::num::ParseIntError| SttConfigError::InvalidGpuDevice {
                value: raw.to_string(),
                reason: e.to_string(),
            },
        )?;
    if value < 0 {
        return Err(SttConfigError::InvalidGpuDevice {
            value: raw.to_string(),
            reason: "must be >= 0".into(),
        });
    }
    Ok(value)
}

/// Runtime GPU toggle from `WHISPER_USE_GPU`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WhisperUseGpu {
    /// Try GPU when the build includes a GPU backend; fall back to CPU on failure.
    #[default]
    Auto,
    /// Never use GPU (`use_gpu(false)`).
    Off,
    /// Try GPU when compiled in; fall back to CPU on failure (same as `Auto` today).
    On,
}

impl WhisperUseGpu {
    /// Parse `WHISPER_USE_GPU`. Empty string → [`WhisperUseGpu::Auto`].
    pub fn parse_env(raw: &str) -> Result<Self, SttConfigError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "auto" => Ok(WhisperUseGpu::Auto),
            "1" | "true" | "yes" | "on" => Ok(WhisperUseGpu::On),
            "0" | "false" | "no" | "off" => Ok(WhisperUseGpu::Off),
            other => Err(SttConfigError::InvalidUseGpu {
                value: other.to_string(),
            }),
        }
    }

    /// Whether Whisper should attempt GPU for this build.
    pub fn should_try_gpu(self, compiled: SttBackend) -> bool {
        match self {
            WhisperUseGpu::Off => false,
            WhisperUseGpu::Auto | WhisperUseGpu::On => compiled.uses_gpu(),
        }
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SttConfigError {
    #[error("invalid WHISPER_USE_GPU={value:?}: expected auto, true, or false")]
    InvalidUseGpu { value: String },
    #[error("invalid WHISPER_GPU_BACKEND={value:?}: expected cpu, cuda, vulkan, or metal")]
    UnknownGpuBackend { value: String },
    #[error(
        "WHISPER_GPU_BACKEND={requested} but this binary was built with `{compiled}`; \
         rebuild with `--features whisper,{requested}`"
    )]
    GpuBackendMismatch { requested: String, compiled: String },
    #[error("invalid WHISPER_GPU_DEVICE={value:?}: {reason}")]
    InvalidGpuDevice { value: String, reason: String },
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

    /// Active whisper-rs backend after init (`None` for non-Whisper engines).
    fn whisper_active_backend(&self) -> Option<SttBackend> {
        None
    }
}

/// Whisper settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhisperConfig {
    /// Path to a ggml model, e.g. `ggml-base.en.bin`.
    pub model_path: PathBuf,
    /// ISO language code, or `None` for auto-detect.
    pub language: Option<String>,
    pub threads: usize,
    /// Runtime GPU policy (`WHISPER_USE_GPU`).
    pub use_gpu: WhisperUseGpu,
    /// Optional `WHISPER_GPU_BACKEND` check before load.
    pub gpu_backend_check: Option<SttBackend>,
    /// CUDA/Vulkan device index (`WHISPER_GPU_DEVICE`, default 0).
    pub gpu_device: i32,
}

impl WhisperConfig {
    pub fn new(model_path: impl Into<PathBuf>) -> Self {
        Self {
            model_path: model_path.into(),
            language: Some("en".into()),
            threads: std::thread::available_parallelism()
                .map(|n| n.get().min(8))
                .unwrap_or(4),
            use_gpu: WhisperUseGpu::Auto,
            gpu_backend_check: None,
            gpu_device: 0,
        }
    }
}

/// Whisper STT engine (`whisper` feature).
pub struct WhisperStt {
    #[cfg(feature = "whisper")]
    ctx: whisper_rs::WhisperContext,
    #[cfg(feature = "whisper")]
    config: WhisperConfig,
    #[cfg(feature = "whisper")]
    active_backend: SttBackend,
}

impl std::fmt::Debug for WhisperStt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let active = SpeechToText::whisper_active_backend(self).unwrap_or(SttBackend::Cpu);
        f.debug_struct("WhisperStt")
            .field("compiled", &SttBackend::compiled())
            .field("active_backend", &active)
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
        if let Some(requested) = config.gpu_backend_check {
            SttBackend::ensure_compiled(requested).map_err(|e| SttError::Model(e.to_string()))?;
        }
        whisper_rs::install_logging_hooks();
        let path = config
            .model_path
            .to_str()
            .ok_or_else(|| SttError::Model("model path is not UTF-8".into()))?;
        let compiled = SttBackend::compiled();
        let (ctx, active_backend) = open_whisper_context(path, &config, compiled)?;
        if active_backend != compiled && compiled.uses_gpu() {
            tracing::warn!(
                compiled = compiled.as_str(),
                active = active_backend.as_str(),
                "whisper GPU init failed; using CPU inference"
            );
        } else if active_backend.uses_gpu() {
            tracing::info!(
                backend = active_backend.as_str(),
                device = config.gpu_device,
                "whisper STT using GPU acceleration"
            );
        }
        Ok(Self {
            ctx,
            config,
            active_backend,
        })
    }

    pub fn active_backend(&self) -> SttBackend {
        self.active_backend
    }
}

#[cfg(feature = "whisper")]
fn open_whisper_context(
    path: &str,
    config: &WhisperConfig,
    compiled: SttBackend,
) -> Result<(whisper_rs::WhisperContext, SttBackend), SttError> {
    use whisper_rs::WhisperContextParameters;

    let try_gpu = config.use_gpu.should_try_gpu(compiled);
    if try_gpu {
        let mut params = WhisperContextParameters::default();
        params.use_gpu(true);
        params.gpu_device(config.gpu_device);
        if let Ok(ctx) = whisper_rs::WhisperContext::new_with_params(path, params) {
            return Ok((ctx, compiled));
        }
    }

    let mut params = WhisperContextParameters::default();
    params.use_gpu(false);
    let ctx = whisper_rs::WhisperContext::new_with_params(path, params)
        .map_err(|e| SttError::Model(e.to_string()))?;
    Ok((ctx, SttBackend::Cpu))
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

    fn whisper_active_backend(&self) -> Option<SttBackend> {
        Some(self.active_backend)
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

    #[test]
    fn parses_use_gpu_env() {
        assert_eq!(WhisperUseGpu::parse_env("").unwrap(), WhisperUseGpu::Auto);
        assert_eq!(
            WhisperUseGpu::parse_env("AUTO").unwrap(),
            WhisperUseGpu::Auto
        );
        assert_eq!(WhisperUseGpu::parse_env("1").unwrap(), WhisperUseGpu::On);
        assert_eq!(WhisperUseGpu::parse_env("off").unwrap(), WhisperUseGpu::Off);
        assert!(WhisperUseGpu::parse_env("maybe").is_err());
    }

    #[test]
    fn parses_gpu_backend_env() {
        assert_eq!(SttBackend::parse_env("cpu").unwrap(), SttBackend::Cpu);
        assert_eq!(SttBackend::parse_env("CUDA").unwrap(), SttBackend::Cuda);
        assert!(SttBackend::parse_env("opencl").is_err());
    }

    #[test]
    fn use_gpu_off_never_tries_gpu() {
        assert!(!WhisperUseGpu::Off.should_try_gpu(SttBackend::Cuda));
        assert!(!WhisperUseGpu::Auto.should_try_gpu(SttBackend::Cpu));
        assert!(WhisperUseGpu::Auto.should_try_gpu(SttBackend::Cuda));
    }

    #[test]
    fn gpu_backend_check_matches_compiled() {
        assert!(SttBackend::ensure_compiled(SttBackend::Cpu).is_ok());
        let compiled = SttBackend::compiled();
        assert!(SttBackend::ensure_compiled(compiled).is_ok());
        if compiled == SttBackend::Cpu {
            assert!(SttBackend::ensure_compiled(SttBackend::Cuda).is_err());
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
        use crate::voice::core::audio::PIPELINE_SAMPLE_RATE;
        use crate::voice::core::tts::edge::EdgeTtsEngine;
        use crate::voice::core::tts::TtsEngine;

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

    /// GPU build smoke test on a machine with a toolkit and model path:
    /// `WHISPER_TEST_MODEL=… cargo test -p voice-core --features 'whisper,cuda' -- --ignored whisper_gpu`
    #[cfg(all(
        feature = "whisper",
        any(feature = "cuda", feature = "vulkan", feature = "metal")
    ))]
    #[test]
    #[ignore = "needs GPU toolkit, WHISPER_TEST_MODEL, and WHISPER_USE_GPU not off"]
    fn whisper_gpu_live_transcribes_fixture() {
        let model = std::env::var("WHISPER_TEST_MODEL").expect("set WHISPER_TEST_MODEL");
        let mut config = WhisperConfig::new(model);
        config.use_gpu = WhisperUseGpu::On;
        let stt = WhisperStt::new(config).expect("whisper init");
        let pcm: Vec<f32> = (0..16_000)
            .map(|i| (i as f32 * 0.001).sin() * 0.01)
            .collect();
        let _ = stt.transcribe(&pcm).expect("transcribe");
        if !stt.active_backend().uses_gpu() {
            eprintln!(
                "note: GPU backend {:?} fell back to CPU (no device or driver)",
                SttBackend::compiled()
            );
        }
    }

    #[cfg(feature = "whisper")]
    #[test]
    fn whisper_reports_missing_model() {
        assert!(matches!(
            WhisperStt::new(WhisperConfig::new("/nonexistent/ggml.bin")),
            Err(SttError::Model(_))
        ));
    }

    #[cfg(feature = "whisper")]
    #[test]
    fn whisper_cpu_only_config_skips_gpu_backend_check_conflict() {
        let mut config = WhisperConfig::new("/nonexistent/ggml.bin");
        config.gpu_backend_check = Some(SttBackend::Cpu);
        assert!(matches!(WhisperStt::new(config), Err(SttError::Model(_))));
    }
}
