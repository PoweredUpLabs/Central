//! Stubs for Privacy & sharing grantees (#218): `ai:voice-stt`, `ai:voice-tts`.

use crate::agent::provider::ProviderTier;

pub const GRANTEE_VOICE_STT: &str = "ai:voice-stt";
pub const GRANTEE_VOICE_TTS: &str = "ai:voice-tts";

/// Whether each voice grantee is enabled for the next turn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VoiceGrantees {
    pub stt_enabled: bool,
    pub tts_enabled: bool,
}

impl VoiceGrantees {
    pub fn all_enabled() -> Self {
        Self {
            stt_enabled: true,
            tts_enabled: true,
        }
    }

    pub fn block_message(&self) -> Option<&'static str> {
        if !self.stt_enabled {
            return Some("Voice paused: speech-to-text is disabled in Privacy & sharing.");
        }
        if !self.tts_enabled {
            return Some("Voice paused: text-to-speech is disabled in Privacy & sharing.");
        }
        None
    }
}

/// Register voice HTTP backends on the privacy surface (wired in #218 step 5).
#[derive(Debug, Clone)]
pub struct VoiceGranteeDescriptor {
    pub id: &'static str,
    pub display_name: &'static str,
    pub tier: ProviderTier,
}

pub fn voice_grantee_catalog() -> [VoiceGranteeDescriptor; 2] {
    [
        VoiceGranteeDescriptor {
            id: GRANTEE_VOICE_STT,
            display_name: "Speech-to-text (remote)",
            tier: ProviderTier::PublicRemote,
        },
        VoiceGranteeDescriptor {
            id: GRANTEE_VOICE_TTS,
            display_name: "Text-to-speech (remote)",
            tier: ProviderTier::PublicRemote,
        },
    ]
}
