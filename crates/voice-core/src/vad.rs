//! Dewey: `VC.LX.SP.001.003` — Silero VAD on CPU.
//!
//! Intended backend: `silero-vad-rs` (ONNX Runtime / `ort`). That crate is not
//! a default dependency yet: `ort-sys` 2.0.0-rc.15 failed to compile in this
//! workspace (`download-binaries` requires an explicit TLS feature).

/// Voice-activity decision for a 16 kHz PCM frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VadDecision {
    Speech,
    Silence,
}

/// Silero VAD engine stub (CPU).
#[derive(Debug, Default)]
pub struct SileroVad;

impl SileroVad {
    /// Run VAD on 16 kHz mono PCM.
    pub fn decide(&mut self, _pcm_16k: &[f32]) -> VadDecision {
        todo!("Silero VAD on CPU")
    }
}
