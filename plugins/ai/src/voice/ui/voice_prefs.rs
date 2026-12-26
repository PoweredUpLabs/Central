//! Persist Central Talk prefs beside the vault (`voice.env`).

use std::fs;
use std::path::{Path, PathBuf};

use crate::voice::server::config::SttEngineChoice;

fn resolve_vault_data_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("CENTRAL_DATA_DIR") {
        if !custom.trim().is_empty() {
            return PathBuf::from(custom);
        }
    }
    if !vault_keys::real_profile_in_use() {
        return vault_keys::isolated_profile_dir().join("vault");
    }
    #[cfg(windows)]
    {
        let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
        return PathBuf::from(appdata).join("Central");
    }
    #[cfg(not(windows))]
    {
        let base = std::env::var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
                    .join(".local/share")
            });
        base.join("central").join("vault")
    }
}

pub const VOICE_ENV_FILE: &str = "voice.env";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoicePrefs {
    pub edge_tts_voice: String,
    pub stt_engine: SttEngineChoice,
}

impl Default for VoicePrefs {
    fn default() -> Self {
        Self {
            edge_tts_voice: "en-US-AriaNeural".into(),
            stt_engine: SttEngineChoice::SuperWhisper,
        }
    }
}

pub fn voice_env_path() -> PathBuf {
    resolve_vault_data_dir().join(VOICE_ENV_FILE)
}

pub fn load_voice_prefs() -> VoicePrefs {
    load_voice_prefs_from(&voice_env_path())
}

pub fn load_voice_prefs_from(path: &Path) -> VoicePrefs {
    let mut prefs = VoicePrefs::default();
    let Ok(text) = fs::read_to_string(path) else {
        return prefs;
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
            "EDGE_TTS_VOICE" if !value.is_empty() => prefs.edge_tts_voice = value.to_string(),
            "STT_BACKEND" if !value.is_empty() => {
                if let Ok(choice) = SttEngineChoice::from_env_str(value) {
                    prefs.stt_engine = choice;
                }
            }
            _ => {}
        }
    }
    prefs
}

pub fn save_voice_prefs(prefs: &VoicePrefs) -> Result<PathBuf, String> {
    let path = voice_env_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = format!(
        "# Central Talk settings (shell UI)\nEDGE_TTS_VOICE={}\nSTT_BACKEND={}\n",
        prefs.edge_tts_voice,
        prefs.stt_engine.env_value()
    );
    fs::write(&path, body).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Apply prefs to the current process environment (voice-server `from_env` reads these).
pub fn apply_voice_prefs_to_env(prefs: &VoicePrefs) {
    std::env::set_var("EDGE_TTS_VOICE", &prefs.edge_tts_voice);
    std::env::set_var("STT_BACKEND", prefs.stt_engine.env_value());
}

pub fn apply_voice_env_file_if_present() {
    let prefs = load_voice_prefs();
    apply_voice_prefs_to_env(&prefs);
}

pub const EDGE_VOICE_OPTIONS: &[&str] = &[
    "en-US-AriaNeural",
    "en-US-GuyNeural",
    "en-US-JennyNeural",
    "en-US-EricNeural",
    "en-GB-SoniaNeural",
    "en-GB-RyanNeural",
];

#[cfg(test)]
mod tests {
    use super::*;

    /// `CNTRL-B-009`: a test never reads or writes the person's own `voice.env`.
    #[test]
    fn cntrl_b_009_voice_env_is_isolated_outside_the_app() {
        if std::env::var_os("CENTRAL_DATA_DIR").is_none() {
            assert!(voice_env_path().starts_with(vault_keys::isolated_profile_dir()));
        }
    }
}
