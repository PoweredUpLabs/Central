//! Dewey: `VC.LX.SP.003.003` — Piper TTS (offline fallback).
//!
//! Licensing: the maintained Piper (`OHF-Voice/piper1-gpl`) is GPL-3.0. This
//! crate is MIT OR Apache-2.0, so Piper is **never linked**; it runs as an
//! external process (`piper --model … --output_raw`, text on stdin, raw
//! 16-bit mono PCM on stdout). Users install the binary themselves.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use futures_util::future::BoxFuture;
use futures_util::FutureExt;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use crate::voice::core::audio::pcm::pcm16_le_to_f32;
use crate::voice::core::tts::{TtsAudio, TtsEngine, TtsError};

/// Default Piper voice sample rate when the model config cannot be read.
pub const DEFAULT_PIPER_SAMPLE_RATE: u32 = 22_050;

/// Piper as an external process.
#[derive(Debug, Clone)]
pub struct PiperTtsEngine {
    pub binary: PathBuf,
    pub model: PathBuf,
    pub config: Option<PathBuf>,
    pub sample_rate: u32,
}

impl PiperTtsEngine {
    /// Build from a `.onnx` voice; reads `audio.sample_rate` from the voice's
    /// JSON config (`config`, or `<model>.json` next to the model).
    pub fn new(
        binary: impl Into<PathBuf>,
        model: impl Into<PathBuf>,
        config: Option<PathBuf>,
    ) -> Self {
        let model = model.into();
        let config_path = config
            .clone()
            .unwrap_or_else(|| PathBuf::from(format!("{}.json", model.display())));
        let sample_rate = read_sample_rate(&config_path).unwrap_or(DEFAULT_PIPER_SAMPLE_RATE);
        Self {
            binary: binary.into(),
            model,
            config,
            sample_rate,
        }
    }

    fn command(&self) -> Command {
        let mut cmd = Command::new(&self.binary);
        cmd.arg("--model").arg(&self.model);
        if let Some(config) = &self.config {
            cmd.arg("--config").arg(config);
        }
        cmd.arg("--output_raw")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        cmd
    }
}

fn read_sample_rate(path: &Path) -> Option<u32> {
    let text = std::fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    value["audio"]["sample_rate"]
        .as_u64()
        .and_then(|r| u32::try_from(r).ok())
}

impl TtsEngine for PiperTtsEngine {
    fn name(&self) -> &'static str {
        "piper"
    }

    fn synthesize<'a>(
        &'a self,
        text: &'a str,
        _voice: Option<&'a str>,
    ) -> BoxFuture<'a, Result<TtsAudio, TtsError>> {
        async move {
            let mut child = self
                .command()
                .spawn()
                .map_err(|e| TtsError::Process(format!("spawn {}: {e}", self.binary.display())))?;
            let mut stdin = child
                .stdin
                .take()
                .ok_or_else(|| TtsError::Process("piper stdin unavailable".into()))?;
            // Piper reads one utterance per line.
            let line = format!("{}\n", text.replace(['\n', '\r'], " "));
            stdin
                .write_all(line.as_bytes())
                .await
                .map_err(|e| TtsError::Process(e.to_string()))?;
            drop(stdin);
            let output = child
                .wait_with_output()
                .await
                .map_err(|e| TtsError::Process(e.to_string()))?;
            if !output.status.success() {
                return Err(TtsError::Process(format!(
                    "piper exited with {}: {}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr).trim()
                )));
            }
            let mut raw = output.stdout;
            if !raw.len().is_multiple_of(2) {
                raw.pop();
            }
            if raw.is_empty() {
                return Err(TtsError::Empty);
            }
            Ok(TtsAudio {
                samples: pcm16_le_to_f32(&raw)?,
                sample_rate: self.sample_rate,
            })
        }
        .boxed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_sample_rate_from_voice_config() {
        let dir = std::env::temp_dir().join(format!("piper-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let model = dir.join("voice.onnx");
        std::fs::write(
            dir.join("voice.onnx.json"),
            r#"{"audio":{"sample_rate":16000}}"#,
        )
        .unwrap();
        let piper = PiperTtsEngine::new("piper", &model, None);
        assert_eq!(piper.sample_rate, 16_000);
        let missing = PiperTtsEngine::new("piper", dir.join("other.onnx"), None);
        assert_eq!(missing.sample_rate, DEFAULT_PIPER_SAMPLE_RATE);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn runs_external_process_and_reads_raw_pcm() {
        let dir = std::env::temp_dir().join(format!("piper-fake-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let script = dir.join("fake-piper.sh");
        // Emits 4 samples of raw PCM16 regardless of input.
        std::fs::write(
            &script,
            "#!/bin/sh\ncat > /dev/null\nprintf '\\000\\100\\000\\300\\000\\000\\377\\177'\n",
        )
        .unwrap();
        std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755))
            .unwrap();
        let piper = PiperTtsEngine::new(&script, dir.join("voice.onnx"), None);
        let audio = piper.synthesize("Hello.", None).await.unwrap();
        assert_eq!(audio.sample_rate, DEFAULT_PIPER_SAMPLE_RATE);
        assert_eq!(audio.samples.len(), 4);
        assert!((audio.samples[0] - 0.5).abs() < 1e-3);
        assert!((audio.samples[1] + 0.5).abs() < 1e-3);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn missing_binary_is_a_process_error() {
        let piper = PiperTtsEngine::new("/nonexistent/piper", "voice.onnx", None);
        assert!(matches!(
            piper.synthesize("hi", None).await,
            Err(TtsError::Process(_))
        ));
    }
}
