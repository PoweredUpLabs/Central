//! Live STT → agent → TTS turn using the bound shell host.

use std::sync::Arc;

use central_plugin_sdk::{Host, SettingValue};
use tokio_util::sync::CancellationToken;

use crate::agent::presets::cloud_preset_by_id;
use crate::agent::provider::{
    build_provider, ProviderConnection, ProviderEntry, ProviderKind, ProviderTier, ProviderWire,
};
use crate::assistant::{AssistantModelChoice, MODEL_CHOICE_KEY};
use crate::voice::app::audio_focus::AudioFocus;
use crate::voice::app::central_talk_voice::CentralTalkVoiceController;
use crate::voice::app::grantees::VoiceGrantees;
use crate::voice::app::host_ctx::{self, AI_PLUGIN_ID};
use crate::voice::app::pcm_buffer::ListenPcmBuffer;
use crate::voice::app::turn_loop::{TurnError, TurnLoop, TurnResult};
use crate::voice::central_talk_env::{CentralTalkVoiceEnv, SECRET_STT_API_KEY, SECRET_TTS_API_KEY};
use crate::voice::core::llm::client::DEFAULT_LLM_BASE_URL;
use crate::voice::core::stt::{SpeechToText, SttError};
use crate::voice::core::stt_openai::{OpenAiStt, OpenAiSttConfig};
use crate::voice::core::tts::edge::EdgeTtsEngine;
use crate::voice::core::tts::openai::OpenAiTtsConfig;
use crate::voice::core::tts::piper::PiperTtsEngine;
use crate::voice::core::tts::{build_voice_tts, TtsEngine};

struct EmptyStt;

impl SpeechToText for EmptyStt {
    fn transcribe(&self, _pcm_16k: &[f32]) -> Result<String, SttError> {
        Err(SttError::Transcribe(
            "speech-to-text is not configured (set STT base URL)".into(),
        ))
    }
}

pub struct LiveEngines {
    pub stt: Arc<dyn SpeechToText>,
    pub tts: Arc<dyn TtsEngine>,
    pub agent: Box<dyn crate::agent::provider::AgentProvider>,
}

fn openai_stt_from_host(host: &dyn Host, env: &CentralTalkVoiceEnv) -> Option<OpenAiSttConfig> {
    let base_url = std::env::var("STT_BASE_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .or_else(|| (!env.stt_base_url.trim().is_empty()).then(|| env.stt_base_url.clone()))?;
    let model = std::env::var("STT_MODEL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| {
            if env.stt_model.trim().is_empty() {
                crate::voice::core::stt_openai::DEFAULT_OPENAI_STT_MODEL.to_string()
            } else {
                env.stt_model.clone()
            }
        });
    let api_key = host.secret(SECRET_STT_API_KEY).ok().flatten().or_else(|| {
        std::env::var("STT_API_KEY")
            .ok()
            .filter(|v| !v.trim().is_empty())
    });
    Some(OpenAiSttConfig {
        base_url,
        model,
        api_key,
    })
}

fn openai_tts_from_host(host: &dyn Host, env: &CentralTalkVoiceEnv) -> Option<OpenAiTtsConfig> {
    let base_url = std::env::var("TTS_BASE_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .or_else(|| (!env.tts_base_url.trim().is_empty()).then(|| env.tts_base_url.clone()))?;
    let model = std::env::var("TTS_MODEL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| env.tts_model.clone());
    let voice = std::env::var("TTS_VOICE")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| env.tts_voice.clone());
    let api_key = host.secret(SECRET_TTS_API_KEY).ok().flatten().or_else(|| {
        std::env::var("TTS_API_KEY")
            .ok()
            .filter(|v| !v.trim().is_empty())
    });
    Some(OpenAiTtsConfig {
        base_url,
        model,
        voice,
        api_key,
    })
}

fn piper_from_env() -> Option<Arc<dyn TtsEngine>> {
    let model = std::env::var("PIPER_MODEL_PATH")
        .ok()
        .filter(|v| !v.trim().is_empty())?;
    let binary = std::env::var("PIPER_BINARY").unwrap_or_else(|_| "piper".into());
    Some(Arc::new(PiperTtsEngine::new(binary, model, None)))
}

fn agent_connection_from_host(host: &dyn Host) -> Result<ProviderConnection, String> {
    let choice = match host.setting(MODEL_CHOICE_KEY) {
        Some(SettingValue::Text(raw)) => AssistantModelChoice::parse(&raw),
        _ => AssistantModelChoice::Remote,
    };
    match choice {
        AssistantModelChoice::Local => {
            let base_url = std::env::var("LLM_BASE_URL")
                .ok()
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| DEFAULT_LLM_BASE_URL.to_string());
            let model = std::env::var("LLM_MODEL")
                .ok()
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| "gpt-4o-mini".into());
            let api_key = std::env::var("LLM_API_KEY")
                .ok()
                .filter(|v| !v.trim().is_empty());
            Ok(ProviderConnection {
                entry: ProviderEntry {
                    id: "local-bridge".into(),
                    display_name: "Local LLM bridge".into(),
                    wire: ProviderWire::OpenAiCompat,
                    base_url,
                    tier: ProviderTier::Local,
                    kind: ProviderKind::Custom,
                    requires_api_key: false,
                    default_models: vec![model.clone()],
                },
                api_key,
                model,
            })
        }
        AssistantModelChoice::Remote => {
            let _preset =
                cloud_preset_by_id("openai").ok_or_else(|| "openai preset missing".to_string())?;
            let entry = crate::agent::provider::ProviderRegistry::entry_for_preset("openai")
                .ok_or_else(|| "openai preset missing".to_string())?;
            let model = entry
                .default_models
                .first()
                .cloned()
                .unwrap_or_else(|| "gpt-4o-mini".into());
            let api_key = std::env::var("LLM_API_KEY")
                .ok()
                .filter(|v| !v.trim().is_empty());
            Ok(ProviderConnection {
                entry,
                api_key,
                model,
            })
        }
    }
}

