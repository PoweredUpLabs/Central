//! Microphone turn pipeline (uses `VC.LX.SP.001.001` resample and
//! `VC.LX.SP.001.003` VAD; feeds `VC.LX.EN.005.001` / `.002`).
//!
//! 24 kHz PCM16 in → 16 kHz → 512-sample chunks → VAD → turn detector.
//! Audio before speech onset is kept in a pre-roll (default 300 ms) and
//! prepended to the utterance handed to STT.

use crate::voice::core::audio::chunker::Chunker;
use crate::voice::core::audio::pcm::pcm16_le_to_f32;
use crate::voice::core::audio::preroll::PreRoll;
use crate::voice::core::audio::resample::StreamResampler;
use crate::voice::core::audio::{ms_for_samples, AudioError, PIPELINE_SAMPLE_RATE};
use crate::voice::core::vad::{
    build_vad, vad_kind_from_env, EnergyVad, TurnConfig, TurnDetector, TurnEvent,
    VoiceActivityDetector,
};

/// Input pipeline settings (OpenAI `turn_detection` maps onto these).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InputConfig {
    /// Server-side VAD on; when off, audio only accumulates until a manual commit.
    pub vad_enabled: bool,
    /// Pre-roll kept before speech onset (`prefix_padding_ms`).
    pub prefix_padding_ms: u32,
    /// Trailing silence that ends a turn (`silence_duration_ms`).
    pub silence_ms: u32,
    pub min_speech_ms: u32,
    /// Emit [`InputEvent::BargeIn`] once speech in a turn exceeds this.
    pub barge_in_ms: u32,
    pub vad_threshold: f32,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            vad_enabled: true,
            prefix_padding_ms: 300,
            silence_ms: 500,
            min_speech_ms: 64,
            barge_in_ms: 200,
            vad_threshold: EnergyVad::DEFAULT_THRESHOLD,
        }
    }
}

/// Events produced while feeding microphone audio.
#[derive(Debug, Clone, PartialEq)]
pub enum InputEvent {
    /// Speech onset; offset from the start of the stream (pre-roll included).
    SpeechStarted { audio_start_ms: u64 },
    /// Speech in this turn just exceeded `barge_in_ms`.
    BargeIn { speech_ms: u64 },
    /// Turn ended; `audio` is the 16 kHz utterance including pre-roll.
    SpeechStopped { audio_end_ms: u64, audio: Vec<f32> },
}

pub struct InputPipeline {
    config: InputConfig,
    resampler: StreamResampler,
    chunker: Chunker,
    preroll: PreRoll,
    vad: Box<dyn VoiceActivityDetector>,
    turn: TurnDetector,
    utterance: Vec<f32>,
    /// 16 kHz samples consumed since the stream started.
    position: u64,
    barge_in_sent: bool,
}

impl std::fmt::Debug for InputPipeline {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputPipeline")
            .field("config", &self.config)
            .field("in_turn", &self.turn.in_turn())
            .field("buffered", &self.utterance.len())
            .finish()
    }
}

impl InputPipeline {
    pub fn new(config: InputConfig) -> Result<Self, AudioError> {
        let kind = vad_kind_from_env();
        let vad =
            build_vad(kind, config.vad_threshold).map_err(|e| AudioError::Vad(e.to_string()))?;
        Self::with_vad(config, vad)
    }

    /// Use a custom detector (e.g. Silero once it lands).
    pub fn with_vad(
        config: InputConfig,
        vad: Box<dyn VoiceActivityDetector>,
    ) -> Result<Self, AudioError> {
        let chunk = vad.chunk_samples();
        Ok(Self {
            config,
            resampler: StreamResampler::client_to_pipeline()?,
            chunker: Chunker::new(chunk),
            preroll: PreRoll::from_ms(
                config.prefix_padding_ms + config.min_speech_ms,
                PIPELINE_SAMPLE_RATE,
            ),
            turn: TurnDetector::new(
                TurnConfig {
                    min_speech_ms: config.min_speech_ms,
                    silence_ms: config.silence_ms,
                },
                chunk,
            ),
            vad,
            utterance: Vec::new(),
            position: 0,
            barge_in_sent: false,
        })
    }

    pub fn config(&self) -> InputConfig {
        self.config
    }

    /// Apply new settings (keeps the stream clock; drops buffered audio).
    pub fn reconfigure(&mut self, config: InputConfig) -> Result<(), AudioError> {
        let position = self.position;
        *self = Self::new(config)?;
        self.position = position;
        Ok(())
    }

