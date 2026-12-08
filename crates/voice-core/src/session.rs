//! Per-connection voice session.
//!
//! - State machine: Dewey `VC.LX.EN.005.001`
//! - Barge-in: Dewey `VC.LX.EN.005.002`

use tokio_util::sync::CancellationToken;

/// Dewey: `VC.LX.EN.005.001` — per-connection session states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Idle,
    Listening,
    Thinking,
    Speaking,
}

/// Per-connection voice session (one WebSocket / one embedded Central session).
#[derive(Debug, Clone)]
pub struct VoiceSession {
    pub state: SessionState,
    /// Cancelled on barge-in to abort in-flight TTS.
    pub cancel: CancellationToken,
}

impl VoiceSession {
    pub fn new() -> Self {
        Self {
            state: SessionState::Idle,
            cancel: CancellationToken::new(),
        }
    }

    /// Dewey: `VC.LX.EN.005.001` — drive the session state machine.
    pub fn transition(&mut self, next: SessionState) {
        match (&self.state, next) {
            (SessionState::Idle, SessionState::Listening) => {
                todo!("Idle → Listening")
            }
            (SessionState::Listening, SessionState::Thinking) => {
                todo!("Listening → Thinking")
            }
            (SessionState::Thinking, SessionState::Speaking) => {
                todo!("Thinking → Speaking")
            }
            (SessionState::Speaking, SessionState::Idle) => {
                todo!("Speaking → Idle")
            }
            (SessionState::Speaking, SessionState::Listening) => {
                todo!("Speaking → Listening (barge-in)")
            }
            (from, to) => {
                let _ = from;
                let _ = to;
                todo!("session transition")
            }
        }
    }

    /// Dewey: `VC.LX.EN.005.002` — barge-in via [`CancellationToken`].
    pub fn barge_in(&mut self) {
        todo!("cancel in-flight TTS so listening can resume")
    }
}

impl Default for VoiceSession {
    fn default() -> Self {
        Self::new()
    }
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
