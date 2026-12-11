//! Central Talk in-app voice (`PLG.AIX.650.*`); optional `mic` feature for cpal I/O.

pub mod audio_focus;
pub mod capture;
pub mod central_talk_voice;
pub mod grantees;
pub mod hotkey;
pub mod playback;
pub mod turn_loop;

pub use audio_focus::{AudioFocus, ConversationId};
pub use central_talk_voice::{
    register_voice_grantees_stub, voice_controller, wire_central_talk_voice_bridge,
    wire_central_talk_voice_bridge_host,
};
pub use grantees::{voice_grantee_catalog, VoiceGrantees, GRANTEE_VOICE_STT, GRANTEE_VOICE_TTS};
pub use hotkey::{ptt_from_key, PttAction};
pub use turn_loop::{TurnError, TurnLoop, TurnLoopConfig, TurnPhase, TurnResult};
