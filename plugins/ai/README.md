# central-plugin-ai

Optional AI plugin: Agents Central UI, Central Talk drawer, and the relocated voice stack (`plugins/ai/src/voice/`).

## Build

```bash
cargo build -p central-plugin-ai
cargo build -p central-shell --features plugin-ai
```

### Microphone capture (`mic` feature)

Linux needs ALSA development headers for `cpal`:

```bash
sudo apt install libasound2-dev
cargo build -p central-plugin-ai --features mic
cargo build -p central-shell --features plugin-ai,mic
```

## Configuration

- Non-secret Central Talk / voice-server settings: `~/.local/share/central-vault/voice.env` (see [`voice.env.example`](voice.env.example)).
- STT/TTS API keys: Settings › Plugins › AI in the shell (`Host::set_secret`, keys `voice.stt.api_key` and `voice.tts.api_key`).

## Tests

```bash
SLINT_EMIT_DEBUG_INFO=1 cargo test -p central-plugin-ai --test agt -- plg_cht_110_101 plg_cht_110_101_focus_audio_badge
SLINT_EMIT_DEBUG_INFO=1 cargo test -p central-plugin-ai --test agt -- plg_cht_150_301 plg_cht_150_301_voice_control_bar
SLINT_EMIT_DEBUG_INFO=1 cargo test -p central-plugin-ai --test agt -- plg_cht_210_502 plg_cht_210_502_voice_turn_loop_ui
cargo test -p central-plugin-ai --test voice_app
```

Design spec: [`docs/design/voice-f018-central-talk-tts-stt.md`](../../docs/design/voice-f018-central-talk-tts-stt.md).