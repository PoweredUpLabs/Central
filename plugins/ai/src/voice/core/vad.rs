//! Dewey: `VC.LX.SP.001.003` — voice activity detection and turn-end detection.
//!
//! The Silero VAD backend is **deferred**: `silero-vad-rs` needs `ort`, and
//! `ort-sys` `download-binaries` requires an explicit TLS feature that is not
//! wired yet. [`EnergyVad`] fills the [`VoiceActivityDetector`] slot until then;
//! optional Silero lives under [`silero`] (`silero` feature).

pub mod silero;

use crate::voice::core::audio::{
    ms_for_samples, samples_for_ms, PIPELINE_SAMPLE_RATE, VAD_CHUNK_SAMPLES,
};

/// Which per-chunk classifier backs the input pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VadKind {
    #[default]
    Energy,
    Silero,
}

#[derive(Debug, thiserror::Error)]
pub enum VadBuildError {
    #[error("energy VAD setup failed: {0}")]
    Energy(String),
    #[error(transparent)]
    Silero(#[from] silero::SileroVadError),
}

/// Build a VAD implementation from environment (`VAD_BACKEND=energy|silero`).
pub fn build_vad(
    kind: VadKind,
    threshold: f32,
) -> Result<Box<dyn VoiceActivityDetector>, VadBuildError> {
    match kind {
        VadKind::Energy => Ok(Box::new(EnergyVad::new(threshold))),
        VadKind::Silero => Err(VadBuildError::Silero(
            silero::SileroVad::from_env(threshold).err().unwrap(),
        )),
    }
}

pub fn vad_kind_from_env() -> VadKind {
    match std::env::var("VAD_BACKEND")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "silero" => VadKind::Silero,
        _ => VadKind::Energy,
    }
}

/// Voice-activity decision for one 16 kHz chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VadDecision {
    Speech,
    Silence,
}

/// Per-chunk speech classifier over 16 kHz mono PCM.
pub trait VoiceActivityDetector: Send {
    /// Samples per call to [`VoiceActivityDetector::decide`].
    fn chunk_samples(&self) -> usize {
        VAD_CHUNK_SAMPLES
    }

    fn decide(&mut self, chunk: &[f32]) -> VadDecision;

    fn reset(&mut self) {}
}

/// RMS-energy VAD: a chunk is speech when its RMS exceeds `threshold`.
#[derive(Debug, Clone)]
pub struct EnergyVad {
    threshold: f32,
}

impl EnergyVad {
    /// Default RMS threshold (≈ −36 dBFS).
    pub const DEFAULT_THRESHOLD: f32 = 0.015;

    pub fn new(threshold: f32) -> Self {
        Self { threshold }
    }

    pub fn threshold(&self) -> f32 {
        self.threshold
    }
}

impl Default for EnergyVad {
    fn default() -> Self {
        Self::new(Self::DEFAULT_THRESHOLD)
    }
}

pub fn rms(chunk: &[f32]) -> f32 {
    if chunk.is_empty() {
        return 0.0;
    }
    (chunk.iter().map(|s| s * s).sum::<f32>() / chunk.len() as f32).sqrt()
}

impl VoiceActivityDetector for EnergyVad {
    fn decide(&mut self, chunk: &[f32]) -> VadDecision {
        if rms(chunk) >= self.threshold {
            VadDecision::Speech
        } else {
            VadDecision::Silence
        }
    }
}

/// Timing for [`TurnDetector`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TurnConfig {
    /// Consecutive speech needed before a turn starts (rejects clicks).
    pub min_speech_ms: u32,
    /// Trailing silence that ends a turn.
    pub silence_ms: u32,
}

impl Default for TurnConfig {
    fn default() -> Self {
        Self {
            min_speech_ms: 64,
            silence_ms: 500,
        }
    }
}

/// Edge emitted by [`TurnDetector::push`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnEvent {
    /// Speech confirmed; `onset_samples` counts back to the first speech chunk.
    Started { onset_samples: usize },
    /// `silence_ms` of silence after speech: the user's turn is over.
    Ended,
}

/// Hysteresis over per-chunk VAD decisions.
#[derive(Debug, Clone)]
pub struct TurnDetector {
    config: TurnConfig,
    chunk_samples: usize,
    in_turn: bool,
    speech_run: usize,
    silence_run: usize,
    speech_in_turn: usize,
}

impl TurnDetector {
    pub fn new(config: TurnConfig, chunk_samples: usize) -> Self {
        Self {
            config,
            chunk_samples,
            in_turn: false,
            speech_run: 0,
            silence_run: 0,
            speech_in_turn: 0,
        }
    }

