//! Speaker playback via `cpal` (`mic` feature).

#[cfg(feature = "mic")]
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
#[cfg(feature = "mic")]
use cpal::{SampleRate, Stream, StreamConfig};

#[derive(Debug, thiserror::Error)]
pub enum PlaybackError {
    #[error("speaker support not compiled in; rebuild with `--features mic`")]
    NotCompiled,
    #[error("no default output device")]
    NoDevice,
    #[error("cpal: {0}")]
    Cpal(String),
}

#[cfg(feature = "mic")]
pub struct SpeakerPlayback {
    _stream: Stream,
}

#[cfg(feature = "mic")]
impl SpeakerPlayback {
    pub fn open() -> Result<Self, PlaybackError> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or(PlaybackError::NoDevice)?;
        let mut config: StreamConfig = device
            .default_output_config()
            .map_err(|e| PlaybackError::Cpal(e.to_string()))?
            .config();
        config.channels = 1;
        config.sample_rate = SampleRate(24_000);
        let stream = device
            .build_output_stream(
                &config,
                |_data: &mut [f32], _: &cpal::OutputCallbackInfo| {},
                move |err| tracing::warn!(error = %err, "speaker output"),
                None,
            )
            .map_err(|e| PlaybackError::Cpal(e.to_string()))?;
        stream
            .play()
            .map_err(|e| PlaybackError::Cpal(e.to_string()))?;
        Ok(Self { _stream: stream })
    }
}

#[cfg(not(feature = "mic"))]
pub struct SpeakerPlayback;

#[cfg(not(feature = "mic"))]
impl SpeakerPlayback {
    pub fn open() -> Result<Self, PlaybackError> {
        Err(PlaybackError::NotCompiled)
    }
}
