# crates

Rust library (and related binary) crates in the Central workspace.

## poweredup-voice (draft)

`voice-core` is UI-agnostic. `voice-server` is a thin axum WebSocket binary for
hermes-talk (`TALK_PROVIDER=local`). The pipeline and `/v1/realtime` protocol are
implemented; Silero VAD is deferred (energy VAD fills the trait slot).

Draft Dewey addresses use `APP.PP.AA.SSS.FFF[-III]`: app `VC` (Voice), default
platform `LX`, area `SP` (Speech) unless noted. Metal STT uses platform `AP`.

| Code | Module |
|------|--------|
| `VC.LX.SP.001.001` | resample 24 kHz ↔ 16 kHz (`voice-core::audio::resample`) |
| `VC.LX.SP.001.002` | MP3 decode (`voice-core::audio::mp3`) |
| `VC.LX.SP.001.003` | VAD + turn end (`voice-core::vad`): energy VAD now, Silero **deferred** |
| `VC.LX.SP.002.001` | whisper-rs STT (`voice-core::stt`, `whisper` feature) |
| `VC.LX.SP.002.001-001` | STT instance: `cpu` |
| `VC.LX.SP.002.001-002` | STT instance: `cuda` |
| `VC.LX.SP.002.001-003` | STT instance: `vulkan` |
| `VC.AP.SP.002.001-004` | STT instance: `metal` |
| `VC.LX.SP.003.001` | TTS trait (`voice-core::tts`) |
| `VC.LX.SP.003.002` | Edge TTS primary (`voice-core::tts::edge`) |
| `VC.LX.SP.003.003` | Piper TTS offline fallback, external GPL process (`voice-core::tts::piper`) |
| `VC.LX.EN.004.001` | LLM streaming client (`voice-core::llm::client`) |
| `VC.LX.EN.004.002` | sentence splitter (`voice-core::llm::splitter`) |
| `VC.LX.EN.005.001` | session state machine (`voice-core::session`) |
| `VC.LX.EN.005.002` | barge-in via `CancellationToken` (`voice-core::session::barge_in`) |
| `VC.LX.AG.010.001` | `/v1/realtime` WebSocket server (`voice-server::{connection, protocol}`) |
| `VC.LX.AG.010.002` | hermes-talk binding (`voice-server::config`) |

## Pinned crate versions (2026-12-08)

Latest crates.io versions used by the voice crates, except where the existing
workspace pin is kept so `server-node` / `central-shell` keep building.

| Crate | Pin | Notes |
|-------|-----|-------|
| tokio | workspace `1.40` (lock `1.54.1`) | existing workspace |
| tokio-util | `0.7.20` | |
| axum | `0.8.9` (`ws`) | voice-server only; workspace axum stays `0.7` for server-node |
| tokio-tungstenite | `0.30.0` | voice-server dev-dependency (test client, plain `ws://`; no TLS feature, needs Rust ≥ 1.85) |
| futures-util | `0.3.34` | |
| serde | workspace `1.0` (lock `1.0.229`) | |
| serde_json | workspace `1.0` (lock `1.0.154`) | |
| base64 | workspace `0.22` (lock `0.22.1`) | latest is `0.23.1` |
| tracing | workspace `0.1` (lock `0.1.44`) | |
| tracing-subscriber | workspace `0.3` (lock `0.3.23`) | |
| reqwest | `0.13.5` (`json`, `stream`, `rustls`) | |
| rubato | `5.1.0` | |
| symphonia | `0.6.1` (`mp3`) | |
| msedge-tts | `0.4.1` | default `blocking` feature, run on `spawn_blocking` |
| whisper-rs | `0.16.0` | **optional** (`whisper`); builds once cmake, clang and `libstdc++-14-dev` are installed |
| silero-vad-rs / ort | not in graph | **omitted**; `ort-sys` download-binaries TLS failed |

## plugin-sdk

`central-plugin-sdk` (own SemVer, starts at 0.1.0): `plugin.toml` manifest, trust tiers,
categories, the five seams and the `Host` trait. Depends on no workspace crate. The `host`
feature adds the registry the shell uses. See issue #213.
