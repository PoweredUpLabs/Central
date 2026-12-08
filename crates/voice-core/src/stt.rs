//! Dewey: `VC.LX.SP.002.001` — whisper-rs STT.
//!
//! `whisper-rs` is an optional crate feature (`whisper`), not on by default:
//! `whisper-rs-sys` 0.15.0 failed to cmake-configure in this workspace
//! (`add_subdirectory` of missing `tests` / `examples`).
//!
//! Feature instances (acceleration backends):
//! - `cpu` → `VC.LX.SP.002.001-001`
//! - `cuda` → `VC.LX.SP.002.001-002`
//! - `vulkan` → `VC.LX.SP.002.001-003`
//! - `metal` → `VC.AP.SP.002.001-004` (Apple platform address)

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
        #[cfg(feature = "cuda")]
        {
            return SttBackend::Cuda;
        }
        #[cfg(all(feature = "vulkan", not(feature = "cuda")))]
        {
            return SttBackend::Vulkan;
        }
        #[cfg(all(feature = "metal", not(feature = "cuda"), not(feature = "vulkan")))]
        {
            return SttBackend::Metal;
        }
        #[cfg(not(any(feature = "cuda", feature = "vulkan", feature = "metal")))]
        {
            SttBackend::Cpu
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

/// Whisper STT engine stub.
#[derive(Debug, Default)]
pub struct WhisperStt;

impl WhisperStt {
    /// Transcribe 16 kHz mono PCM.
    pub fn transcribe(&mut self, _pcm_16k: &[f32]) -> String {
        todo!("whisper-rs STT")
    }
}
