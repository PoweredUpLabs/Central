//! Dewey: `VC.LX.SP.001.001` — resample 24 kHz ↔ 16 kHz via `rubato`.
//!
//! [`resample`] handles a whole clip (TTS output) with the resampler delay
//! trimmed, so the output length is `ceil(len * to / from)`.
//! [`StreamResampler`] handles live microphone audio in fixed 20 ms blocks.

use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{Fft, FixedSync, Indexing, Resampler};

use crate::voice::core::audio::{AudioError, CLIENT_SAMPLE_RATE, PIPELINE_SAMPLE_RATE};

fn validate_rate(rate: u32) -> Result<(), AudioError> {
    if rate == 0 {
        return Err(AudioError::InvalidSampleRate(rate));
    }
    Ok(())
}

/// Resample a complete mono clip from `from` Hz to `to` Hz.
pub fn resample(pcm: &[f32], from: u32, to: u32) -> Result<Vec<f32>, AudioError> {
    validate_rate(from)?;
    validate_rate(to)?;
    if from == to || pcm.is_empty() {
        return Ok(pcm.to_vec());
    }
    let mut resampler = Fft::<f32>::new(from as usize, to as usize, 1024, 1, FixedSync::Input)?;
    let input = InterleavedSlice::new(pcm, 1, pcm.len())
        .map_err(|e| AudioError::Decode(format!("input adapter: {e}")))?;
    let output = resampler.process_all(&input, pcm.len(), None)?;
    Ok(output.take_data())
}

/// Resample PCM from 24 kHz to 16 kHz (VAD / Whisper rate).
pub fn resample_24khz_to_16khz(pcm_24k: &[f32]) -> Result<Vec<f32>, AudioError> {
    resample(pcm_24k, CLIENT_SAMPLE_RATE, PIPELINE_SAMPLE_RATE)
}

/// Resample PCM from 16 kHz to 24 kHz (playback rate).
pub fn resample_16khz_to_24khz(pcm_16k: &[f32]) -> Result<Vec<f32>, AudioError> {
    resample(pcm_16k, PIPELINE_SAMPLE_RATE, CLIENT_SAMPLE_RATE)
}

/// Streaming mono resampler fed with arbitrary-length blocks.
///
/// Input is buffered into fixed 20 ms blocks; each full block yields a fixed
/// number of output samples. The first [`StreamResampler::delay`] output
/// samples are the filter's warm-up (near-silence).
pub struct StreamResampler {
    inner: Option<Fft<f32>>,
    pending: Vec<f32>,
    block_in: usize,
}

impl std::fmt::Debug for StreamResampler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StreamResampler")
            .field("passthrough", &self.inner.is_none())
            .field("block_in", &self.block_in)
            .field("pending", &self.pending.len())
            .finish()
    }
}

impl StreamResampler {
    pub fn new(from: u32, to: u32) -> Result<Self, AudioError> {
        validate_rate(from)?;
        validate_rate(to)?;
        if from == to {
            return Ok(Self {
                inner: None,
                pending: Vec::new(),
                block_in: 0,
            });
        }
        let block = (from / 50) as usize;
        let inner = Fft::<f32>::new(from as usize, to as usize, block, 1, FixedSync::Input)?;
        let block_in = inner.input_frames_next();
        Ok(Self {
            inner: Some(inner),
            pending: Vec::with_capacity(block_in),
            block_in,
        })
    }

    /// 24 kHz client audio → 16 kHz pipeline audio.
    pub fn client_to_pipeline() -> Result<Self, AudioError> {
        Self::new(CLIENT_SAMPLE_RATE, PIPELINE_SAMPLE_RATE)
    }

    /// Output samples of filter delay introduced at stream start.
    pub fn delay(&self) -> usize {
        self.inner.as_ref().map_or(0, |r| r.output_delay())
    }