    pub fn config(&self) -> TurnConfig {
        self.config
    }

    pub fn in_turn(&self) -> bool {
        self.in_turn
    }

    /// Milliseconds of speech (excluding pauses) in the current turn.
    pub fn speech_ms(&self) -> u64 {
        ms_for_samples(self.speech_in_turn as u64, PIPELINE_SAMPLE_RATE)
    }

    pub fn push(&mut self, decision: VadDecision) -> Option<TurnEvent> {
        let min_speech = samples_for_ms(self.config.min_speech_ms, PIPELINE_SAMPLE_RATE);
        let silence_end = samples_for_ms(self.config.silence_ms, PIPELINE_SAMPLE_RATE);
        match decision {
            VadDecision::Speech => {
                self.speech_run += self.chunk_samples;
                self.silence_run = 0;
                if self.in_turn {
                    self.speech_in_turn += self.chunk_samples;
                    None
                } else if self.speech_run >= min_speech.max(1) {
                    self.in_turn = true;
                    self.speech_in_turn = self.speech_run;
                    Some(TurnEvent::Started {
                        onset_samples: self.speech_run,
                    })
                } else {
                    None
                }
            }
            VadDecision::Silence => {
                self.speech_run = 0;
                if !self.in_turn {
                    return None;
                }
                self.silence_run += self.chunk_samples;
                if self.silence_run >= silence_end {
                    self.in_turn = false;
                    self.silence_run = 0;
                    self.speech_in_turn = 0;
                    Some(TurnEvent::Ended)
                } else {
                    None
                }
            }
        }
    }

    pub fn reset(&mut self) {
        self.in_turn = false;
        self.speech_run = 0;
        self.silence_run = 0;
        self.speech_in_turn = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detector(silence_ms: u32) -> TurnDetector {
        TurnDetector::new(
            TurnConfig {
                min_speech_ms: 64,
                silence_ms,
            },
            VAD_CHUNK_SAMPLES,
        )
    }

    #[test]
    fn energy_vad_thresholds_rms() {
        let mut vad = EnergyVad::default();
        assert_eq!(vad.decide(&[0.0; 512]), VadDecision::Silence);
        assert_eq!(vad.decide(&[0.001; 512]), VadDecision::Silence);
        assert_eq!(vad.decide(&[0.2; 512]), VadDecision::Speech);
    }

    #[test]
    fn single_click_does_not_start_turn() {
        let mut turn = detector(500);
        assert_eq!(turn.push(VadDecision::Speech), None);
        assert_eq!(turn.push(VadDecision::Silence), None);
        assert!(!turn.in_turn());
    }

    #[test]
    fn turn_ends_after_500ms_silence() {
        let mut turn = detector(500);
        assert_eq!(turn.push(VadDecision::Speech), None);
        assert_eq!(
            turn.push(VadDecision::Speech),
            Some(TurnEvent::Started {
                onset_samples: 1024
            })
        );
        // 15 chunks × 32 ms = 480 ms: not yet.
        for _ in 0..15 {
            assert_eq!(turn.push(VadDecision::Silence), None);
        }
        // 16th chunk crosses 500 ms.
        assert_eq!(turn.push(VadDecision::Silence), Some(TurnEvent::Ended));
        assert!(!turn.in_turn());
    }

    #[test]
    fn speech_during_pause_resets_silence() {
        let mut turn = detector(500);
        turn.push(VadDecision::Speech);
        turn.push(VadDecision::Speech);
        for _ in 0..10 {
            turn.push(VadDecision::Silence);
        }
        assert_eq!(turn.push(VadDecision::Speech), None);
        for _ in 0..15 {
            assert_eq!(turn.push(VadDecision::Silence), None);
        }
        assert_eq!(turn.push(VadDecision::Silence), Some(TurnEvent::Ended));
    }

    #[test]
    fn silence_duration_is_configurable() {
        let mut turn = detector(200);
        turn.push(VadDecision::Speech);
        turn.push(VadDecision::Speech);
        for _ in 0..6 {
            assert_eq!(turn.push(VadDecision::Silence), None);
        }
        assert_eq!(turn.push(VadDecision::Silence), Some(TurnEvent::Ended));
    }

    #[test]
    fn speech_ms_counts_voiced_time() {
        let mut turn = detector(500);
        for _ in 0..7 {
            turn.push(VadDecision::Speech);
        }
        assert_eq!(turn.speech_ms(), 224);
    }
}
