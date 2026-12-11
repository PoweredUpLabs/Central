//! Microphone capture via `cpal` (`mic` feature).

#[cfg(feature = "mic")]
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
#[cfg(feature = "mic")]
use cpal::{SampleRate, Stream, StreamConfig};

#[derive(Debug, thiserror::Error)]
pub enum CaptureError {
    #[error("microphone support not compiled in; rebuild with `--features mic`")]
    NotCompiled,
    #[error("no default input device")]
    NoDevice,
    #[error("unsupported sample format")]
    UnsupportedFormat,
    #[error("cpal: {0}")]
    Cpal(String),
}

/// Opens the default input device at 24 kHz mono (resampled to 16 kHz in the pipeline).
#[cfg(feature = "mic")]
pub struct MicCapture {
    _stream: Stream,
}

#[cfg(feature = "mic")]
impl MicCapture {
    pub fn open() -> Result<Self, CaptureError> {
        let host = cpal::default_host();
        let device = host.default_input_device().ok_or(CaptureError::NoDevice)?;
        let mut config = device
            .default_input_config()
            .map_err(|e| CaptureError::Cpal(e.to_string()))?
            .config();
        config.channels = 1;
        config.sample_rate = SampleRate(24_000);
        let stream = device
            .build_input_stream(
                &config,
                |_data: &[f32], _: &cpal::InputCallbackInfo| {},
                move |err| tracing::warn!(error = %err, "mic input"),
                None,
            )
            .map_err(|e| CaptureError::Cpal(e.to_string()))?;
        stream
            .play()
            .map_err(|e| CaptureError::Cpal(e.to_string()))?;
        Ok(Self { _stream: stream })
    }
}

#[cfg(not(feature = "mic"))]
pub struct MicCapture;

#[cfg(not(feature = "mic"))]
impl MicCapture {
    pub fn open() -> Result<Self, CaptureError> {
        Err(CaptureError::NotCompiled)
    }
}
