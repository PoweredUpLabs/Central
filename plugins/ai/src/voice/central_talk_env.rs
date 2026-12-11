//! Central Talk voice settings in `voice.env` (non-secrets). API keys use `Host::secret`.

use std::fs;
use std::path::Path;

use crate::voice::ui::voice_env_path;

pub const KEY_STT_BASE_URL: &str = "STT_BASE_URL";
pub const KEY_STT_MODEL: &str = "STT_MODEL";
pub const KEY_TTS_BASE_URL: &str = "TTS_BASE_URL";
pub const KEY_TTS_MODEL: &str = "TTS_MODEL";
pub const KEY_TTS_VOICE: &str = "TTS_VOICE";
pub const KEY_VOICE_MODE: &str = "VOICE_MODE";
pub const KEY_VOICE_STOP_PHRASE: &str = "VOICE_STOP_PHRASE";

pub const SECRET_STT_API_KEY: &str = "voice.stt.api_key";
pub const SECRET_TTS_API_KEY: &str = "voice.tts.api_key";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CentralTalkVoiceEnv {
    pub stt_base_url: String,
    pub stt_model: String,
    pub tts_base_url: String,
    pub tts_model: String,
    pub tts_voice: String,
    pub voice_mode: String,
    pub voice_stop_phrase: String,
}

impl CentralTalkVoiceEnv {
    pub fn load() -> Self {
        load_from(&voice_env_path())
    }
}

pub fn load_from(path: &Path) -> CentralTalkVoiceEnv {
    let mut env = CentralTalkVoiceEnv {
        voice_mode: "push-to-talk".into(),
        voice_stop_phrase: "stop".into(),
        ..CentralTalkVoiceEnv::default()
    };
    let Ok(text) = fs::read_to_string(path) else {
        return env;
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            KEY_STT_BASE_URL => env.stt_base_url = value.to_string(),
            KEY_STT_MODEL => env.stt_model = value.to_string(),
            KEY_TTS_BASE_URL => env.tts_base_url = value.to_string(),
            KEY_TTS_MODEL => env.tts_model = value.to_string(),
            KEY_TTS_VOICE => env.tts_voice = value.to_string(),
            KEY_VOICE_MODE if !value.is_empty() => env.voice_mode = value.to_string(),
            KEY_VOICE_STOP_PHRASE if !value.is_empty() => env.voice_stop_phrase = value.to_string(),
            _ => {}
        }
    }
    env
}

pub fn save(env: &CentralTalkVoiceEnv) -> Result<(), String> {
    let path = voice_env_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = format!(
        "# Central voice settings (Central Talk + voice-server)\n\
         {KEY_STT_BASE_URL}={}\n\
         {KEY_STT_MODEL}={}\n\
         {KEY_TTS_BASE_URL}={}\n\
         {KEY_TTS_MODEL}={}\n\
         {KEY_TTS_VOICE}={}\n\
         {KEY_VOICE_MODE}={}\n\
         {KEY_VOICE_STOP_PHRASE}={}\n",
        env.stt_base_url,
        env.stt_model,
        env.tts_base_url,
        env.tts_model,
        env.tts_voice,
        env.voice_mode,
        env.voice_stop_phrase,
    );
    fs::write(&path, body).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn apply_to_process(env: &CentralTalkVoiceEnv) {
    for (key, value) in [
        (KEY_STT_BASE_URL, &env.stt_base_url),
        (KEY_STT_MODEL, &env.stt_model),
        (KEY_TTS_BASE_URL, &env.tts_base_url),
        (KEY_TTS_MODEL, &env.tts_model),
        (KEY_TTS_VOICE, &env.tts_voice),
        (KEY_VOICE_MODE, &env.voice_mode),
        (KEY_VOICE_STOP_PHRASE, &env.voice_stop_phrase),
    ] {
        if !value.is_empty() {
            std::env::set_var(key, value);
        }
    }
}
