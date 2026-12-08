//! Dewey: `VC.LX.SP.001.001` — resample 24 kHz ↔ 16 kHz via `rubato`.

/// Resample PCM from 24 kHz to 16 kHz (Whisper / Silero rate).
pub fn resample_24khz_to_16khz(_pcm_24k: &[f32]) -> Vec<f32> {
    todo!("rubato 24 kHz → 16 kHz")
}

/// Resample PCM from 16 kHz to 24 kHz (Edge TTS / playback rate).
pub fn resample_16khz_to_24khz(_pcm_16k: &[f32]) -> Vec<f32> {
    todo!("rubato 16 kHz → 24 kHz")
}
