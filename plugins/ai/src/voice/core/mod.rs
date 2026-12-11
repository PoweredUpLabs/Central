//! UI-agnostic voice pipeline for `poweredup-voice`.
//!
//! Pipeline: VAD → Whisper STT → LLM bridge → Edge TTS (Piper offline
//! fallback). Client audio is 24 kHz PCM16; the VAD / STT side runs at 16 kHz
//! in 512-sample chunks. This crate has **no** HTTP or WebSocket server
//! dependencies; embed it in Central later, or drive it from `voice-server`.
//!
//! - [`audio`] — PCM16, resampling (`VC.LX.SP.001.001`), MP3 (`VC.LX.SP.001.002`)
//! - [`vad`] — energy VAD + turn end (`VC.LX.SP.001.003`; Silero deferred)
//! - [`stt`] — whisper-rs (`VC.LX.SP.002.001`, `whisper` feature)
//! - [`tts`] — trait (`VC.LX.SP.003.001`), Edge (`.002`), Piper (`.003`)
//! - [`llm`] — client (`VC.LX.EN.004.001`), splitter (`VC.LX.EN.004.002`)
//! - [`session`] — state machine (`VC.LX.EN.005.001`), barge-in (`VC.LX.EN.005.002`)

pub mod audio;
pub mod llm;
pub mod session;
pub mod stt;
pub mod stt_openai;
pub mod tts;
pub mod vad;