    /// Feed samples and return all output produced by complete blocks.
    pub fn push(&mut self, input: &[f32]) -> Result<Vec<f32>, AudioError> {
        let Some(inner) = self.inner.as_mut() else {
            return Ok(input.to_vec());
        };
        self.pending.extend_from_slice(input);
        let mut out = Vec::new();
        let mut offset = 0;
        while self.pending.len() - offset >= self.block_in {
            let block = &self.pending[offset..offset + self.block_in];
            let adapter = InterleavedSlice::new(block, 1, self.block_in)
                .map_err(|e| AudioError::Decode(format!("input adapter: {e}")))?;
            out.extend(inner.process(&adapter, None)?.take_data());
            offset += self.block_in;
        }
        self.pending.drain(..offset);
        Ok(out)
    }

    /// Process the trailing partial block (zero-padded).
    pub fn flush(&mut self) -> Result<Vec<f32>, AudioError> {
        let Some(inner) = self.inner.as_mut() else {
            return Ok(Vec::new());
        };
        if self.pending.is_empty() {
            return Ok(Vec::new());
        }
        let valid = self.pending.len();
        self.pending.resize(self.block_in, 0.0);
        let adapter = InterleavedSlice::new(&self.pending[..], 1, self.block_in)
            .map_err(|e| AudioError::Decode(format!("input adapter: {e}")))?;
        let indexing = Indexing {
            partial_len: Some(valid),
            ..Indexing::new()
        };
        let mut out = inner.process(&adapter, Some(&indexing))?.take_data();
        let expected = (valid as f64 * inner.resample_ratio()).ceil() as usize;
        out.truncate(expected);
        self.pending.clear();
        Ok(out)
    }

    pub fn reset(&mut self) {
        self.pending.clear();
        if let Some(inner) = self.inner.as_mut() {
            inner.reset();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(freq: f32, rate: u32, samples: usize) -> Vec<f32> {
        (0..samples)
            .map(|i| (2.0 * std::f32::consts::PI * freq * i as f32 / rate as f32).sin() * 0.5)
            .collect()
    }

    #[test]
    fn one_second_24k_to_16k_sample_count() {
        let out = resample_24khz_to_16khz(&sine(440.0, 24_000, 24_000)).unwrap();
        assert_eq!(out.len(), 16_000);
    }

    #[test]
    fn one_second_16k_to_24k_sample_count() {
        let out = resample_16khz_to_24khz(&sine(440.0, 16_000, 16_000)).unwrap();
        assert_eq!(out.len(), 24_000);
    }

    #[test]
    fn odd_lengths_round_up() {
        let out = resample(&vec![0.0; 1001], 24_000, 16_000).unwrap();
        assert_eq!(out.len(), 668);
        let out = resample(&vec![0.0; 1000], 22_050, 24_000).unwrap();
        assert_eq!(out.len(), 1089);
    }

    #[test]
    fn preserves_signal_energy() {
        let input = sine(440.0, 24_000, 24_000);
        let out = resample_24khz_to_16khz(&input).unwrap();
        let rms = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
        let (a, b) = (rms(&input[2400..]), rms(&out[1600..]));
        assert!((a - b).abs() < 0.02, "rms {a} vs {b}");
    }

    #[test]
    fn same_rate_is_passthrough() {
        let input = vec![0.25; 10];
        assert_eq!(resample(&input, 16_000, 16_000).unwrap(), input);
        let mut stream = StreamResampler::new(16_000, 16_000).unwrap();
        assert_eq!(stream.push(&input).unwrap(), input);
    }

    #[test]
    fn rejects_zero_rate() {
        assert!(resample(&[0.0], 0, 16_000).is_err());
        assert!(StreamResampler::new(24_000, 0).is_err());
    }

    #[test]
    fn stream_emits_two_thirds_per_block() {
        let mut stream = StreamResampler::client_to_pipeline().unwrap();
        // 480 input samples = one 20 ms block at 24 kHz → 320 at 16 kHz.
        assert!(stream.push(&[0.0; 479]).unwrap().is_empty());
        assert_eq!(stream.push(&[0.0; 1]).unwrap().len(), 320);
        let out = stream.push(&vec![0.0; 480 * 10]).unwrap();
        assert_eq!(out.len(), 320 * 10);
    }

    #[test]
    fn stream_flush_emits_partial_block() {
        let mut stream = StreamResampler::client_to_pipeline().unwrap();
        stream.push(&[0.0; 240]).unwrap();
        assert_eq!(stream.flush().unwrap().len(), 160);
        assert!(stream.flush().unwrap().is_empty());
    }
}
