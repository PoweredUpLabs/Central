# Central Talk / poweredup-voice — STAGING manual checklist

**Dewey:** `ENG.QAH.040.101.BLD` · **Work item:** CNTRL-T-016

**Audience:** Joshua  
**Scope:** End-to-end **local** OpenAI Realtime pipeline ([PR #146](https://github.com/PoweredUpLabs/Central/pull/146)) on a **STAGING** build.  
**Branch under test:** `origin/staging` (voice merged 2025-12-08) or release branch **`V26.12.08.B2`**.  
**Toolchain:** Rust **1.100.1** (workspace voice deps need ≥ 1.100; pre-1.100 toolchains fail on edition-2024 crates).

**Related crates:** `crates/voice-core` (library pipeline), `crates/voice-server` (HTTP/WS binary), `apps/central-shell` (`central-talk-tray`, embedded mode).  
**Env reference:** `crates/voice-server/.env.example`, persisted UI prefs at `~/.local/share/central-vault/voice.env` (Central Talk Settings).

Mark each step **Pass / Fail** after execution. Use one line per item.

---

## 0. Build verification (agent / CI smoke)

- [ ] `cargo test -p voice-core -p voice-server` completes with 0 failures (6 integration tests in `voice-server/tests/realtime.rs`).
  **Pass / Fail:**

- [ ] Optional full voice binary: `cargo build --release -p voice-server --features whisper` (needs cmake, clang, `libstdc++` dev headers if using Whisper STT).
  **Pass / Fail:**

- [ ] Optional Central Talk UI: `cargo build --release -p central-shell --bin central-shell --bin central-talk-tray`.
  **Pass / Fail:**

---

## 1. Prerequisites

- [ ] **Rust 1.100.1** installed: `rustup run 1.100.1 rustc -V`.
  **Pass / Fail:**

- [ ] Checkout staging tip: `git fetch origin && git checkout origin/staging` (or `V26.12.08.B2`).
  **Pass / Fail:**

- [ ] **LLM bridge** reachable at `LLM_BASE_URL` (default `http://127.0.0.1:8080/v1`) with a working OpenAI-compatible `/chat/completions` SSE stream (`LLM_MODEL`, optional `LLM_API_KEY`).
  **Pass / Fail:**

- [ ] **Edge TTS** outbound network OK (primary TTS; `EDGE_TTS_VOICE` default `en-US-AriaNeural`). Piper offline fallback is optional (`PIPER_MODEL_PATH` + `piper` on `PATH`); not required for this checklist.
  **Pass / Fail:**

- [ ] **Whisper STT (optional but needed for mic turns):** build with `--features whisper`, set `WHISPER_MODEL_PATH` to a ggml model (e.g. `ggml-base.en.bin`). Without it, audio turns fail with `conversation.item.input_audio_transcription.failed` while **text** `conversation.item.create` + `response.create` still work.
  **Pass / Fail:**

- [ ] **Bind address:** `VOICE_BIND_ADDR` unset → defaults to `127.0.0.1:8765` (matches hermes-talk `TALK_LOCAL_URL` default `ws://127.0.0.1:8765/v1/realtime`).
  **Pass / Fail:**

- [ ] **Bearer auth (optional):** if `VOICE_API_KEY` is set, clients must send `Authorization: Bearer <same value>` (hermes: `TALK_LOCAL_API_KEY`). If unset, loopback connects without auth.
  **Pass / Fail:**

- [ ] **Event dialect:** `VOICE_EVENT_DIALECT=ga` (default, hermes-compatible) or `beta` for legacy event names; note which you use below.
  **Pass / Fail:**

- [ ] Copy env template: `cp crates/voice-server/.env.example .env` and `set -a && source .env && set +a` (or export vars manually).
  **Pass / Fail:**

---

## 2. Start voice-server (standalone)

- [ ] Run: `cargo run -p voice-server --features whisper` (drop `--features whisper` only if testing text-only paths).
  **Pass / Fail:**

- [ ] Logs show bind on `ws://127.0.0.1:8765/v1/realtime`, LLM base URL, Whisper model path (or clear “not set”), Edge voice.
  **Pass / Fail:**

- [ ] Bad config exits code **2** (e.g. invalid `VAD_SILENCE_MS`); bind failure exits **1**.
  **Pass / Fail:**

---

## 3. HTTP health and status

- [ ] `curl -sS http://127.0.0.1:8765/healthz` returns body `ok`.
  **Pass / Fail:**

- [ ] `curl -sS http://127.0.0.1:8765/v1/voice/status` from loopback returns JSON: `bind_addr`, `provider`, `components` (VAD, STT, TTS, LLM, websocket), `connection` telemetry.
  **Pass / Fail:**

- [ ] STT component reflects your setup: **ok** when Whisper model loaded; **degraded/error** when `WHISPER_MODEL_PATH` missing (expected for text-only smoke).
  **Pass / Fail:**

---

## 4. WebSocket connect and auth

- [ ] Open WebSocket to `ws://127.0.0.1:8765/v1/realtime` (optional query `?model=local`); first server frame is `session.created` with `session.audio.input.format.rate` **24000** and PCM format.
  **Pass / Fail:**

- [ ] With `VOICE_API_KEY=test-secret`: connection **without** `Authorization` fails (HTTP 401 / upgrade rejected); connection **with** `Authorization: Bearer test-secret` succeeds and yields `session.created`.
  **Pass / Fail:**

---

## 5. `session.update` (GA / hermes shape)

Send (adjust instructions if desired):

```json
{
  "type": "session.update",
  "session": {
    "type": "realtime",
    "instructions": "You are Central Talk. Reply in short spoken sentences.",
    "audio": {
      "input": {
        "turn_detection": {
          "type": "server_vad",
          "silence_duration_ms": 500,
          "prefix_padding_ms": 300,
          "create_response": true,
          "interrupt_response": true
        },
        "format": { "type": "audio/pcm", "rate": 24000 }
      },
      "output": { "format": { "type": "audio/pcm", "rate": 24000 } }
    }
  }
}
```

- [ ] Server emits `session.updated`; `session.instructions` matches your text.
  **Pass / Fail:**

- [ ] Legacy beta-only `session.update` shape (if your client uses it) still accepted per integration tests.
  **Pass / Fail:**

- [ ] `turn_detection.type: "semantic_vad"` returns `error` with code **`unsupported_turn_detection`** (not implemented in PR #146).
  **Pass / Fail:**

- [ ] `turn_detection: null` disables server VAD (manual commit path); no auto turn end on silence.
  **Pass / Fail:**

---

## 6. Audio in / out (24 kHz PCM16)

**Input**

- [ ] Send `input_audio_buffer.append` with base64-encoded **mono PCM16 little-endian** at **24 kHz** (e.g. mic or synthesized tone chunks).
  **Pass / Fail:**

- [ ] Non-PCM or wrong rate in `session.update` yields **`unsupported_audio_format`**.
  **Pass / Fail:**

- [ ] Invalid base64 in `append` yields **`invalid_audio`**; WebSocket stays open.
  **Pass / Fail:**

**VAD / turn (server_vad)**

- [ ] After speech + ~500 ms trailing silence: observe `input_audio_buffer.speech_started` → `speech_stopped` → `committed` with consistent `item_id`.
  **Pass / Fail:**

- [ ] With Whisper configured: `conversation.item.input_audio_transcription.completed` (or **`failed`** if model missing).
  **Pass / Fail:**

- [ ] With `create_response: true`, a reply starts without manual `response.create`.
  **Pass / Fail:**

**Manual commit**

- [ ] `input_audio_buffer.commit` on empty buffer → **`input_audio_buffer_commit_empty`**.
  **Pass / Fail:**

- [ ] `input_audio_buffer.clear` → `input_audio_buffer.cleared`.
  **Pass / Fail:**

**Output**

- [ ] Voice reply (GA dialect): `response.created` → … → `response.output_audio.delta` (base64 PCM16 @ 24 kHz) → `response.output_audio_transcript.delta` → `response.done` with `status: "completed"`.
  **Pass / Fail:**

- [ ] Text-only: `response.create` with `output_modalities: ["text"]` yields `response.output_text.delta` and **no** `response.output_audio.delta`.
  **Pass / Fail:**

- [ ] Playback: decode deltas and confirm intelligible audio (Edge TTS) or tone in dev fake-LLM setup.
  **Pass / Fail:**

---

## 7. Text conversation path (no mic)

- [ ] `conversation.item.create` with user `message` + `input_text` → `conversation.item.added`.
  **Pass / Fail:**

- [ ] `response.create` → completed response text/audio per modalities.
  **Pass / Fail:**

- [ ] `response.cancel` while idle → **`response_cancel_not_active`**.
  **Pass / Fail:**

- [ ] `response.cancel` during active reply → `response.done` with `status: "cancelled"`.
  **Pass / Fail:**

---

## 8. Barge-in (optional but in scope)

- [ ] While assistant is speaking, send user audio > **200 ms** (`BARGE_IN_MS`); in-flight reply cancels with `response.done` `status: "cancelled"` / reason consistent with turn detection; queued audio not flushed to client.
  **Pass / Fail:**

---

## 9. Tools / function calling — **NOT in PR #146 scope**

Per [PR #146](https://github.com/PoweredUpLabs/Central/pull/146) **“Stubbed or deferred → tools and function calling”**. Do **not** treat tool use as a release gate for this staging pass.

- [ ] Sending `session.update` with a `tools` array: **expect no working end-to-end tool execution**; document observed behavior (ignored, partial wire-up, or error). **Pass if behavior matches PR deferred list**, not if tools invoke Central actions.
  **Pass / Fail:**

- [ ] `conversation.item.create` with non-text types other than supported messages: unsupported items return **`unsupported_item`** where applicable.
  **Pass / Fail:**

---

## 10. Protocol error handling (session stays open)

Send each bad frame; after each `error` event, confirm you can still send `input_audio_buffer.clear` and get `input_audio_buffer.cleared`.

- [ ] Non-JSON frame → **`invalid_json`**.
  **Pass / Fail:**

- [ ] Unknown `type` → **`unknown_event`**.
  **Pass / Fail:**

- [ ] Bad audio base64 → **`invalid_audio`**.
  **Pass / Fail:**

- [ ] 16 kHz (or other) format in `session.update` → **`unsupported_audio_format`**.
  **Pass / Fail:**

---

## 11. Reconnect / new session

- [ ] Close WebSocket; open a **new** connection → new `session.created` with a **new** `session.id` (`sess_XXXXXX` increments per connection).
  **Pass / Fail:**

- [ ] Prior conversation history is **not** restored on the new socket (fresh session state).
  **Pass / Fail:**

- [ ] With `VOICE_API_KEY` set, reconnect still requires valid bearer token.
  **Pass / Fail:**

---

## 12. Embedded mode — `CENTRAL_VOICE_EMBEDDED`

- [ ] `export CENTRAL_VOICE_EMBEDDED=1` before launching UI; embedded server binds same `VOICE_BIND_ADDR` (default 8765) inside the process.
  **Pass / Fail:**

- [ ] `./target/release/central-talk-tray` — Settings + Dashboard tabs load; status poll hits `http://127.0.0.1:8765/v1/voice/status` (or bound port).
  **Pass / Fail:**

- [ ] `./target/release/central-shell --voice-settings` and `--voice-dashboard` open voice Slint surfaces.
  **Pass / Fail:**

- [ ] Save settings in UI → embedded server **restarts** (`restart_embedded_voice_if_enabled`); `/healthz` and new WebSocket session still work.
  **Pass / Fail:**

- [ ] **External mode:** stop tray, run standalone `voice-server` only, launch tray **without** `CENTRAL_VOICE_EMBEDDED` — UI talks to external process.
  **Pass / Fail:**

---

## 13. Hermes Talk integration (optional)

- [ ] `TALK_PROVIDER=local` and `TALK_LOCAL_URL=ws://127.0.0.1:8765/v1/realtime` (and matching `TALK_LOCAL_API_KEY` if `VOICE_API_KEY` set).
  **Pass / Fail:**

- [ ] Full spoken turn through Hermes UI against this server.
  **Pass / Fail:**

---

## 14. Sign-off

| Area | Pass / Fail | Notes |
|------|-------------|-------|
| Standalone voice-server | | |
| WebSocket + session.update | | |
| Audio + VAD | | |
| Text path | | |
| Errors + reconnect | | |
| Embedded tray/shell | | |
| Hermes local (if tested) | | |

**Blockers / follow-ups:**

---

## 8. Voice in the app (Central Talk / `plugins/ai`)

**Scope:** In-drawer Central Talk voice (CNTRL-F-018 / #144) with the AI plugin enabled (`central-shell --features plugin-ai`). STT/TTS use OpenAI-compatible HTTP when `STT_BASE_URL` / `TTS_BASE_URL` are set in `~/.local/share/central-vault/voice.env`; API keys live in Settings › Plugins › AI (`voice.stt.api_key`, `voice.tts.api_key` via the host secret store).

- [ ] Build: `cargo build -p central-shell --features plugin-ai` (no release build required).
  **Pass / Fail:**

- [ ] Open Central Talk drawer (Ask Central Agent / top bar). Voice bar shows idle state and focus badge (`Audio on` when focused).
  **Pass / Fail:**

- [ ] Push-to-talk: hold **Alt+V** in the drawer (or toolbar voice control) → state `listening`; release → `thinking` then live STT → agent → TTS (or status error). **Stop** returns to idle.
  **Pass / Fail:**

- [ ] **Mute** skips live turns; **Interrupt** while thinking/speaking returns to listening. TTS does not play when the thread is background or lacks audio focus.
  **Pass / Fail:**

- [ ] Privacy & sharing: disable **Speech-to-text (remote)** (`ai:voice-stt`) and/or **Text-to-speech (remote)** (`ai:voice-tts`); Central Talk shows the grantee block message and skips the blocked step.
  **Pass / Fail:**

- [ ] After a spoken turn, verify `conversation_message` objects for user/assistant text in the Space conversation (when the vault is connected).
  **Pass / Fail:**

- [ ] Settings › Plugins › AI: set speaches (or other) STT/TTS base URLs and models; set sealed API keys; confirm `voice.env` on disk updates (no secrets in file).
  **Pass / Fail:**

- [ ] With a second conversation or background agent run, unfocused thread stays **Silent (background)** (no double audio).
  **Pass / Fail:**

- [ ] `cargo tree -p central-shell` without `plugin-ai` does not pull `cpal` / in-app voice crates from the AI plugin.
  **Pass / Fail:**

---

## Architecture reference

**voice-core** (`crates/voice-core`) is a **UI-agnostic library**: no HTTP server. It implements the local pipeline—resample (24↔16 kHz), energy VAD + turn detector (`server_vad` semantics), optional Whisper STT (`whisper` feature), streaming OpenAI-compatible LLM client, sentence splitter, Edge TTS with optional Piper subprocess fallback, session state machine, barge-in, and paced 24 kHz PCM16 output frames. Central Slint or tests can embed this library directly later.

**voice-server** (`crates/voice-server`) is a **thin axum binary** that exposes OpenAI Realtime over WebSocket at **`/v1/realtime`**, plus **`/healthz`** and loopback-only **`/v1/voice/status`**. It maps client events (`session.update`, `input_audio_buffer.*`, `conversation.item.*`, `response.*`) to `voice-core` pipelines, wires real engines from environment (`ServerConfig::from_env`), enforces optional bearer auth, and supports `VOICE_PROVIDER=grok` proxy mode. **`CENTRAL_VOICE_EMBEDDED=1`** makes `central-shell` / `central-talk-tray` spawn the same server in-process via `apps/central-shell/src/voice.rs`.

**Data flow (local provider):** Client PCM16 @ 24 kHz → `voice-server` protocol actor → `voice-core` input pipeline (VAD, STT) → chat history → LLM SSE → sentences → TTS → framed audio deltas → client. One WebSocket = one actor-owned session; reconnect = new session id and empty history.