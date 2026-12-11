//! Co-Pilot in-app voice (`PLG.AIX.650.*`) without microphone I/O (phase B).

pub mod audio_focus;
pub mod grantees;
pub mod turn_loop;

pub use audio_focus::{AudioFocus, ConversationId};
pub use grantees::{voice_grantee_catalog, VoiceGrantees, GRANTEE_VOICE_STT, GRANTEE_VOICE_TTS};
pub use turn_loop::{TurnError, TurnLoop, TurnLoopConfig, TurnPhase, TurnResult};
