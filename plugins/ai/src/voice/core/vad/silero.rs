//! Silero VAD seam (`VoiceActivityDetector`). ONNX via `silero-vad-rs` is gated
//! until the workspace toolchain is Rust >= 1.92 (ort-sys / ureq on crates.io).

use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum SileroVadError {
    #[error("SILERO_VAD_MODEL is not set")]
    MissingModel,
    #[error("silero model load failed: {0}")]
    Load(String),
    #[error("silero inference failed: {0}")]
    Inference(String),
}

/// Placeholder until `silero-vad-rs` is linked on a supported toolchain.
pub struct SileroVad;

impl SileroVad {
    pub fn from_env(_threshold: f32) -> Result<Self, SileroVadError> {
        Err(SileroVadError::Load(
            "Silero ONNX needs silero-vad-rs + Rust >= 1.92; see voice-core README".into(),
        ))
    }

    #[allow(dead_code)]
    pub fn from_model_path(
        _path: impl AsRef<Path>,
        threshold: f32,
    ) -> Result<Self, SileroVadError> {
        Self::from_env(threshold)
    }
}
