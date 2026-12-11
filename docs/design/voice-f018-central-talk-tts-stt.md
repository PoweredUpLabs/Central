# CNTRL-F-018 — Voice in the app (Central Talk STT/TTS)

**Work item:** [CNTRL-F-018 / #144](https://github.com/PoweredUpLabs/Central/issues/144)  
**Epic:** [CNTRL-F-022 / #169](https://github.com/PoweredUpLabs/Central/issues/169)  
**Design owner:** Grok (spec + design; draft PRs to `staging`)  
**Dewey:** `AGT.DRW.210.502.DSK`, `AGT.DRW.150.301.DSK`, `AGT.DRW.110.101.DSK`, `PLG.AIX.610.103.COR`, `PLG.AIX.630.104.COR`

## Architecture overview

In-app voice is a **plugin-only** turn loop in the AI plugin Central Talk window. The owner speaks to the focused Conversation; audio is captured locally, segmented with VAD, transcribed, handed to **`AgentProvider`** (#140), and the reply is split into sentences and spoken through TTS. Only one Conversation holds **audio focus** at a time.

```
┌─────────────────────────────────────────────────────────────────┐
│ plugins/ai/ui/agt/drw.slint (Central Talk window)                    │
│  AGT.DRW.110.101 focus badge │ AGT.DRW.150.301 voice bar       │
│  AGT.DRW.210.502 turn loop UI                                  │
└───────────────────────────┬─────────────────────────────────────┘
                            │ bridge callbacks / properties
┌───────────────────────────▼─────────────────────────────────────┐
│ plugins/ai/src/voice/app/                                        │
│  AudioFocus │ cpal capture/playback │ hotkeys │ turn loop        │
└─┬─────────┬─────────┬─────────┬─────────┬───────────────────────┘
  │         │         │         │         │
  ▼         ▼         ▼         ▼         ▼
InputPipeline  SpeechToText  AgentProvider  split_sentences  TtsEngine
(voice/core)   (610.103/Whisper) (#140)      (640.102)        (630.104/Edge/Piper)
```

**Not in scope here:** `voice-server` `/v1/realtime` (hermes-talk / PR #146), tray, dashboard — they live under `plugins/ai` after [F-028 step 5](voice-f028-plugin-relocation.md).

## API surfaces

| Surface | Protocol | Purpose |
| --- | --- | --- |
| `POST /v1/audio/transcriptions` | HTTP (OpenAI-compatible) | Remote STT (`PLG.AIX.610.103`) — WAV upload of VAD segment |
| `POST /v1/audio/speech` | HTTP (OpenAI-compatible) | Remote TTS (`PLG.AIX.630.104`) |
| `SpeechToText` / `TtsEngine` traits | In-process | Local Whisper (#150 / `610.101–102`), Edge, Piper fallback chain |
| `Host::secret` / `set_secret` | Plugin host (#213) | `voice.stt.api_key`, `voice.tts.api_key` — never in `voice.env` or logs |
| `voice.env` | File in config dir | `STT_BASE_URL`, `STT_MODEL`, `TTS_*`, `VOICE_MODE`, `VOICE_STOP_PHRASE`, etc. |
| Privacy grantees (#218) | Plugin registry | `ai:voice-stt`, `ai:voice-tts` — tier Local / Private remote / Public remote |
| `AgentProvider` stream | Plugin (#140) | Agent step replaces standalone `voice-core` LLM client for in-app turns |

**Environment (after F-028 step 5):** `EDGE_TTS_VOICE`, `STT_BACKEND`, Whisper/GPU vars from #150 — unchanged semantics under `plugins/ai/`.

## Component / module breakdown

| Path | Role |
| --- | --- |
| `plugins/ai/src/voice/core/stt_openai.rs` | OpenAI-compatible STT adapter |
| `plugins/ai/src/voice/core/tts/openai.rs` | OpenAI-compatible TTS adapter; prepended to `FallbackTts` when configured |
| `plugins/ai/src/voice/app/audio_focus.rs` | Single focused Conversation ID |
| `plugins/ai/src/voice/app/capture.rs` / `playback.rs` | `cpal` (feature `mic` on plugin; `libasound2-dev` on Linux AI builds) |
| `plugins/ai/src/voice/app/turn_loop.rs` | Wires `InputPipeline`, STT, agent, splitter, TTS, barge-in |
| `plugins/ai/src/voice/app/hotkey.rs` | `Alt+V` PTT in Central Talk; toggle routing via #187 shortcut seam |
| `plugins/ai/ui/agt/drw.slint` | Five Figma states: Idle, Listening, Thinking, Speaking, Muted/Background |
| AI plugin settings rows (#213) | STT/TTS URL, model, voice, mode, stop phrase |

Reused from relocated `voice-core`: `InputPipeline`, `BargeInPolicy` (200 ms), `VoiceSession`, VAD, Whisper STT, Edge/Piper TTS.

## Dependencies and blockers

| Blocker | Why |
| --- | --- |
| [#282](https://github.com/PoweredUpLabs/Central/issues/282) **F-028 steps 5–6** | Code home `plugins/ai/src/voice/`, Central Talk window, settings seam |
| [#213](https://github.com/PoweredUpLabs/Central/issues/213) step 6 | Plugin settings page + `Host` secrets |
| [#218](https://github.com/PoweredUpLabs/Central/issues/218) step 5 | Plugin-registered STT/TTS grantees |
| [#140](https://github.com/PoweredUpLabs/Central/issues/140) | `AgentProvider`, Conversation messages, private-content flag for TTS |
| Merged [#146](https://github.com/PoweredUpLabs/Central/pull/146) | Talk engine / realtime (parallel; unchanged by F-018) |
| Merged [#150](https://github.com/PoweredUpLabs/Central/pull/150) | GPU Whisper in plugin paths after F-028 step 5 |

**#144 is blocked until F-028 phases 5 and 6 merge** ([relocation spec](voice-f028-plugin-relocation.md)).

---

## Phased PR order

Each PR targets `staging`. Use work item **`CNTRL-F-018`** in the title. Run **narrow** local checks on touched crates only (see #144 *For the agent*).

### Phase A — OpenAI STT/TTS adapters

| Field | Value |
| --- | --- |
| **PR title** | `CNTRL-F-018 phase A: OpenAI STT and TTS adapters` |
| **Depends on** | F-028 phase 5 (voice under `plugins/ai/src/voice/core`) |
| **Blocks** | Phase B (turn loop needs configured engines) |

**Scope**

- `plugins/ai/src/voice/core/stt_openai.rs` (`PLG.AIX.610.103.COR`).
- `plugins/ai/src/voice/core/tts/openai.rs` (`PLG.AIX.630.104.COR`); wire into `FallbackTts` ahead of Edge/Piper when env/settings set.
- Mock HTTP tests in `plugins/ai/tests/voice_openai.rs`.

**Dewey**

- `PLG.AIX.610.103.COR`, `PLG.AIX.630.104.COR`.

**Tests**

```bash
cargo fmt --all --check
cargo clippy -p central-plugin-ai -- -D warnings
cargo test -p central-plugin-ai plg_aix_610_103
cargo test -p central-plugin-ai plg_aix_630_104
cargo test -p central-plugin-ai --test voice_openai
```

**How to verify**

- Unit tests hit mock `POST /v1/audio/transcriptions` and `/v1/audio/speech` with WAV/MP3 fixtures.
- Existing `plg_aix_650_102_*` (barge-in) still passes unchanged.

---

### Phase B — `voice/app` pipeline (no mic yet)

| Field | Value |
| --- | --- |
| **PR title** | `CNTRL-F-018 phase B: voice app turn loop` |
| **Depends on** | Phase A; #140 `AgentProvider` in `plugins/ai` |
| **Blocks** | Phase C (UI + cpal) |

**Scope**

- `plugins/ai/src/voice/app/`: `audio_focus.rs`, `turn_loop.rs` (STT → agent → splitter → TTS without cpal).
- Stop phrase check, private-reply rule (no Public remote TTS for private turns).
- Grantee registration stubs for `ai:voice-stt` / `ai:voice-tts` (#218).

**Dewey**

- Reuses `PLG.AIX.650.101`, `650.102`, `640.102`; no new module codes unless proposed in issue Dewey block.

**Tests**

```bash
cargo test -p central-plugin-ai plg_aix_650_101
cargo test -p central-plugin-ai plg_aix_650_102
cargo test -p central-plugin-ai voice_app
```

**How to verify**

- Integration test: synthetic audio buffer → mock STT → mock agent → mock TTS; barge-in cancels mid-reply.

---

### Phase C — `cpal`, hotkeys, Central Talk UI

| Field | Value |
| --- | --- |
| **PR title** | `CNTRL-F-018 phase C: mic, voice bar, Central Talk UI` |
| **Depends on** | Phase B; F-028 phase 6 (`plugins/ai/ui/agt/drw.slint`) |
| **Blocks** | Phase D (settings polish) |

**Scope**

- `capture.rs` / `playback.rs` with `cpal` behind plugin feature `mic`.
- `hotkey.rs`: `Alt+V` PTT in Central Talk; toggle via shell shortcut routing when implemented.
- `drw.slint`: `AGT.DRW.210.502`, `150.301`, `110.101` with Figma states and Lucide icons.
- Grouped UI binary `plugins/ai/tests/agt.rs`.

**Dewey**

- `AGT.DRW.210.502.DSK`, `AGT.DRW.150.301.DSK`, `AGT.DRW.110.101.DSK`.

**Tests**

```bash
SLINT_EMIT_DEBUG_INFO=1 cargo test -p central-plugin-ai --test agt -- agt_drw_210_502 agt_drw_150_301 agt_drw_110_101
cargo build -p central-shell --features plugin-ai,mic
cargo tree -p central-shell -e normal | grep -c cpal   # expect 0 without features
```

**How to verify**

- UI cases: Idle, Listening, Thinking, Speaking, Muted/Background; barge-in returns bar to Listening.
- Two conversations: only focused plays audio; other shows “Silent (background)”.

---

### Phase D — Settings, docs, manual checklist (**closes #144**)

| Field | Value |
| --- | --- |
| **PR title** | `CNTRL-F-018 phase D: voice settings and checklist` |
| **Depends on** | Phase C; #213 settings seam |

**Scope**

- AI plugin settings rows: STT/TTS URL, model, voice, mode, stop phrase; secrets via `Host::set_secret`.
- `voice.env` keys documented in `plugins/ai/README.md` (`libasound2-dev` on Linux).
- `docs/testing/voice-staging-manual-checklist.md` “Voice in the app” section; #159 manual block.

**Dewey**

- Settings rows use #213 codes on the AI settings page (`SHL.SET.070.011`, `SHL.SET.290.201` context).

**Tests**

```bash
cargo fmt --all --check
cargo build -p central-shell
cargo build -p central-shell --features plugin-ai
cargo test -p central-plugin-ai
SLINT_EMIT_DEBUG_INFO=1 cargo test -p central-shell --features plugin-ai --all-targets
```

**How to verify (acceptance)**

- Speaches (or compatible) STT+TTS: ask in Central Talk, hear answer.
- Barge-in > 200 ms, Stop, stop phrase, Mute, PTT and hands-free per #144 criteria.
- Grantees on Privacy & sharing; disable shows clear message next turn.
- `cargo tree -p central-shell -e normal | grep -cE 'cpal|central-plugin-ai'` → `0` without `--features plugin-ai`.

---

## Acceptance criteria

- [ ] With speaches (or any OpenAI-compatible STT/TTS), owner asks in Central Talk and hears a spoken answer.
- [ ] Barge-in > 200 ms during Thinking/Speaking cancels TTS; bar shows Listening.
- [ ] Stop, stop phrase (`VOICE_STOP_PHRASE`, default `"stop"`), and `Alt+V` behave per mode (PTT vs hands-free).
- [ ] Two conversations: only focused plays audio; other shows “Silent (background)”.
- [ ] Voice turns persist as normal Conversation text messages.
- [ ] Private-content replies are not sent to Public remote TTS; bar explains when skipped.
- [ ] STT/TTS grantees visible on Privacy & sharing; disabling blocks next turn with a clear message.
- [ ] Secrets only via `Host::set_secret`; non-secrets in `voice.env`.
- [ ] `cargo build -p central-shell` without `plugin-ai` links no `cpal` / voice code.
- [ ] Dewey UI tests: `agt_drw_210_502`, `agt_drw_150_301`, `agt_drw_110_101`; Rust tests `plg_aix_610_103_*`, `plg_aix_630_104_*`.
- [ ] Manual: new section in `docs/testing/voice-staging-manual-checklist.md`; line added to #159.

## Out of scope

- Wake word; OS-global hotkey (focus-only).
- Changes to `voice-server` WebSocket protocol, tray, dashboard binaries.
- GPU Whisper tuning (#150), mobile/web voice, saving raw recordings.
- New object types or properties.

## References

- Figma: [Voice Conversation Bar & States](https://www.figma.com/design/nAQCY160ta2rTTr0EV8qFs?node-id=2-64)
- Relocation context: [voice-f028-plugin-relocation.md](voice-f028-plugin-relocation.md)