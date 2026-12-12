//! Privacy & sharing grantees (#218): `ai:voice-stt`, `ai:voice-tts`.

use central_plugin_sdk::{ContributedGrantee, Host, HostError};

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

    pub fn from_host(host: &dyn Host) -> Result<Self, HostError> {
        Ok(Self {
            stt_enabled: host.contributed_grantee_enabled(GRANTEE_VOICE_STT)?,
            tts_enabled: host.contributed_grantee_enabled(GRANTEE_VOICE_TTS)?,
        })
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

/// Register voice HTTP backends on the privacy surface.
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

fn provider_tier_label(tier: ProviderTier) -> &'static str {
    match tier {
        ProviderTier::Local => "local",
        ProviderTier::PrivateRemote => "private-remote",
        ProviderTier::PublicRemote => "public-remote",
    }
}

/// On plugin activate, ensure STT/TTS grantees exist in the access ledger.
pub fn register_voice_grantees(host: &dyn Host) -> Result<(), HostError> {
    for entry in voice_grantee_catalog() {
        host.ensure_contributed_grantee(ContributedGrantee::new(
            entry.id,
            entry.display_name,
            provider_tier_label(entry.tier),
        ))?;
    }
    Ok(())
}
