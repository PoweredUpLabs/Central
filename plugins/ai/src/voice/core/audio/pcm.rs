//! PCM16 little-endian ↔ `f32` conversion (support for `VC.LX.SP.001.001`).

use base64::engine::general_purpose::STANDARD;
use base64::Engine;

use crate::voice::core::audio::AudioError;

/// Decode a base64 PCM16 payload (Realtime `audio` / `delta` fields).
pub fn pcm16_from_base64(encoded: &str) -> Result<Vec<u8>, AudioError> {
    let bytes = STANDARD
        .decode(encoded.trim())
        .map_err(|e| AudioError::Base64(e.to_string()))?;
    if !bytes.len().is_multiple_of(2) {
        return Err(AudioError::OddPcm16Length(bytes.len()));
    }
    Ok(bytes)
}

pub fn pcm16_to_base64(pcm16: &[u8]) -> String {
    STANDARD.encode(pcm16)
}

/// Decode PCM16 little-endian bytes to `f32` samples in `[-1.0, 1.0)`.
pub fn pcm16_le_to_f32(bytes: &[u8]) -> Result<Vec<f32>, AudioError> {
    if !bytes.len().is_multiple_of(2) {
        return Err(AudioError::OddPcm16Length(bytes.len()));
    }
    Ok(bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| f32::from(i16::from_le_bytes(*pair)) / 32768.0)
        .collect())
}

/// Encode `f32` samples as PCM16 little-endian bytes, clamping to `[-1.0, 1.0]`.
pub fn f32_to_pcm16_le(samples: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(samples.len() * 2);
    for &sample in samples {
        let scaled = (sample.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        out.extend_from_slice(&scaled.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_within_one_lsb() {
        let input = [0.0_f32, 0.5, -0.5, 0.999, -1.0];
        let decoded = pcm16_le_to_f32(&f32_to_pcm16_le(&input)).unwrap();
        assert_eq!(decoded.len(), input.len());
        for (a, b) in input.iter().zip(&decoded) {
            assert!((a - b).abs() < 2.0 / 32768.0, "{a} vs {b}");
        }
    }

    #[test]
    fn clamps_out_of_range() {
        let bytes = f32_to_pcm16_le(&[2.0, -2.0]);
        assert_eq!(i16::from_le_bytes([bytes[0], bytes[1]]), i16::MAX);
        assert_eq!(i16::from_le_bytes([bytes[2], bytes[3]]), -i16::MAX);
    }

    #[test]
    fn base64_round_trip_and_validation() {
        let pcm = f32_to_pcm16_le(&[0.25, -0.25]);
        assert_eq!(pcm16_from_base64(&pcm16_to_base64(&pcm)).unwrap(), pcm);
        assert!(matches!(
            pcm16_from_base64("!!"),
            Err(AudioError::Base64(_))
        ));
        assert!(matches!(
            pcm16_from_base64("AAAA"),
            Err(AudioError::OddPcm16Length(3))
        ));
    }

    #[test]
    fn rejects_odd_length() {
        assert!(matches!(
            pcm16_le_to_f32(&[0, 1, 2]),
            Err(AudioError::OddPcm16Length(3))
        ));
    }
}
