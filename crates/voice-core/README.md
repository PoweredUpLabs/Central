# voice-core

UI-agnostic library for `poweredup-voice`. No HTTP or WebSocket **server**
dependencies: embed it in the Central Slint app later, or drive it from
`voice-server`.

Pipeline: energy VAD → Whisper STT → streaming LLM → sentence splitter → Edge
TTS (Piper offline fallback) → 24 kHz PCM16 frames, with barge-in through a
`tokio_util` `CancellationToken`.

| Module | What | Dewey |
|---|---|---|
| `audio::resample` | rubato 24 ↔ 16 kHz (clip + streaming) | `VC.LX.SP.001.001` |
| `audio::{pcm, chunker, preroll, framing}` | PCM16/base64, 512-sample chunks, 300 ms pre-roll, 20–40 ms frames | support for `.001.001` |
| `audio::mp3` | symphonia MP3 decode | `VC.LX.SP.001.002` |
| `vad` | `VoiceActivityDetector` trait, `EnergyVad`, `TurnDetector` (500 ms silence end) | `VC.LX.SP.001.003` |
| `stt` | `SpeechToText` trait, `WhisperStt` (`whisper` feature) | `VC.LX.SP.002.001` |
| `tts` | `TtsEngine` trait, `FallbackTts` | `VC.LX.SP.003.001` |
| `tts::edge` | Edge TTS (msedge-tts) | `VC.LX.SP.003.002` |
| `tts::piper` | Piper as an external process | `VC.LX.SP.003.003` |
| `llm::client` | streaming OpenAI-compatible client (SSE) | `VC.LX.EN.004.001` |
| `llm::splitter` | sentence splitter | `VC.LX.EN.004.002` |
| `session` | state machine | `VC.LX.EN.005.001` |
| `session::barge_in` | barge-in policy | `VC.LX.EN.005.002` |
| `session::{input, response}` | mic turn pipeline; reply pipeline | uses the above |

## Features

| Feature   | Default | whisper-rs backend | Dewey |
|-----------|---------|--------------------|-------|
| `cpu`     | yes     | CPU                | `VC.LX.SP.002.001-001` |
| `cuda`    | no      | CUDA               | `VC.LX.SP.002.001-002` |
| `vulkan`  | no      | Vulkan             | `VC.LX.SP.002.001-003` |
| `metal`   | no      | Metal              | `VC.AP.SP.002.001-004` |
| `whisper` | no      | enables whisper-rs | `VC.LX.SP.002.001` |

Default builds need neither cmake nor a GPU toolkit. `--features whisper`
builds whisper.cpp through `whisper-rs-sys` and needs cmake, clang and the C++
standard library headers (`libstdc++-14-dev` on Ubuntu 24.04).

### GPU acceleration (v0.0.2+)

| Platform | Recommended build | Notes |
|----------|-------------------|--------|
| Linux + NVIDIA (e.g. Omarchy) | `--features whisper,cuda` | Needs CUDA toolkit in `PATH` / `LD_LIBRARY_PATH` at runtime |
| Linux / Windows + Vulkan GPU | `--features whisper,vulkan` | Uses whisper-rs Vulkan backend |
| macOS Apple Silicon | `--features whisper,metal` | Metal backend |
| CI / cloud VM without GPU | `--features whisper` (default `cpu`) | CPU only; no GPU toolkit required |

Only **one** GPU backend can be linked per binary (Cargo feature choice). Runtime env vars (also wired in `voice-server`):

- `WHISPER_USE_GPU` — `auto` (default), `true`, or `false`. When auto/true and a GPU backend was compiled in, Whisper tries GPU first and **falls back to CPU** if the device or driver is missing.
- `WHISPER_GPU_BACKEND` — optional check (`cpu` \| `cuda` \| `vulkan` \| `metal`) that the operator build matches the binary.
- `WHISPER_GPU_DEVICE` — device index (default `0`).

Example (NVIDIA workstation):

```sh
cargo build -p voice-server --release --features whisper,cuda
WHISPER_MODEL_PATH=/path/to/ggml-base.en.bin WHISPER_USE_GPU=auto cargo run -p voice-server --features whisper,cuda
```

## Silero VAD (`silero` feature)

`EnergyVad` remains the default. Enable Silero with:

```sh
VAD_BACKEND=silero SILERO_VAD_MODEL=/path/to/silero_vad.onnx cargo run -p voice-server --features silero
```

Building `silero` pulls `ort`/`ort-sys` (ONNX Runtime download). Current crates.io
`ort-sys` requires **Rust ≥ 1.92**; this workspace’s default toolchain is 1.83, so
`--features silero` may not compile until the toolchain is upgraded. Document and
gate rather than breaking default CI.

## Licensing

Piper (`piper1-gpl`) is GPL-3.0. This crate never links it; `PiperTtsEngine`
spawns the user-installed `piper` binary (`--model … --output_raw`).

## Tests

`cargo test -p voice-core` runs offline. Network/model smoke tests are
`#[ignore]`d:

```sh
cargo test -p voice-core -- --ignored edge_live
WHISPER_TEST_MODEL=ggml-tiny.en.bin cargo test -p voice-core --features whisper -- --ignored whisper_live
```
