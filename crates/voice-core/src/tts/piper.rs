//! Dewey: `VC.LX.SP.003.003` — Piper TTS (offline fallback).

use crate::tts::{TtsEngine, TtsError};

/// Local Piper neural TTS backend.
#[derive(Debug, Default)]
pub struct PiperTtsEngine;

impl TtsEngine for PiperTtsEngine {
    async fn synthesize(&self, _text: &str) -> Result<Vec<u8>, TtsError> {
        todo!("Piper TTS offline fallback")
    }
}
