//! In-app voice turn: STT → agent → sentence split → TTS (no `cpal` yet).

use tokio_util::sync::CancellationToken;

use crate::agent::provider::{
    AgentProvider, ChatMessage, ProviderEvent, ProviderRequest, ProviderTier,
};
use crate::voice::app::grantees::VoiceGrantees;
use crate::voice::core::llm::splitter::split_sentences;
use crate::voice::core::session::barge_in::BargeInPolicy;
use crate::voice::core::stt::{SpeechToText, SttError};
use crate::voice::core::tts::{TtsEngine, TtsError};

/// Dewey: `PLG.AIX.650.101.COR` — voice turn states for the Central Talk bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TurnPhase {
    #[default]
    Idle,
    Listening,
    Thinking,
    Speaking,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnResult {
    pub user_text: String,
    pub assistant_text: String,
    pub phases: Vec<TurnPhase>,
    pub tts_skipped_reason: Option<String>,
    pub spoken_sentence_count: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum TurnError {
    #[error("speech-to-text failed: {0}")]
    Stt(#[from] SttError),
    #[error("agent failed: {0}")]
    Agent(String),
    #[error("text-to-speech failed: {0}")]
    Tts(#[from] TtsError),
    #[error("voice blocked: {0}")]
    Blocked(&'static str),
}

#[derive(Debug, Clone)]
pub struct TurnLoopConfig {
    pub stop_phrase: String,
    pub barge_in: BargeInPolicy,
    pub tts_tier: ProviderTier,
}

impl Default for TurnLoopConfig {
    fn default() -> Self {
        Self {
            stop_phrase: "stop".into(),
            barge_in: BargeInPolicy::default(),
            tts_tier: ProviderTier::PublicRemote,
        }
    }
}

/// Runs one utterance through STT, the agent, and optional TTS without microphone I/O.
pub struct TurnLoop {
    pub config: TurnLoopConfig,
}

impl TurnLoop {
    pub fn new(config: TurnLoopConfig) -> Self {
        Self { config }
    }

    pub fn stop_phrase_match(&self, transcript: &str) -> bool {
        transcript
            .trim()
            .eq_ignore_ascii_case(self.config.stop_phrase.trim())
    }

    pub fn private_tts_allowed(&self, turn_had_private_content: bool) -> bool {
        if !turn_had_private_content {
            return true;
        }
        matches!(
            self.config.tts_tier,
            ProviderTier::Local | ProviderTier::PrivateRemote
        )
    }

    pub async fn run_utterance(
        &self,
        stt: &dyn SpeechToText,
        agent: &dyn AgentProvider,
        tts: &dyn TtsEngine,
        pcm_16k: &[f32],
        grantees: VoiceGrantees,
        turn_had_private_content: bool,
        cancel: CancellationToken,
    ) -> Result<TurnResult, TurnError> {
        if let Some(msg) = grantees.block_message() {
            return Err(TurnError::Blocked(msg));
        }

        let mut phases = vec![TurnPhase::Listening];
        let user_text = stt.transcribe(pcm_16k)?;
        if self.stop_phrase_match(&user_text) {
            return Ok(TurnResult {
                user_text,
                assistant_text: String::new(),
                phases,
                tts_skipped_reason: Some("Stop phrase".into()),
                spoken_sentence_count: 0,
            });
        }

        phases.push(TurnPhase::Thinking);
        let assistant_text = collect_agent_text(agent, &user_text, &cancel).await?;
        if cancel.is_cancelled() {
            phases.push(TurnPhase::Listening);
            return Ok(TurnResult {
                user_text,
                assistant_text,
                phases,
                tts_skipped_reason: Some("Interrupted".into()),
                spoken_sentence_count: 0,
            });
        }

        let mut tts_skipped_reason = None;
        let mut spoken_sentence_count = 0;
        if !self.private_tts_allowed(turn_had_private_content) {
            tts_skipped_reason = Some("Not spoken: private content".into());
        } else if grantees.tts_enabled {
            phases.push(TurnPhase::Speaking);
            for sentence in split_sentences(&assistant_text) {
                if cancel.is_cancelled() {
                    phases.push(TurnPhase::Listening);
                    tts_skipped_reason = Some("Interrupted".into());
                    break;
                }
                tts.synthesize(&sentence, None).await?;
                spoken_sentence_count += 1;
            }
        }

        if phases.last() != Some(&TurnPhase::Listening) {
            phases.push(TurnPhase::Idle);
        }
        Ok(TurnResult {
            user_text,
            assistant_text,
            phases,
            tts_skipped_reason,
            spoken_sentence_count,
        })
    }
}

async fn collect_agent_text(
    agent: &dyn AgentProvider,
    user_text: &str,
    cancel: &CancellationToken,
) -> Result<String, TurnError> {
    let request = ProviderRequest {
        messages: vec![ChatMessage {
            role: "user".into(),
            content: user_text.to_string(),
        }],
        tools: None,
    };
    let mut stream = agent
        .start(request)
        .map_err(|e| TurnError::Agent(e.to_string()))?;
    let mut assistant = String::new();
    for event in stream.events.by_ref() {
        if cancel.is_cancelled() {
            agent.cancel();
            break;
        }
        match event {
            ProviderEvent::TextDelta(delta) => assistant.push_str(&delta),
            ProviderEvent::Error(msg) => return Err(TurnError::Agent(msg)),
            ProviderEvent::Cancelled => break,
            ProviderEvent::Done { .. } | ProviderEvent::ToolCall { .. } => {}
        }
    }
    Ok(assistant.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::provider::{ProviderCapabilities, ProviderStream, ProviderWire};
    use crate::voice::core::stt::SttError;
    use futures_util::FutureExt;

    struct FixedStt(&'static str);

    impl SpeechToText for FixedStt {
        fn transcribe(&self, _pcm: &[f32]) -> Result<String, SttError> {
            Ok(self.0.to_string())
        }
    }

    struct CountingTts {
        calls: std::sync::atomic::AtomicUsize,
    }

    impl TtsEngine for CountingTts {
        fn name(&self) -> &'static str {
            "counting"
        }

        fn synthesize<'a>(
            &'a self,
            _text: &'a str,
            _voice: Option<&'a str>,
        ) -> futures_util::future::BoxFuture<'a, Result<crate::voice::core::tts::TtsAudio, TtsError>>
        {
            self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            async move {
                Ok(crate::voice::core::tts::TtsAudio {
                    samples: vec![0.0; 4],
                    sample_rate: 24_000,
                })
            }
            .boxed()
        }
    }

    struct ScriptAgent {
        text: String,
    }

    impl AgentProvider for ScriptAgent {
        fn wire(&self) -> ProviderWire {
            ProviderWire::OpenAiCompat
        }

        fn capabilities(&self) -> ProviderCapabilities {
            ProviderCapabilities {
                streaming: false,
                tools: false,
            }
        }

        fn start(
            &self,
            _request: ProviderRequest,
        ) -> Result<ProviderStream, crate::agent::provider::ProviderError> {
            Ok(ProviderStream::from_events(vec![ProviderEvent::TextDelta(
                self.text.clone(),
            )]))
        }

        fn cancel(&self) {}
    }

    #[tokio::test]
    async fn stop_phrase_skips_agent() {
        let loop_ = TurnLoop::new(TurnLoopConfig {
            stop_phrase: "halt".into(),
            ..TurnLoopConfig::default()
        });
        let agent = ScriptAgent {
            text: "never".into(),
        };
        let tts = CountingTts {
            calls: std::sync::atomic::AtomicUsize::new(0),
        };
        let result = loop_
            .run_utterance(
                &FixedStt("halt"),
                &agent,
                &tts,
                &[],
                VoiceGrantees::all_enabled(),
                false,
                CancellationToken::new(),
            )
            .await
            .unwrap();
        assert!(result.assistant_text.is_empty());
        assert_eq!(tts.calls.load(std::sync::atomic::Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn private_public_remote_skips_tts() {
        let loop_ = TurnLoop::new(TurnLoopConfig::default());
        let tts = CountingTts {
            calls: std::sync::atomic::AtomicUsize::new(0),
        };
        let result = loop_
            .run_utterance(
                &FixedStt("hi"),
                &ScriptAgent {
                    text: "Hello there.".into(),
                },
                &tts,
                &[],
                VoiceGrantees::all_enabled(),
                true,
                CancellationToken::new(),
            )
            .await
            .unwrap();
        assert_eq!(
            result.tts_skipped_reason.as_deref(),
            Some("Not spoken: private content")
        );
        assert_eq!(tts.calls.load(std::sync::atomic::Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn barge_in_cancels_before_tts_finishes() {
        let loop_ = TurnLoop::new(TurnLoopConfig::default());
        let cancel = CancellationToken::new();
        cancel.cancel();
        let tts = CountingTts {
            calls: std::sync::atomic::AtomicUsize::new(0),
        };
        let result = loop_
            .run_utterance(
                &FixedStt("question"),
                &ScriptAgent {
                    text: "One. Two.".into(),
                },
                &tts,
                &[],
                VoiceGrantees::all_enabled(),
                false,
                cancel,
            )
            .await
            .unwrap();
        assert_eq!(result.spoken_sentence_count, 0);
        assert!(result.tts_skipped_reason.is_some());
    }
}
