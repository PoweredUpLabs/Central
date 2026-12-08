# voice-core

UI-agnostic library for `poweredup-voice`. No HTTP or WebSocket **server**
dependencies — embed later in the Central Slint app, or drive from `voice-server`.

This crate is **scaffolding only**. Module APIs are trait signatures and `todo!()`
stubs. Pipeline (not implemented): Silero VAD → Whisper STT → LLM bridge → Edge
TTS, with Piper as the offline fallback.

## Features

| Feature   | Default | whisper-rs backend | Dewey |
|-----------|---------|--------------------|-------|
| `cpu`     | yes     | CPU                | `VC.LX.SP.002.001-001` |
| `cuda`    | no      | CUDA               | `VC.LX.SP.002.001-002` |
| `vulkan`  | no      | Vulkan             | `VC.LX.SP.002.001-003` |
| `metal`   | no      | Metal              | `VC.AP.SP.002.001-004` |

`cargo check -p voice-core` uses default `cpu` and does not need GPU toolkits.

`whisper-rs` is optional (`--features whisper`) because `whisper-rs-sys` 0.15.0
does not cmake-configure from crates.io in this environment. `silero-vad-rs` /
`ort` are omitted for the same reason (ONNX Runtime download-binaries TLS).

## Dewey codes

See [`../README.md`](../README.md) for the full draft address list.
