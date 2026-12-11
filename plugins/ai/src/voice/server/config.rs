//! Dewey: `VC.LX.AG.010.002` — hermes-talk binding (`TALK_PROVIDER=local`).
//!
//! Environment configuration. Defaults line up with hermes-talk's local lane:
//! it connects to `ws://127.0.0.1:8765/v1/realtime`, speaks the OpenAI GA
//! event names, and sends `Authorization: Bearer $TALK_LOCAL_API_KEY` only
//! when that variable is set (matched here by `VOICE_API_KEY`).

use std::path::PathBuf;

use crate::voice::core::llm::client::{LlmConfig, DEFAULT_LLM_BASE_URL};
use crate::voice::core::session::input::InputConfig;
use crate::voice::core::session::response::ResponseConfig;
use crate::voice::core::stt_openai::{OpenAiSttConfig, DEFAULT_OPENAI_STT_MODEL};
use crate::voice::core::tts::edge::DEFAULT_EDGE_VOICE;
use crate::voice::core::tts::openai::{
    OpenAiTtsConfig, DEFAULT_OPENAI_TTS_MODEL, DEFAULT_OPENAI_TTS_VOICE,
};

use crate::voice::server::protocol::Dialect;

/// User-selectable STT engine (shell settings / `STT_BACKEND`). Distinct from
/// `crate::voice::core::stt::SttBackend` (whisper-rs CPU/GPU instance).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SttEngineChoice {
    /// whisper-rs path (`WHISPER_MODEL_PATH`, `--features whisper`).
    #[default]
    SuperWhisper,
    /// Documented adapter stub until a faster-whisper bridge lands.
    FasterWhisper,
    /// Piper is offline TTS only; selecting it for STT surfaces a clear error.
    Piper,
}

impl SttEngineChoice {
    pub fn env_value(self) -> &'static str {
        match self {
            SttEngineChoice::SuperWhisper => "super-whisper",
            SttEngineChoice::FasterWhisper => "faster-whisper",
            SttEngineChoice::Piper => "piper",
        }
    }

    pub fn ui_label(self) -> &'static str {
        match self {
            SttEngineChoice::SuperWhisper => "Super Whisper",
            SttEngineChoice::FasterWhisper => "Faster Whisper",
            SttEngineChoice::Piper => "Piper (TTS only — STT blocked)",
        }
    }

    pub fn from_env_str(raw: &str) -> Result<Self, ConfigError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "super-whisper" | "super_whisper" | "whisper" | "superwhisper" => {
                Ok(SttEngineChoice::SuperWhisper)
            }
            "faster-whisper" | "faster_whisper" | "fasterwhisper" => {
                Ok(SttEngineChoice::FasterWhisper)
            }
            "piper" => Ok(SttEngineChoice::Piper),
            other => Err(invalid(
                "STT_BACKEND",
                other,
                "expected `super-whisper`, `faster-whisper`, or `piper`",
            )),
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            SttEngineChoice::SuperWhisper => SttEngineChoice::FasterWhisper,
            SttEngineChoice::FasterWhisper => SttEngineChoice::Piper,
            SttEngineChoice::Piper => SttEngineChoice::SuperWhisper,
        }
    }
}

pub const DEFAULT_BIND_ADDR: &str = "127.0.0.1:8765";
pub const DEFAULT_INSTRUCTIONS: &str = "You are a helpful voice assistant. Reply in short, natural spoken sentences without markdown, lists, or emoji.";

/// Where `/v1/realtime` is implemented for this process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VoiceProvider {
    #[default]
    Local,
    Grok,
    /// Try Grok first; on connect failure use the local `voice-core` pipeline.
    GrokThenLocal,
}

impl VoiceProvider {
    pub fn uses_grok(self) -> bool {
        matches!(self, VoiceProvider::Grok | VoiceProvider::GrokThenLocal)
    }

    pub fn fallback_local(self) -> bool {
        matches!(self, VoiceProvider::GrokThenLocal)
    }
}

