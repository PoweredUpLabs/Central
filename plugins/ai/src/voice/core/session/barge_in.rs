//! Dewey: `VC.LX.EN.005.002` — barge-in via [`CancellationToken`].
//!
//! When the user talks over the assistant for longer than
//! [`BargeInPolicy::min_speech_ms`] (default 200 ms), the in-flight reply's
//! token is cancelled: the LLM stream and TTS stop, queued output audio is
//! dropped, and the session returns to `Listening` for the new turn.
//!
//! [`CancellationToken`]: tokio_util::sync::CancellationToken

use crate::voice::core::session::{SessionState, VoiceSession};

/// When user speech interrupts the assistant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BargeInPolicy {
    pub enabled: bool,
    pub min_speech_ms: u32,
}

impl Default for BargeInPolicy {
    fn default() -> Self {
        Self {
            enabled: true,
            min_speech_ms: 200,
        }
    }
}

impl BargeInPolicy {
    /// Should `speech_ms` of user speech interrupt a session in `state`?
    pub fn should_interrupt(
        &self,
        state: SessionState,
        response_active: bool,
        speech_ms: u64,
    ) -> bool {
        self.enabled
            && response_active
            && matches!(state, SessionState::Thinking | SessionState::Speaking)
            && speech_ms > u64::from(self.min_speech_ms)
    }
}

impl VoiceSession {
    /// Interrupt the reply and start listening. Returns whether a reply was cancelled.
    pub fn barge_in(&mut self) -> bool {
        let cancelled = self.cancel_response();
        self.state = SessionState::Listening;
        cancelled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_more_than_200ms_while_assistant_active() {
        let policy = BargeInPolicy::default();
        assert!(!policy.should_interrupt(SessionState::Speaking, true, 200));
        assert!(policy.should_interrupt(SessionState::Speaking, true, 224));
        assert!(policy.should_interrupt(SessionState::Thinking, true, 224));
        assert!(!policy.should_interrupt(SessionState::Idle, false, 1000));
        assert!(!policy.should_interrupt(SessionState::Speaking, false, 1000));
    }

    #[test]
    fn disabled_policy_never_interrupts() {
        let policy = BargeInPolicy {
            enabled: false,
            ..BargeInPolicy::default()
        };
        assert!(!policy.should_interrupt(SessionState::Speaking, true, 5000));
    }

    #[test]
    fn barge_in_cancels_token_and_listens() {
        let mut session = VoiceSession::new();
        let token = session.begin_response().unwrap();
        session.mark_speaking().unwrap();
        assert!(session.barge_in());
        assert!(token.is_cancelled());
        assert_eq!(session.state(), SessionState::Listening);
    }

    #[tokio::test]
    async fn cancellation_wakes_waiting_task() {
        let mut session = VoiceSession::new();
        let token = session.begin_response().unwrap();
        let task = tokio::spawn(async move {
            tokio::select! {
                _ = token.cancelled() => "cancelled",
                _ = tokio::time::sleep(std::time::Duration::from_secs(30)) => "timed out",
            }
        });
        session.barge_in();
        assert_eq!(task.await.unwrap(), "cancelled");
    }
}