    pub fn in_turn(&self) -> bool {
        self.turn.in_turn()
    }

    /// Milliseconds of 16 kHz audio consumed so far.
    pub fn position_ms(&self) -> u64 {
        ms_for_samples(self.position, PIPELINE_SAMPLE_RATE)
    }

    /// Feed base64-decoded 24 kHz PCM16 from the client.
    pub fn push_pcm16(&mut self, bytes: &[u8]) -> Result<Vec<InputEvent>, AudioError> {
        let samples = pcm16_le_to_f32(bytes)?;
        self.push_24k(&samples)
    }

    pub fn push_24k(&mut self, samples: &[f32]) -> Result<Vec<InputEvent>, AudioError> {
        let resampled = self.resampler.push(samples)?;
        Ok(self.push_16k(&resampled))
    }

    pub fn push_16k(&mut self, samples: &[f32]) -> Vec<InputEvent> {
        let mut events = Vec::new();
        for chunk in self.chunker.push(samples) {
            self.position += chunk.len() as u64;
            if !self.config.vad_enabled {
                self.utterance.extend_from_slice(&chunk);
                continue;
            }
            let decision = self.vad.decide(&chunk);
            if self.turn.in_turn() {
                self.utterance.extend_from_slice(&chunk);
            } else {
                self.preroll.push(&chunk);
            }
            match self.turn.push(decision) {
                Some(TurnEvent::Started { onset_samples }) => {
                    self.utterance = self.preroll.take();
                    let onset = self.position.saturating_sub(onset_samples as u64);
                    let start = onset.saturating_sub(samples_before_onset(&self.config));
                    events.push(InputEvent::SpeechStarted {
                        audio_start_ms: ms_for_samples(start, PIPELINE_SAMPLE_RATE),
                    });
                    self.barge_in_sent = false;
                }
                Some(TurnEvent::Ended) => {
                    events.push(InputEvent::SpeechStopped {
                        audio_end_ms: ms_for_samples(self.position, PIPELINE_SAMPLE_RATE),
                        audio: std::mem::take(&mut self.utterance),
                    });
                    self.vad.reset();
                }
                None => {}
            }
            if self.turn.in_turn() && !self.barge_in_sent {
                let speech_ms = self.turn.speech_ms();
                if speech_ms > u64::from(self.config.barge_in_ms) {
                    self.barge_in_sent = true;
                    events.push(InputEvent::BargeIn { speech_ms });
                }
            }
        }
        events
    }

    /// Manual commit (`input_audio_buffer.commit`): take whatever is buffered.
    /// With VAD on and no open turn there is no utterance, so this is empty.
    pub fn commit(&mut self) -> Vec<f32> {
        let include_tail = !self.config.vad_enabled || self.turn.in_turn();
        let mut audio = std::mem::take(&mut self.utterance);
        if include_tail {
            if let Ok(tail) = self.resampler.flush() {
                audio.extend(self.chunker.push(&tail).into_iter().flatten());
            }
            audio.extend(self.chunker.take_pending());
        }
        self.clear();
        audio
    }

    /// `input_audio_buffer.clear`: drop everything buffered.
    pub fn clear(&mut self) {
        self.utterance.clear();
        self.preroll.clear();
        self.chunker.clear();
        self.turn.reset();
        self.vad.reset();
        self.resampler.reset();
        self.barge_in_sent = false;
    }
}