#[derive(Debug, Clone)]
pub struct GrokConfig {
    pub api_key: String,
    pub model: String,
}

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub bind_addr: String,
    pub provider: VoiceProvider,
    pub grok: Option<GrokConfig>,
    /// Required bearer token; `None` accepts unauthenticated loopback clients.
    pub api_key: Option<String>,
    pub dialect: Dialect,
    pub model: String,
    pub instructions: String,
    pub llm: LlmConfig,
    pub whisper_model: Option<PathBuf>,
    pub whisper_language: Option<String>,
    pub whisper_use_gpu: crate::voice::core::stt::WhisperUseGpu,
    pub whisper_gpu_backend: Option<crate::voice::core::stt::SttBackend>,
    pub whisper_gpu_device: i32,
    pub edge_voice: String,
    pub stt_engine: SttEngineChoice,
    pub piper_bin: PathBuf,
    pub piper_model: Option<PathBuf>,
    pub piper_config: Option<PathBuf>,
    pub openai_stt_base_url: Option<String>,
    pub openai_stt_model: Option<String>,
    pub openai_stt_api_key: Option<String>,
    pub openai_tts_base_url: Option<String>,
    pub openai_tts_model: Option<String>,
    pub openai_tts_voice: Option<String>,
    pub openai_tts_api_key: Option<String>,
    pub input: InputConfig,
    pub response: ResponseConfig,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind_addr: DEFAULT_BIND_ADDR.into(),
            provider: VoiceProvider::Local,
            grok: None,
            api_key: None,
            dialect: Dialect::Ga,
            model: "poweredup-voice".into(),
            instructions: DEFAULT_INSTRUCTIONS.into(),
            llm: LlmConfig::default(),
            whisper_model: None,
            whisper_language: Some("en".into()),
            whisper_use_gpu: crate::voice::core::stt::WhisperUseGpu::Auto,
            whisper_gpu_backend: None,
            whisper_gpu_device: 0,
            edge_voice: DEFAULT_EDGE_VOICE.into(),
            stt_engine: SttEngineChoice::SuperWhisper,
            piper_bin: PathBuf::from("piper"),
            piper_model: None,
            piper_config: None,
            openai_stt_base_url: None,
            openai_stt_model: None,
            openai_stt_api_key: None,
            openai_tts_base_url: None,
            openai_tts_model: None,
            openai_tts_voice: None,
            openai_tts_api_key: None,
            input: InputConfig::default(),
            response: ResponseConfig::default(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("invalid {name}={value:?}: {reason}")]
pub struct ConfigError {
    pub name: &'static str,
    pub value: String,
    pub reason: String,
}

impl ServerConfig {
    pub fn openai_stt_config(&self) -> Option<OpenAiSttConfig> {
        let base_url = self.openai_stt_base_url.as_ref()?;
        Some(OpenAiSttConfig {
            base_url: base_url.clone(),
            model: self
                .openai_stt_model
                .clone()
                .unwrap_or_else(|| DEFAULT_OPENAI_STT_MODEL.into()),
            api_key: self.openai_stt_api_key.clone(),
        })
    }

