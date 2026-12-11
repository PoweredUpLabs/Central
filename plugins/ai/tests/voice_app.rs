//! Phase B integration tests for `plugins/ai/src/voice/app/`.

use central_plugin_ai::voice::app::{
    AudioFocus, ConversationId, TurnLoop, TurnLoopConfig, TurnPhase, VoiceGrantees,
};
use central_plugin_ai::voice::core::session::barge_in::BargeInPolicy;
use central_plugin_ai::voice::core::session::SessionState;
use central_plugin_ai::voice::core::stt::{SpeechToText, SttError};
use central_plugin_ai::voice::core::tts::{TtsAudio, TtsEngine, TtsError};
use futures_util::FutureExt;
use tokio_util::sync::CancellationToken;

struct MockStt(&'static str);
impl SpeechToText for MockStt {
    fn transcribe(&self, _pcm: &[f32]) -> Result<String, SttError> {
        Ok(self.0.to_string())
    }
}

struct MockTts;
impl TtsEngine for MockTts {
    fn name(&self) -> &'static str {
        "mock"
    }
    fn synthesize<'a>(
        &'a self,
        _text: &'a str,
        _voice: Option<&'a str>,
    ) -> futures_util::future::BoxFuture<'a, Result<TtsAudio, TtsError>> {
        async move {
            Ok(TtsAudio {
                samples: vec![0.0; 16],
                sample_rate: 24_000,
            })
        }
        .boxed()
    }
}

struct MockAgent(&'static str);
impl central_plugin_ai::agent::provider::AgentProvider for MockAgent {
    fn wire(&self) -> central_plugin_ai::agent::provider::ProviderWire {
        central_plugin_ai::agent::provider::ProviderWire::OpenAiCompat
    }
    fn capabilities(&self) -> central_plugin_ai::agent::provider::ProviderCapabilities {
        central_plugin_ai::agent::provider::ProviderCapabilities::default()
    }
    fn start(
        &self,
        _request: central_plugin_ai::agent::provider::ProviderRequest,
    ) -> Result<
        central_plugin_ai::agent::provider::ProviderStream,
        central_plugin_ai::agent::provider::ProviderError,
    > {
        Ok(
            central_plugin_ai::agent::provider::ProviderStream::from_events(vec![
                central_plugin_ai::agent::provider::ProviderEvent::TextDelta(self.0.to_string()),
            ]),
        )
    }
    fn cancel(&self) {}
}

/// Dewey: `PLG.AIX.650.101.COR`
#[tokio::test]
async fn plg_aix_650_101_voice_turn_phases() {
    let focus = AudioFocus::new();
    let a = ConversationId("conv-a".into());
    let b = ConversationId("conv-b".into());
    focus.focus(a.clone());
    assert!(focus.holds_focus(&a));
    assert_eq!(focus.background_label(&b), Some("Silent (background)"));

    let loop_ = TurnLoop::new(TurnLoopConfig::default());
    let result = loop_
        .run_utterance(
            &MockStt("weather"),
            &MockAgent("Sunny today."),
            &MockTts,
            &[],
            VoiceGrantees::all_enabled(),
            false,
            CancellationToken::new(),
        )
        .await
        .unwrap();
    assert!(result.phases.contains(&TurnPhase::Thinking));
    assert!(!result.assistant_text.is_empty());
}

/// Dewey: `PLG.AIX.650.102.COR`
#[tokio::test]
async fn plg_aix_650_102_barge_in_aborts_tts() {
    let policy = BargeInPolicy::default();
    assert!(policy.should_interrupt(SessionState::Speaking, true, 250));

    let loop_ = TurnLoop::new(TurnLoopConfig::default());
    let token = CancellationToken::new();
    token.cancel();
    let result = loop_
        .run_utterance(
            &MockStt("wait"),
            &MockAgent("Long reply that should not play."),
            &MockTts,
            &[],
            VoiceGrantees::all_enabled(),
            false,
            token,
        )
        .await
        .unwrap();
    assert_eq!(result.spoken_sentence_count, 0);
}
