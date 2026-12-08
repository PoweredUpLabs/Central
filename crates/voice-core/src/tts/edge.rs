//! Dewey: `VC.LX.SP.003.002` — Edge TTS via `msedge-tts` (primary).

use crate::tts::{TtsEngine, TtsError};

/// Microsoft Edge Read Aloud TTS backend.
#[derive(Debug, Default)]
pub struct EdgeTtsEngine;

impl TtsEngine for EdgeTtsEngine {
    async fn synthesize(&self, _text: &str) -> Result<Vec<u8>, TtsError> {
        todo!("Edge TTS via msedge-tts")
    }
}