    pub fn openai_tts_config(&self) -> Option<OpenAiTtsConfig> {
        let base_url = self.openai_tts_base_url.as_ref()?;
        Some(OpenAiTtsConfig {
            base_url: base_url.clone(),
            model: self
                .openai_tts_model
                .clone()
                .unwrap_or_else(|| DEFAULT_OPENAI_TTS_MODEL.into()),
            voice: self
                .openai_tts_voice
                .clone()
                .unwrap_or_else(|| DEFAULT_OPENAI_TTS_VOICE.into()),
            api_key: self.openai_tts_api_key.clone(),
        })
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Build from any key lookup (tests pass a map). Empty values count as unset.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let get = |key: &str| {
            lookup(key)
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
        };
        let mut config = Self::default();

        if let Some(v) = get("VOICE_BIND_ADDR") {
            config.bind_addr = v;
        }
        if let Some(v) = get("VOICE_PROVIDER") {
            config.provider = match v.to_ascii_lowercase().as_str() {
                "local" => VoiceProvider::Local,
                "grok" => VoiceProvider::Grok,
                "grok-then-local" | "local-then-grok" => VoiceProvider::GrokThenLocal,
                _ => {
                    return Err(invalid(
                        "VOICE_PROVIDER",
                        &v,
                        "expected `local`, `grok`, or `grok-then-local`",
                    ))
                }
            };
        }
        if let Some(key) = get("XAI_API_KEY") {
            let model = get("GROK_VOICE_MODEL").unwrap_or_else(|| "grok-voice-3.0".into());
            config.grok = Some(GrokConfig {
                api_key: key,
                model,
            });
        } else if config.provider.uses_grok() {
            return Err(invalid(
                "XAI_API_KEY",
                "",
                "required when VOICE_PROVIDER is `grok` or `grok-then-local`",
            ));
        }
        config.api_key = get("VOICE_API_KEY");
        if let Some(v) = get("VOICE_EVENT_DIALECT") {
            config.dialect = match v.to_ascii_lowercase().as_str() {
                "ga" => Dialect::Ga,
                "beta" => Dialect::Beta,
                _ => {
                    return Err(invalid(
                        "VOICE_EVENT_DIALECT",
                        &v,
                        "expected `ga` or `beta`",
                    ))
                }
            };
        }
        if let Some(v) = get("VOICE_INSTRUCTIONS") {
            config.instructions = v;
        }

        config.llm.base_url = get("LLM_BASE_URL").unwrap_or_else(|| DEFAULT_LLM_BASE_URL.into());
        config.llm.api_key = get("LLM_API_KEY");
        if let Some(v) = get("LLM_MODEL") {
            config.llm.model = v;
        }
        if let Some(v) = get("LLM_TEMPERATURE") {
            config.llm.temperature = Some(parse("LLM_TEMPERATURE", &v)?);
        }

        config.whisper_model = get("WHISPER_MODEL_PATH").map(PathBuf::from);
        if let Some(v) = get("WHISPER_LANGUAGE") {
            config.whisper_language = (v != "auto").then_some(v);
        }
        if let Some(v) = get("WHISPER_USE_GPU") {
            config.whisper_use_gpu = crate::voice::core::stt::WhisperUseGpu::parse_env(&v)
                .map_err(|e| invalid("WHISPER_USE_GPU", &v, &e.to_string()))?;
        }
        if let Some(v) = get("WHISPER_GPU_BACKEND") {
            let backend = crate::voice::core::stt::SttBackend::parse_env(&v)
                .map_err(|e| invalid("WHISPER_GPU_BACKEND", &v, &e.to_string()))?;
            config.whisper_gpu_backend = Some(backend);
        }
        if let Some(v) = get("WHISPER_GPU_DEVICE") {
            config.whisper_gpu_device = crate::voice::core::stt::parse_whisper_gpu_device(&v)
                .map_err(|e| invalid("WHISPER_GPU_DEVICE", &v, &e.to_string()))?;
        }

        if let Some(v) = get("EDGE_TTS_VOICE") {
            config.edge_voice = v;
        }
        if let Some(v) = get("STT_BACKEND") {
            config.stt_engine = SttEngineChoice::from_env_str(&v)?;
        }
        if let Some(v) = get("PIPER_BIN") {
            config.piper_bin = PathBuf::from(v);
        }
        config.piper_model = get("PIPER_MODEL_PATH").map(PathBuf::from);
        config.piper_config = get("PIPER_CONFIG_PATH").map(PathBuf::from);

        config.openai_stt_base_url = get("STT_BASE_URL");
        config.openai_stt_model = get("STT_MODEL");
        config.openai_stt_api_key = get("STT_API_KEY");
        config.openai_tts_base_url = get("TTS_BASE_URL");
        config.openai_tts_model = get("TTS_MODEL");
        config.openai_tts_voice = get("TTS_VOICE");
        config.openai_tts_api_key = get("TTS_API_KEY");

        if let Some(v) = get("VAD_SILENCE_MS") {
            config.input.silence_ms = parse("VAD_SILENCE_MS", &v)?;
        }
        if let Some(v) = get("VAD_PREFIX_PADDING_MS") {
            config.input.prefix_padding_ms = parse("VAD_PREFIX_PADDING_MS", &v)?;
        }
        if let Some(v) = get("VAD_THRESHOLD") {
            config.input.vad_threshold = parse("VAD_THRESHOLD", &v)?;
        }
        if let Some(v) = get("BARGE_IN_MS") {
            config.input.barge_in_ms = parse("BARGE_IN_MS", &v)?;
        }
        if let Some(v) = get("OUTPUT_FRAME_MS") {
            let ms: u32 = parse("OUTPUT_FRAME_MS", &v)?;
            if !(20..=40).contains(&ms) {
                return Err(invalid("OUTPUT_FRAME_MS", &v, "must be 20–40"));
            }
            config.response.frame_ms = ms;
        }
        if let Some(v) = get("OUTPUT_PACE_LEAD_MS") {
            config.response.pace_lead_ms = if v == "off" {
                None
            } else {
                Some(parse("OUTPUT_PACE_LEAD_MS", &v)?)
            };
        }
        Ok(config)
    }
}