pub fn build_live_engines(host: &dyn Host) -> Result<LiveEngines, String> {
    let env = CentralTalkVoiceEnv::load();
    let stt: Arc<dyn SpeechToText> = if let Some(config) = openai_stt_from_host(host, &env) {
        Arc::new(OpenAiStt::new(config))
    } else {
        Arc::new(EmptyStt)
    };
    let edge = Arc::new(EdgeTtsEngine::default());
    let piper = piper_from_env();
    let openai_tts = openai_tts_from_host(host, &env);
    let tts = build_voice_tts(edge, piper, openai_tts);
    let connection = agent_connection_from_host(host)?;
    let agent = build_provider(&connection).map_err(|e| e.to_string())?;
    Ok(LiveEngines { stt, tts, agent })
}

/// Run one live utterance (used from UI and tests).
pub async fn run_live_turn(
    host: &dyn Host,
    loop_: &TurnLoop,
    pcm: &[f32],
    grantees: VoiceGrantees,
    turn_had_private_content: bool,
    cancel: CancellationToken,
) -> Result<TurnResult, TurnError> {
    let engines = build_live_engines(host).map_err(TurnError::Agent)?;
    loop_
        .run_utterance(
            engines.stt.as_ref(),
            engines.agent.as_ref(),
            engines.tts.as_ref(),
            pcm,
            grantees,
            turn_had_private_content,
            cancel,
        )
        .await
}

pub fn spawn_live_turn_on_ptt_release(
    ctrl: Arc<CentralTalkVoiceController>,
    focus: AudioFocus,
    pcm_buffer: ListenPcmBuffer,
) {
    let Ok(rt) = tokio::runtime::Handle::try_current() else {
        tracing::warn!("live voice turn skipped: no tokio runtime");
        ctrl.apply_error("Voice unavailable (no async runtime)");
        return;
    };
    rt.spawn(async move {
        let Some(plugin_host) = host_ctx::plugin_host() else {
            ctrl.apply_error("Voice unavailable (AI host not bound)");
            return;
        };
        let host = plugin_host.host_for(AI_PLUGIN_ID);
        let grantees = VoiceGrantees::from_host(&host).unwrap_or(VoiceGrantees::all_enabled());
        let loop_ = ctrl.turn_loop();
        let pcm = pcm_buffer.synthetic_utterance_if_empty();
        let cancel = CancellationToken::new();
        match run_live_turn(&host, &loop_, &pcm, grantees, false, cancel).await {
            Ok(turn) => {
                let conv = ctrl.conversation_id();
                let focus_id = crate::voice::app::audio_focus::ConversationId(conv);
                if focus.holds_focus(&focus_id)
                    && !ctrl.is_background()
                    && turn.spoken_sentence_count > 0
                {
                    tracing::debug!(
                        sentences = turn.spoken_sentence_count,
                        "TTS synthesized for focused Central Talk session"
                    );
                }
                ctrl.complete_turn(&turn);
            }
            Err(TurnError::Blocked(msg)) => ctrl.apply_error(msg),
            Err(e) => ctrl.apply_error(&e.to_string()),
        }
    });
}
