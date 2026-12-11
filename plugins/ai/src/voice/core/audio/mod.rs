//! Audio helpers for the voice pipeline.
//!
//! - [`resample`]: Dewey `VC.LX.SP.001.001`
//! - [`mp3`]: Dewey `VC.LX.SP.001.002`
//! - [`pcm`], [`chunker`], [`preroll`], [`framing`]: PCM16 I/O, 512-sample
//!   chunking, pre-roll ring buffer and 20–40 ms output framing (support code
//!   for `VC.LX.SP.001.001`; no separate Dewey address).

pub mod chunker;
pub mod framing;
pub mod mp3;
pub mod pcm;
pub mod preroll;
pub mod resample;

/// Sample rate of PCM16 audio exchanged with Realtime clients (in and out).
pub const CLIENT_SAMPLE_RATE: u32 = 24_000;

/// Sample rate of the internal VAD / STT pipeline.
pub const PIPELINE_SAMPLE_RATE: u32 = 16_000;

/// Samples per VAD chunk at [`PIPELINE_SAMPLE_RATE`] (32 ms).
pub const VAD_CHUNK_SAMPLES: usize = 512;

/// Number of samples covering `ms` milliseconds at `sample_rate`.
pub fn samples_for_ms(ms: u32, sample_rate: u32) -> usize {
    (u64::from(ms) * u64::from(sample_rate) / 1000) as usize
}

/// Duration in milliseconds of `samples` samples at `sample_rate`.
pub fn ms_for_samples(samples: u64, sample_rate: u32) -> u64 {
    samples * 1000 / u64::from(sample_rate)
}

/// Error from the audio helpers.
#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    #[error("invalid base64 audio: {0}")]
    Base64(String),
    #[error("PCM16 payload has an odd byte length ({0})")]
    OddPcm16Length(usize),
    #[error("output frame must be 20–40 ms, got {0} ms")]
    InvalidFrameDuration(u32),
    #[error("invalid sample rate {0}")]
    InvalidSampleRate(u32),
    #[error("resampler construction failed: {0}")]
    ResamplerConstruction(#[from] rubato::ResamplerConstructionError),
    #[error("resample failed: {0}")]
    Resample(#[from] rubato::ResampleError),
    #[error("MP3 decode failed: {0}")]
    Decode(String),
    #[error("VAD setup failed: {0}")]
    Vad(String),
}