fn invalid(name: &'static str, value: &str, reason: &str) -> ConfigError {
    ConfigError {
        name,
        value: value.to_string(),
        reason: reason.to_string(),
    }
}

fn parse<T: std::str::FromStr>(name: &'static str, value: &str) -> Result<T, ConfigError>
where
    T::Err: std::fmt::Display,
{
    value
        .parse()
        .map_err(|e: T::Err| invalid(name, value, &e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn from(pairs: &[(&str, &str)]) -> Result<ServerConfig, ConfigError> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        ServerConfig::from_lookup(|k| map.get(k).cloned())
    }

    #[test]
    fn defaults_match_hermes_talk_local_lane() {
        let config = from(&[]).unwrap();
        assert_eq!(config.bind_addr, "127.0.0.1:8765");
        assert_eq!(config.llm.base_url, "http://127.0.0.1:8080/v1");
        assert_eq!(config.dialect, Dialect::Ga);
        assert_eq!(config.input.silence_ms, 500);
        assert_eq!(config.input.prefix_padding_ms, 300);
        assert_eq!(config.input.barge_in_ms, 200);
        assert!(config.api_key.is_none());
    }

    #[test]
    fn reads_overrides_and_treats_blank_as_unset() {
        let config = from(&[
            ("LLM_BASE_URL", "http://10.0.0.2:11434/v1"),
            ("LLM_API_KEY", "  "),
            ("VAD_SILENCE_MS", "800"),
            ("OUTPUT_FRAME_MS", "40"),
            ("OUTPUT_PACE_LEAD_MS", "off"),
            ("VOICE_EVENT_DIALECT", "beta"),
            ("WHISPER_LANGUAGE", "auto"),
        ])
        .unwrap();
        assert_eq!(config.llm.base_url, "http://10.0.0.2:11434/v1");
        assert!(config.llm.api_key.is_none());
        assert_eq!(config.input.silence_ms, 800);
        assert_eq!(config.response.frame_ms, 40);
        assert_eq!(config.response.pace_lead_ms, None);
        assert_eq!(config.dialect, Dialect::Beta);
        assert_eq!(config.whisper_language, None);
    }

    #[test]
    fn rejects_bad_values() {
        assert!(from(&[("VAD_SILENCE_MS", "soon")]).is_err());
        assert!(from(&[("OUTPUT_FRAME_MS", "10")]).is_err());
        assert!(from(&[("VOICE_EVENT_DIALECT", "v2")]).is_err());
    }

    #[test]
    fn reads_whisper_gpu_env() {
        use crate::voice::core::stt::{SttBackend, WhisperUseGpu};

        let config = from(&[
            ("WHISPER_USE_GPU", "false"),
            ("WHISPER_GPU_BACKEND", "cpu"),
            ("WHISPER_GPU_DEVICE", "1"),
        ])
        .unwrap();
        assert_eq!(config.whisper_use_gpu, WhisperUseGpu::Off);
        assert_eq!(config.whisper_gpu_backend, Some(SttBackend::Cpu));
        assert_eq!(config.whisper_gpu_device, 1);
    }

    #[test]
    fn rejects_invalid_whisper_gpu_env() {
        assert!(from(&[("WHISPER_USE_GPU", "sometimes")]).is_err());
        assert!(from(&[("WHISPER_GPU_BACKEND", "tensor")]).is_err());
        assert!(from(&[("WHISPER_GPU_DEVICE", "-1")]).is_err());
    }
}
