//! UI-agnostic voice pipeline for `poweredup-voice`.
//!
//! Intended pipeline: Silero VAD → Whisper STT → LLM bridge → Edge TTS
//! (Piper offline fallback). This crate has **no** HTTP or WebSocket server
//! dependencies; embed it in Central later, or drive it from `voice-server`.
//!
//! Scaffolding only — module APIs are trait signatures and `todo!()` stubs.

// Declared so the pinned crates stay in the graph; logic is not wired yet.
use base64 as _;
use msedge_tts as _;
use reqwest as _;
use rubato as _;
use serde_json as _;
use symphonia as _;
use tokio as _;
use tracing as _;

pub mod audio;
pub mod llm;
pub mod session;
pub mod stt;
pub mod tts;
pub mod vad;