fn samples_before_onset(config: &InputConfig) -> u64 {
    crate::voice::core::audio::samples_for_ms(config.prefix_padding_ms, PIPELINE_SAMPLE_RATE) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHUNK_24K: usize = 768; // 32 ms at 24 kHz

    fn tone(ms: u32) -> Vec<f32> {
        let n = crate::voice::core::audio::samples_for_ms(ms, 24_000);
        (0..n)
            .map(|i| (2.0 * std::f32::consts::PI * 300.0 * i as f32 / 24_000.0).sin() * 0.3)
            .collect()
    }

    fn silence(ms: u32) -> Vec<f32> {
        vec![0.0; crate::voice::core::audio::samples_for_ms(ms, 24_000)]
    }

    fn feed(pipeline: &mut InputPipeline, audio: &[f32]) -> Vec<InputEvent> {
        audio
            .chunks(CHUNK_24K)
            .flat_map(|c| pipeline.push_24k(c).unwrap())
            .collect()
    }

    #[test]
    fn detects_turn_with_preroll_and_silence_end() {
        let mut pipeline = InputPipeline::new(InputConfig::default()).unwrap();
        assert!(feed(&mut pipeline, &silence(1000)).is_empty());

        let events = feed(&mut pipeline, &tone(600));
        let started = events
            .iter()
            .find_map(|e| match e {
                InputEvent::SpeechStarted { audio_start_ms } => Some(*audio_start_ms),
                _ => None,
            })
            .expect("speech started");
        // Onset ≈ 1000 ms minus the 300 ms pre-roll (± a chunk + resampler delay).
        assert!((650..=760).contains(&started), "start {started}");
        assert!(events
            .iter()
            .any(|e| matches!(e, InputEvent::BargeIn { .. })));

        // 400 ms of silence is not enough to end the turn.
        assert!(feed(&mut pipeline, &silence(400))
            .iter()
            .all(|e| !matches!(e, InputEvent::SpeechStopped { .. })));
        let events = feed(&mut pipeline, &silence(200));
        let audio = events
            .iter()
            .find_map(|e| match e {
                InputEvent::SpeechStopped { audio, .. } => Some(audio.clone()),
                _ => None,
            })
            .expect("speech stopped after 500 ms silence");
        // Utterance = ~300 ms pre-roll + 600 ms speech + ~500 ms tail, at 16 kHz.
        let ms = audio.len() as u64 * 1000 / 16_000;
        assert!((1300..=1500).contains(&ms), "utterance {ms} ms");
        assert!(!pipeline.in_turn());
    }

    #[test]
    fn preroll_contains_audio_before_onset() {
        let config = InputConfig {
            prefix_padding_ms: 300,
            ..InputConfig::default()
        };
        let mut pipeline = InputPipeline::new(config).unwrap();
        // Quiet-but-nonzero lead-in so pre-roll content is identifiable.
        let lead: Vec<f32> = vec![0.005; crate::voice::core::audio::samples_for_ms(1000, 24_000)];
        feed(&mut pipeline, &lead);
        feed(&mut pipeline, &tone(300));
        feed(&mut pipeline, &silence(600));
        let audio = pipeline.commit();
        assert!(audio.is_empty(), "turn already ended; commit buffer empty");

        let mut pipeline = InputPipeline::new(config).unwrap();
        feed(&mut pipeline, &lead);
        let events = feed(&mut pipeline, &tone(300));
        assert!(events
            .iter()
            .any(|e| matches!(e, InputEvent::SpeechStarted { .. })));
        let audio = pipeline.commit();
        let quiet_prefix = audio.iter().take_while(|s| s.abs() < 0.01).count();
        let prefix_ms = quiet_prefix as u64 * 1000 / 16_000;
        assert!((250..=380).contains(&prefix_ms), "pre-roll {prefix_ms} ms");
    }

    #[test]
    fn barge_in_fires_once_after_200ms() {
        let mut pipeline = InputPipeline::new(InputConfig::default()).unwrap();
        let events = feed(&mut pipeline, &tone(160));
        assert!(events
            .iter()
            .all(|e| !matches!(e, InputEvent::BargeIn { .. })));
        let events = feed(&mut pipeline, &tone(400));
        let barge: Vec<_> = events
            .iter()
            .filter(|e| matches!(e, InputEvent::BargeIn { .. }))
            .collect();
        assert_eq!(barge.len(), 1);
        if let InputEvent::BargeIn { speech_ms } = barge[0] {
            assert!(*speech_ms > 200);
        }
    }

    #[test]
    fn vad_disabled_accumulates_until_commit() {
        let mut pipeline = InputPipeline::new(InputConfig {
            vad_enabled: false,
            ..InputConfig::default()
        })
        .unwrap();
        let events = feed(&mut pipeline, &tone(1000));
        assert!(events.is_empty());
        let audio = pipeline.commit();
        assert_eq!(audio.len(), 16_000);
        assert!(pipeline.commit().is_empty());
    }

    #[test]
    fn clear_drops_buffered_audio() {
        let mut pipeline = InputPipeline::new(InputConfig::default()).unwrap();
        feed(&mut pipeline, &tone(300));
        assert!(pipeline.in_turn());
        pipeline.clear();
        assert!(!pipeline.in_turn());
        assert!(pipeline.commit().is_empty());
    }

    #[test]
    fn rejects_odd_pcm16() {
        let mut pipeline = InputPipeline::new(InputConfig::default()).unwrap();
        assert!(pipeline.push_pcm16(&[1, 2, 3]).is_err());
    }
}
