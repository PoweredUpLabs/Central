//! 20–40 ms PCM16 output framing (support for `VC.LX.SP.001.001`).

use crate::voice::core::audio::pcm::f32_to_pcm16_le;
use crate::voice::core::audio::{samples_for_ms, AudioError};

pub const MIN_FRAME_MS: u32 = 20;
pub const MAX_FRAME_MS: u32 = 40;

/// Cuts a stream of samples into equal PCM16 frames for the client.
#[derive(Debug, Clone)]
pub struct OutputFramer {
    frame_samples: usize,
    pending: Vec<f32>,
}

impl OutputFramer {
    pub fn new(sample_rate: u32, frame_ms: u32) -> Result<Self, AudioError> {
        if !(MIN_FRAME_MS..=MAX_FRAME_MS).contains(&frame_ms) {
            return Err(AudioError::InvalidFrameDuration(frame_ms));
        }
        if sample_rate == 0 {
            return Err(AudioError::InvalidSampleRate(sample_rate));
        }
        Ok(Self {
            frame_samples: samples_for_ms(frame_ms, sample_rate),
            pending: Vec::new(),
        })
    }

    pub fn frame_samples(&self) -> usize {
        self.frame_samples
    }

    /// Append samples and return every complete PCM16 frame.
    pub fn push(&mut self, samples: &[f32]) -> Vec<Vec<u8>> {
        self.pending.extend_from_slice(samples);
        let complete = self.pending.len() / self.frame_samples;
        let frames = self
            .pending
            .chunks_exact(self.frame_samples)
            .map(f32_to_pcm16_le)
            .collect();
        self.pending.drain(..complete * self.frame_samples);
        frames
    }

    /// Emit the trailing partial frame, zero-padded to a full frame.
    pub fn flush(&mut self) -> Option<Vec<u8>> {
        if self.pending.is_empty() {
            return None;
        }
        self.pending.resize(self.frame_samples, 0.0);
        let frame = f32_to_pcm16_le(&self.pending);
        self.pending.clear();
        Some(frame)
    }

    /// Drop queued samples (barge-in).
    pub fn clear(&mut self) {
        self.pending.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::core::audio::CLIENT_SAMPLE_RATE;

    #[test]
    fn frame_sizes_at_24khz() {
        for (ms, samples) in [(20, 480), (30, 720), (40, 960)] {
            let framer = OutputFramer::new(CLIENT_SAMPLE_RATE, ms).unwrap();
            assert_eq!(framer.frame_samples(), samples);
        }
    }

    #[test]
    fn rejects_out_of_range_durations() {
        assert!(OutputFramer::new(CLIENT_SAMPLE_RATE, 10).is_err());
        assert!(OutputFramer::new(CLIENT_SAMPLE_RATE, 41).is_err());
    }

    #[test]
    fn frames_are_equal_bytes_and_flush_pads() {
        let mut framer = OutputFramer::new(CLIENT_SAMPLE_RATE, 20).unwrap();
        let frames = framer.push(&vec![0.1; 1000]);
        assert_eq!(frames.len(), 2);
        assert!(frames.iter().all(|f| f.len() == 480 * 2));
        let last = framer.flush().unwrap();
        assert_eq!(last.len(), 480 * 2);
        assert!(framer.flush().is_none());
    }

    #[test]
    fn clear_drops_pending() {
        let mut framer = OutputFramer::new(CLIENT_SAMPLE_RATE, 20).unwrap();
        framer.push(&[0.1; 100]);
        framer.clear();
        assert!(framer.flush().is_none());
    }
}
