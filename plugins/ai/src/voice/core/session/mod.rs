//! Dewey: `VC.LX.EN.005.001` — per-connection session state machine.
//!
//! Submodules:
//! - [`barge_in`]: Dewey `VC.LX.EN.005.002`
//! - [`input`]: microphone turn pipeline (resample → chunk → VAD → turn end)
//! - [`response`]: reply pipeline (LLM → sentence splitter → TTS → frames)

use tokio_util::sync::CancellationToken;

pub mod barge_in;
pub mod input;
pub mod response;

/// Per-connection session states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    /// Nothing in flight.
    Idle,
    /// The user is speaking (VAD turn open).
    Listening,
    /// Transcribing / waiting on the LLM.
    Thinking,
    /// Assistant audio is streaming out.
    Speaking,
}

/// Label a state (exhaustive; new variants fail at compile time).
pub fn state_label(state: SessionState) -> &'static str {
    match state {
        SessionState::Idle => "idle",
        SessionState::Listening => "listening",
        SessionState::Thinking => "thinking",
        SessionState::Speaking => "speaking",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("invalid session transition {} → {}", state_label(*.from), state_label(*.to))]
pub struct InvalidTransition {
    pub from: SessionState,
    pub to: SessionState,
}

/// Whether `from → to` is a legal edge.
pub fn can_transition(from: SessionState, to: SessionState) -> bool {
    use SessionState::{Idle, Listening, Speaking, Thinking};
    if from == to {
        return true;
    }
    match from {
        // Speech starts, or a text-only `response.create`.
        Idle => matches!(to, Listening | Thinking),
        // Turn ended (→ Thinking) or buffer cleared (→ Idle).
        Listening => matches!(to, Thinking | Idle),
        // First audio (→ Speaking), empty/cancelled reply (→ Idle), barge-in (→ Listening).
        Thinking => matches!(to, Speaking | Idle | Listening),
        // Reply finished (→ Idle) or barge-in (→ Listening).
        Speaking => matches!(to, Idle | Listening),
    }
}

/// Per-connection voice session (one WebSocket / one embedded Central session).
#[derive(Debug)]
pub struct VoiceSession {
    state: SessionState,
    /// Cancelled when the connection closes; parent of every response token.
    root: CancellationToken,
    /// Cancelled on barge-in / `response.cancel` to abort LLM + TTS.
    response: Option<CancellationToken>,
}

impl VoiceSession {
    pub fn new() -> Self {
        Self {
            state: SessionState::Idle,
            root: CancellationToken::new(),
            response: None,
        }
    }

    pub fn state(&self) -> SessionState {
        self.state
    }

    pub fn transition(&mut self, next: SessionState) -> Result<(), InvalidTransition> {
        if !can_transition(self.state, next) {
            return Err(InvalidTransition {
                from: self.state,
                to: next,
            });
        }
        tracing::trace!(
            from = state_label(self.state),
            to = state_label(next),
            "session transition"
        );
        self.state = next;
        Ok(())
    }

    /// Start a reply: enter `Thinking` and hand out a fresh cancellation token.
    /// Any previous reply is cancelled first.
    pub fn begin_response(&mut self) -> Result<CancellationToken, InvalidTransition> {
        self.cancel_response();
        self.transition(SessionState::Thinking)?;
        let token = self.root.child_token();
        self.response = Some(token.clone());
        Ok(token)
    }

    pub fn response_active(&self) -> bool {
        self.response.as_ref().is_some_and(|t| !t.is_cancelled())
    }

    /// First output audio is ready.
    pub fn mark_speaking(&mut self) -> Result<(), InvalidTransition> {
        if self.state == SessionState::Speaking {
            return Ok(());
        }
        self.transition(SessionState::Speaking)
    }

    /// Reply completed normally.
    pub fn finish_response(&mut self) {
        self.response = None;
        if matches!(self.state, SessionState::Thinking | SessionState::Speaking) {
            self.state = SessionState::Idle;
        }
    }

    /// Cancel the in-flight reply (if any). Returns whether one was cancelled.
    pub fn cancel_response(&mut self) -> bool {
        let Some(token) = self.response.take() else {
            return false;
        };
        let was_active = !token.is_cancelled();
        token.cancel();
        if matches!(self.state, SessionState::Thinking | SessionState::Speaking) {
            self.state = SessionState::Idle;
        }
        was_active
    }

    /// Connection closed: cancel everything.
    pub fn shutdown(&mut self) {
        self.root.cancel();
        self.response = None;
        self.state = SessionState::Idle;
    }
}

impl Default for VoiceSession {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path_cycle() {
        let mut session = VoiceSession::new();
        session.transition(SessionState::Listening).unwrap();
        let token = session.begin_response().unwrap();
        assert_eq!(session.state(), SessionState::Thinking);
        session.mark_speaking().unwrap();
        assert_eq!(session.state(), SessionState::Speaking);
        session.finish_response();
        assert_eq!(session.state(), SessionState::Idle);
        assert!(!token.is_cancelled());
    }

    #[test]
    fn rejects_illegal_transitions() {
        let mut session = VoiceSession::new();
        let err = session.transition(SessionState::Speaking).unwrap_err();
        assert_eq!(err.from, SessionState::Idle);
        assert_eq!(err.to, SessionState::Speaking);
        assert!(!can_transition(
            SessionState::Listening,
            SessionState::Speaking
        ));
        assert!(!can_transition(
            SessionState::Speaking,
            SessionState::Thinking
        ));
    }

    #[test]
    fn cancel_response_cancels_token() {
        let mut session = VoiceSession::new();
        let token = session.begin_response().unwrap();
        assert!(session.response_active());
        assert!(session.cancel_response());
        assert!(token.is_cancelled());
        assert!(!session.response_active());
        assert_eq!(session.state(), SessionState::Idle);
        assert!(!session.cancel_response());
    }

    #[test]
    fn new_response_cancels_previous() {
        let mut session = VoiceSession::new();
        let first = session.begin_response().unwrap();
        let second = session.begin_response().unwrap();
        assert!(first.is_cancelled());
        assert!(!second.is_cancelled());
    }

    #[test]
    fn shutdown_cancels_children() {
        let mut session = VoiceSession::new();
        let token = session.begin_response().unwrap();
        session.shutdown();
        assert!(token.is_cancelled());
    }
}
