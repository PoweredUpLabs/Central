# CNTRL-F-018 — Voice in the app (Co-Pilot STT/TTS)

**Work item:** [CNTRL-F-018 / #144](https://github.com/PoweredUpLabs/Central/issues/144)  
**Epic:** [CNTRL-F-022 / #169](https://github.com/PoweredUpLabs/Central/issues/169)  
**Design owner:** Grok (spec + design; draft PRs to `staging`)  
**Dewey:** `AGT.DRW.210.502.DSK`, `AGT.DRW.150.301.DSK`, `AGT.DRW.110.101.DSK`, `PLG.AIX.610.103.COR`, `PLG.AIX.630.104.COR`

## Architecture overview

In-app voice is a **plugin-only** turn loop in the AI plugin Co-Pilot window. The owner speaks to the focused Conversation; audio is captured locally, segmented with VAD, transcribed, handed to **`AgentProvider`** (#140), and the reply is split into sentences and spoken through TTS. Only one Conversation holds **audio focus** at a time.

```
┌─────────────────────────────────────────────────────────────────┐
│ plugins/ai/ui/agt/drw.slint (Co-Pilot window)                    │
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

**Not in scope here:** `voice-server` `/v1/realtime` (hermes-talk / PR #146), tray, dashboard — they remain as today until [CNTRL-F-028 / #187](https://github.com/PoweredUpLabs/Central/issues/187) step 5 moves them under `plugins/ai/`.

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

**Environment (inherits from relocated voice stack after F-028 step 5):** `EDGE_TTS_VOICE`, `STT_BACKEND`, Whisper/GPU vars from #150 — unchanged semantics, new paths under `plugins/ai/`.

## Component / module breakdown

| Path | Role |
| --- | --- |
| `plugins/ai/src/voice/core/stt_openai.rs` | OpenAI-compatible STT adapter |
| `plugins/ai/src/voice/core/tts/openai.rs` | OpenAI-compatible TTS adapter; prepended to `FallbackTts` when configured |
| `plugins/ai/src/voice/app/audio_focus.rs` | Single focused Conversation ID |
| `plugins/ai/src/voice/app/capture.rs` / `playback.rs` | `cpal` (feature `mic` on plugin; `libasound2-dev` on Linux AI builds) |
| `plugins/ai/src/voice/app/turn_loop.rs` | Wires `InputPipeline`, STT, agent, splitter, TTS, barge-in |
| `plugins/ai/src/voice/app/hotkey.rs` | `Alt+V` PTT in Co-Pilot; toggle routing via #187 shortcut seam |
| `plugins/ai/ui/agt/drw.slint` | Five Figma states: Idle, Listening, Thinking, Speaking, Muted/Background |
| AI plugin settings rows (#213) | STT/TTS URL, model, voice, mode, stop phrase |

Reused from today's `crates/voice-core` (after move): `InputPipeline`, `BargeInPolicy` (200 ms), `VoiceSession`, VAD, Whisper STT, Edge/Piper TTS.

## Dependencies and blockers

| Blocker | Why |
| --- | --- |
| [#187](https://github.com/PoweredUpLabs/Central/issues/187) CNTRL-F-028 steps **5–6** | Code home `plugins/ai/src/voice/`, Co-Pilot window, settings page |
| [#213](https://github.com/PoweredUpLabs/Central/issues/213) step 6 | Plugin settings seam + secrets |
| [#218](https://github.com/PoweredUpLabs/Central/issues/218) step 5 | Plugin-registered STT/TTS grantees |
| [#140](https://github.com/PoweredUpLabs/Central/issues/140) | `AgentProvider`, Conversation messages, private-content flag for TTS |
| Merged [#146](https://github.com/PoweredUpLabs/Central/pull/146) | Talk engine / realtime path (parallel; not modified by F-018) |
| Merged [#150](https://github.com/PoweredUpLabs/Central/pull/150) | GPU Whisper; merge before F-028 step 5 voice move |

## Acceptance criteria

- [ ] With speaches (or any OpenAI-compatible STT/TTS), owner asks in Co-Pilot and hears a spoken answer.
- [ ] Barge-in &gt; 200 ms during Thinking/Speaking cancels TTS; bar shows Listening.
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