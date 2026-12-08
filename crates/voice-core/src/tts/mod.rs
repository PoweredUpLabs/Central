//! Dewey: `VC.LX.SP.003.001` — TTS engine trait.
//!
//! Submodules:
//! - [`edge`]: Dewey `VC.LX.SP.003.002` (primary)
//! - [`piper`]: Dewey `VC.LX.SP.003.003` (offline fallback)

use std::future::Future;

pub mod edge;
pub mod piper;

/// Error from a TTS backend. Scaffolding only — no variants yet.
#[derive(Debug, thiserror::Error)]
pub enum TtsError {
    #[error("tts stub: {0}")]
    Stub(&'static str),
}

/// Text-to-speech backend.
///
/// Edge is primary; Piper is the offline fallback. Implementors return encoded
/// audio bytes (container chosen by the backend).
pub trait TtsEngine {
    /// Synthesize `text` to audio bytes.
    fn synthesize(&self, text: &str) -> impl Future<Output = Result<Vec<u8>, TtsError>> + Send;
}
