# CNTRL-F-028 — Voice relocation and AI plugin (implementation design)

**Design issue (closed):** [#187 CNTRL-F-028](https://github.com/PoweredUpLabs/Central/issues/187)  
**Implementation tracker:** [CNTRL-F-053 / #282](https://github.com/PoweredUpLabs/Central/issues/282)  
**Epic:** [#169 CNTRL-F-022](https://github.com/PoweredUpLabs/Central/issues/169)  
**Design owner:** Grok  
**Primary Dewey module:** `PLG.AIX` → `plugins/ai/`

This document is the **build spec** for moving `voice-core`, `voice-server`, and shell voice UI into the optional AI plugin. Full Agent Hub migration (agent-pepper, MCP, Pepper UI) shares the same plugin crate — see #187 scope steps 1–8; this doc emphasizes **voice paths and APIs** needed by [#144](voice-f018-copilot-tts-stt.md).

## Architecture overview

```
central-shell (no AI by default)
  optional feature plugin-ai → central-plugin-ai
plugins/ai/
  plugin.toml                    id = "ai"
  src/lib.rs                     AiPlugin::activate / deactivate
  src/voice/core/                ← crates/voice-core
  src/voice/server/              ← crates/voice-server (axum 0.8)
  src/voice/ui/                  ← apps/central-shell voice*.rs
  src/mcp/                       ← extensions/ai-hub (PR #221)
  src/agent/                     ← agent-pepper
  src/memory/                    ← memory-vector
  ui/voice/*.slint, ui/agt/*.slint
  src/bin/voice-server.rs, central-talk-tray.rs, central-mcp.rs
```

After step 5, **core** has no `crates/voice-*`, no embedded voice spawn in `main.rs`, and `ENG.OPS.080.102` enforces AI-free shell.

## API surfaces

| Surface | Where after move | Notes |
| --- | --- | --- |
| `WS /v1/realtime` | `plugins/ai` voice server binary or embedded | OpenAI Realtime GA + beta dialects (`VOICE_EVENT_DIALECT`) — **unchanged behavior** (PR #146) |
| `GET /healthz`, voice status | voice server | `WHISPER_*`, `whisper_accel` (#150) |
| `cargo run -p central-plugin-ai --bin voice-server` | CLI | Hermes / `TALK_PROVIDER=local` default bind `127.0.0.1:8765` |
| `central-talk-tray` | plugin binary (`talk-tray` feature) | Replaces shell `--voice-dashboard` / `--voice-settings` flags |
| `voice.env` | config dir | Loaded in `AiPlugin::activate` |
| `VOICE_API_KEY`, `VOICE_BIND_ADDR`, etc. | env | See `plugins/ai/voice.env.example` |
| MCP HTTP | `local-api` mount | `plugin-ai` feature; registry tools (#213 `ENG.XRT.510.501`) |
| Plugin `Host` | `central-plugin-sdk` | query, secrets, MCP — no voice-specific HTTP in core |

OpenAI **audio** endpoints (`/v1/audio/transcriptions`, `/v1/audio/speech`) are **clients** implemented in F-018 (`stt_openai.rs`, `tts/openai.rs`), not servers in Central.

## Component / module breakdown (voice step 5)

| From | To |
| --- | --- |
| `crates/voice-core/src/**` | `plugins/ai/src/voice/core/**` |
| `crates/voice-server/src/**` | `plugins/ai/src/voice/server/**` |
| `apps/central-shell/src/voice*.rs` | `plugins/ai/src/voice/ui/**` |
| `apps/central-shell/ui/voice/**` | `plugins/ai/ui/voice/**` |
| `VC.*` Dewey strings | `PLG.AIX.6xx` table in #187 decision 9 |

**VC → PLG.AIX (summary):** signal processing `600.1xx`, Whisper STT `610.1xx` (#150), voice-server agent `620.5xx`, TTS `630.1xx`, LLM client `640.1xx`, session `650.1xx`, dashboard `210/220`, settings `410`, tray `360`.

## Dependencies and blockers

| ID | Status | Impact on voice move |
| --- | --- | --- |
| #213 | Closed (steps 1–3 landed) | SDK, `plugin.toml`, host registry; steps 4–6 for settings UI |
| #150 | **Merged** | GPU Whisper in `voice-core` — rebase paths if step 5 after merge |
| #146 | **Merged** | Realtime server behavior is baseline for relocation |
| #140 | Closed | Agent chat in plugin; F-018 depends on step 6+ |
| #218 | Closed | Grantees for external STT/TTS |
| #187 steps 1, 3–5 | **Open implementation** | Empty `plugins/ai` crate must exist before voice `git mv` |

**Ordering:** Step 1 (scaffold `plugins/ai` from `ai-hub`) before step 5. Steps 3–5 can parallelize after step 1.

## Acceptance criteria (voice-specific subset of #187)

- [ ] `crates/` contains no `voice-core` or `voice-server` directories.
- [ ] `grep -rnE 'VC\\.[A-Z]{2}\\.' plugins/ai` is empty; tests renamed to `PLG.AIX.*` keys.
- [ ] `cargo run -p central-plugin-ai --bin voice-server` serves `/v1/realtime` and status; integration tests pass.
- [ ] `cargo build -p central-shell` succeeds without voice deps; with `--features plugin-ai` loads plugin only.
- [ ] Embedded server starts on plugin activate; shell `main.rs` no longer spawns voice.
- [ ] `docs/testing/voice-staging-manual-checklist.md` paths updated.
- [ ] Binaries `voice-server`, `central-talk-tray` keep names for Deandra/hermes docs.

## Out of scope

- In-app mic/TTS UI (#144) — follows after step 5–6.
- Runtime plugin install (#213 future).
- Silero VAD, tools in realtime protocol, semantic VAD.
- Removing `ObjectType::Agent` storage tag.

## References

- Authoritative feature issue: [#187](https://github.com/PoweredUpLabs/Central/issues/187)
- In-app voice: [voice-f018-copilot-tts-stt.md](voice-f018-copilot-tts-stt.md)
- Retroactive talk engine: CNTRL-F-052 / PR [#146](https://github.com/PoweredUpLabs/Central/pull/146)