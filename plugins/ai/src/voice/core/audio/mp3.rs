//! Dewey: `VC.LX.SP.001.002` — MP3 decode via `symphonia`.

use std::io::Cursor;

use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

use crate::voice::core::audio::AudioError;

/// Decoded mono PCM and its sample rate.
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedAudio {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

/// Decode an MP3 payload to mono `f32` PCM (multi-channel input is averaged).
pub fn decode_mp3(bytes: &[u8]) -> Result<DecodedAudio, AudioError> {
    let source = MediaSourceStream::new(Box::new(Cursor::new(bytes.to_vec())), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("mp3");
    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            source,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|e| AudioError::Decode(e.to_string()))?;
    let track = format
        .default_track(TrackType::Audio)
        .ok_or_else(|| AudioError::Decode("no audio track".into()))?;
    let track_id = track.id;
    let params = track
        .codec_params
        .as_ref()
        .and_then(|p| p.audio())
        .ok_or_else(|| AudioError::Decode("track has no audio codec parameters".into()))?;
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(params, &AudioDecoderOptions::default())
        .map_err(|e| AudioError::Decode(e.to_string()))?;

    let mut samples = Vec::new();
    let mut sample_rate = 0;
    let mut interleaved: Vec<f32> = Vec::new();
    loop {
        let packet = match format.next_packet() {
            Ok(Some(packet)) => packet,
            Ok(None) => break,
            Err(SymphoniaError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                break
            }
            Err(e) => return Err(AudioError::Decode(e.to_string())),
        };
        if packet.track_id != track_id {
            continue;
        }
        let buf = match decoder.decode(&packet) {
            Ok(buf) => buf,
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(e) => return Err(AudioError::Decode(e.to_string())),
        };
        sample_rate = buf.spec().rate();
        let channels = buf.spec().channels().count().max(1);
        interleaved.resize(buf.samples_interleaved(), 0.0);
        buf.copy_to_slice_interleaved(&mut interleaved);
        samples.extend(
            interleaved
                .chunks_exact(channels)
                .map(|frame| frame.iter().sum::<f32>() / channels as f32),
        );
    }
    if sample_rate == 0 {
        return Err(AudioError::Decode("no decodable MP3 frames".into()));
    }
    Ok(DecodedAudio {
        samples,
        sample_rate,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0.5 s of a 440 Hz sine, 24 kHz mono, 48 kbit/s — the Edge TTS format.
    /// Generated with:
    /// `ffmpeg -f lavfi -i sine=frequency=440:duration=0.5:sample_rate=24000 -ac 1 -b:a 48k -map_metadata -1 sine-24k.mp3`
    const SINE_24K_MP3: &[u8] =
        include_bytes!("../../../../tests/fixtures-voice-core/sine-24k.mp3");

    #[test]
    fn decodes_edge_format_mp3() {
        let decoded = decode_mp3(SINE_24K_MP3).unwrap();
        assert_eq!(decoded.sample_rate, 24_000);
        // MP3 adds encoder padding; allow up to two 576-sample granules either way.
        let expected = 12_000_i64;
        let got = decoded.samples.len() as i64;
        assert!((got - expected).abs() <= 1152 * 2, "got {got} samples");
        let peak = decoded.samples.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
        assert!(peak > 0.1, "peak {peak}");
    }

    #[test]
    fn rejects_garbage() {
        assert!(decode_mp3(b"definitely not an mp3").is_err());
    }
}
