# CNTRL-F-028 — Voice relocation and AI plugin (implementation design)

**Design issue (closed):** [#187 CNTRL-F-028](https://github.com/PoweredUpLabs/Central/issues/187)  
**Implementation tracker:** [CNTRL-F-053 / #282](https://github.com/PoweredUpLabs/Central/issues/282)  
**Epic:** [#169 CNTRL-F-022](https://github.com/PoweredUpLabs/Central/issues/169)  
**Design owner:** Grok  
**Primary Dewey module:** `AGT.RUN` → `plugins/ai/`

This document is the **build spec** for moving `voice-core`, `voice-server`, and shell voice UI into the optional AI plugin. Full Agent Hub migration (agent-pepper, MCP, Central agent UI) shares the same plugin crate — see #187 scope steps 1–8; this doc emphasizes **voice paths and APIs** needed by [#144](voice-f018-central-talk-tts-stt.md).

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
  src/agent/                     ← agent-pepper (+ ai-hub agent layer)
  src/memory/                    ← memory-vector
  ui/voice/*.slint, ui/agt/*.slint
  src/bin/voice-server.rs, central-talk-tray.rs, central-mcp.rs
```

After step 5, **core** has no `crates/voice-*`, no embedded voice spawn in `main.rs`, and `DEV.OPS.080.102` enforces AI-free shell (step 8).

## API surfaces

| Surface | Where after move | Notes |
| --- | --- | --- |
| `WS /v1/realtime` | `plugins/ai` voice server binary or embedded | OpenAI Realtime GA + beta dialects (`VOICE_EVENT_DIALECT`) — **unchanged behavior** (PR #146) |
| `GET /healthz`, voice status | voice server | `WHISPER_*`, `whisper_accel` (#150) |
| `cargo run -p central-plugin-ai --bin voice-server` | CLI | Hermes / `TALK_PROVIDER=local` default bind `127.0.0.1:8765` |
| `central-talk-tray` | plugin binary (`talk-tray` feature) | Replaces shell `--voice-dashboard` / `--voice-settings` flags |
| `voice.env` | config dir | Loaded in `AiPlugin::activate` |
| `VOICE_API_KEY`, `VOICE_BIND_ADDR`, etc. | env | See `plugins/ai/voice.env.example` |
| MCP HTTP | `local-api` mount | `plugin-ai` feature; registry tools (#213 `ENG.EXH.510.501`) |
| Plugin `Host` | `central-plugin-sdk` | query, secrets, MCP — no voice-specific HTTP in core |

OpenAI **audio** endpoints (`/v1/audio/transcriptions`, `/v1/audio/speech`) are **clients** implemented in F-018 (`stt_openai.rs`, `tts/openai.rs`), not servers in Central.

## Component / module breakdown (voice step 5)

| From | To |
| --- | --- |
| `crates/voice-core/src/**` | `plugins/ai/src/voice/core/**` |
| `crates/voice-server/src/**` | `plugins/ai/src/voice/server/**` |
| `apps/central-shell/src/voice*.rs` | `plugins/ai/src/voice/ui/**` |
| `apps/central-shell/ui/voice/**` | `plugins/ai/ui/voice/**` |
| `VC.*` Dewey strings | `AGT.RUN.6xx` table in #187 decision 9 |

**VC → AGT.RUN (summary):** signal processing `600.1xx`, Whisper STT `610.1xx` (#150), voice-server agent `620.5xx`, TTS `630.1xx`, LLM client `640.1xx`, session `650.1xx`, dashboard `210/220`, settings `410`, tray `360`.

## Dependencies and blockers

| ID | Status | Impact on voice move |
| --- | --- | --- |
| #213 | Closed (steps 1–3 landed) | SDK, `plugin.toml`, host registry; steps 4–6 for settings UI |
| #150 | **Merged** | GPU Whisper in `voice-core` — paths move with step 5 |
| #146 | **Merged** | Realtime server behavior is baseline for relocation |
| #140 | Closed | Agent chat in plugin; F-018 depends on step 6+ |
| #218 | Closed | Grantees for external STT/TTS |
| #187 step 1 | **#282** | Empty `plugins/ai` crate must exist before voice `git mv` |

**Ordering:** Step 1 (scaffold `plugins/ai` from `ai-hub`) before step 5. Steps 3–4 can land in parallel after step 1; #282 targets steps **1, 5, and 6** (voice + shell voice UI out of core).

---

## Phased PR order

One PR per #187 **step**, merged to `staging` in order unless noted. After each PR, `cargo build -p central-shell` and `cargo build -p central-shell --features plugin-ai` must succeed. **CNTRL-F-053 (#282)** owns phases **1, 5, and 6** below; other phases are separate issues or agents.

### Phase 1 — Step 1: SDK hook-up, `plugins/ai` scaffold (#282 PR 1)

| Field | Value |
| --- | --- |
| **Work item** | CNTRL-F-053 / closes part of #282 |
| **PR title** | `CNTRL-F-053 step 1: AI plugin scaffold` |
| **Depends on** | Staging with `extensions/ai-hub` (PR #221), `plugin-sdk`, shell registry (PR #227) |
| **Blocks** | Phases 3–8 |

**Scope**

- `git mv extensions/ai-hub plugins/ai`; package rename `ai-hub` → `central-plugin-ai`.
- `plugins/ai/plugin.toml`: `id = "ai"`, `serve_mcp = true`, empty `contributes` lists extended later.
- `src/lib.rs`: `export_plugin!`, `AiPlugin` implementing `Plugin` (MCP seam only at first).
- Workspace `Cargo.toml`: member + `central-plugin-ai` dependency replace `ai-hub`.
- `apps/central-shell`: feature `ai` → `plugin-ai`; one `#[cfg(feature = "plugin-ai")]` line in `first_party()`; `/mcp` mount path update in `local_api_host.rs`.
- `docs/testing/plugin-core-deps-exceptions.txt`: list `db-core`, `local-api` with #159 tech-debt line.

**Dewey**

- `AGT.RUN.010.101.COR` — manifest and registration.
- Extend existing `eng_exh_010_201_*` cases (#213): host lists compiled-in `ai` plugin with and without `plugin-ai` feature (no second test file).

**Tests — what to run**

```bash
cargo fmt --all --check
cargo build -p central-shell
cargo build -p central-shell --features plugin-ai
cargo test -p central-plugin-ai --test agt_cmd_010
cargo test -p central-plugin-ai agt_run_010_101   # after adding manifest test
cargo test -p db-core eng_exh_010_201
```

**How to verify**

- `cargo tree -p central-shell -e normal` does not list `central-plugin-ai`.
- With `--features plugin-ai`, tree lists `central-plugin-ai`.
- `plugins/ai/plugin.toml` parses; `extensions/ai-hub` path is gone.

---

### Phase 2 — Step 2: Core plugin slots and Marketplace on/off (not #282)

| Field | Value |
| --- | --- |
| **Work item** | CNTRL-F-028 step 2 (separate PR) |
| **PR title** | `CNTRL-F-028 step 2: plugin UI slots` |
| **Depends on** | Phase 1 |
| **Blocks** | Full step 6 slot contributions (partial wiring may ship in phase 6) |

**Scope**

- `ui/plugin-slots.slint` (`PluginUiBridge`); render plugin topbar launchers, status items, channel pins, Space sidebar section, settings rows in existing shell chrome.
- Marketplace › Plugins on/off for compiled-in plugins (`EXT.MKT.213.201.DSK`).
- Fake plugin in shell tests.

**Dewey**

- `SHL.ENT.120.101.DSK`, `EXT.MKT.213.201.DSK`, `ENG.EXH.010.201.COR` (extended cases).

**Tests**

```bash
cargo test -p central-shell --test shl_ent_120_101
cargo test -p central-shell --test ext_mkt_217_201
cargo test -p db-core eng_exh_010_201
```

**How to verify**

- Installing hello plugin shows its status item and command; uninstall hides them without restart.
- Central agent controls unchanged until phase 6.

---

### Phase 3 — Step 3: `agent-pepper` + `memory-vector` → plugin (not #282)

| Field | Value |
| --- | --- |
| **Depends on** | Phase 1 |
| **Can parallel** | Phase 4, Phase 5 (after phase 1) |

**Scope:** `git mv` crates into `plugins/ai/src/agent/` and `src/memory/`; delete crate dirs; update `v4-modules.yaml`, `ARCHITECTURE.md`, catalog.

**Dewey:** `AGT.RTR.210.201.COR`, `AGT.VEC.210.101.COR` — **test names unchanged**.

**Tests**

```bash
cargo test -p central-plugin-ai agt_rtr_210_201
cargo test -p central-plugin-ai agt_vec_210_101
cargo build -p central-shell --features plugin-ai
```

---

### Phase 4 — Step 4: MCP registry tools (#213 extension, not #282)

| Field | Value |
| --- | --- |
| **Depends on** | Phase 1 |
| **Landed** | CNTRL-F-055 / #298 |

**Scope:** `EffectClass` on `McpTool` in `central-plugin-sdk`; the AI plugin MCP server merges
plugin registry tools into `tools/list`, routes `tools/call` through `Host::call_mcp`, and maps
`Read`/`Write` to API-key scopes (other classes refused to keys until #141).

**Tests**

```bash
cargo test -p central-plugin-sdk --features host eng_exh_510_501
cargo test -p central-plugin-ai --test agt_cmd_010
```

---

### Phase 5 — Step 5: Move voice stack (#282 PR 2)

| Field | Value |
| --- | --- |
| **Work item** | CNTRL-F-053 / part of #282 |
| **PR title** | `CNTRL-F-053 step 5: move voice into AI plugin` |
| **Depends on** | Phase 1; **#150 merged** on paths to move |
| **Blocks** | [F-018 #144](voice-f018-central-talk-tts-stt.md), phase 6 tray/dashboard wiring |

**Scope**

- `git mv` `crates/voice-core/src` → `plugins/ai/src/voice/core`; `voice-server/src` → `plugins/ai/src/voice/server`.
- Shell: `src/voice*.rs` → `plugins/ai/src/voice/ui/`; `ui/voice/*` → `plugins/ai/ui/voice/`; `build.rs` + `@central` token path; `central-talk-tray` binary to plugin (`talk-tray` feature).
- `AiPlugin::activate` loads `voice.env`, spawns embedded server (today's `main.rs` behavior).
- `central-shell` drops `voice-server`, axum 0.8.9, `talk-tray` binary feature, `main.rs` voice spawn and `--voice-dashboard` / `--voice-settings`.
- Replace every `VC.*` with decision 9 `AGT.RUN.*` in code, tests, `accessible-label`.
- Move `tests/voice_embedded_smoke.rs` → `plugins/ai/tests/`; update `voice-staging-manual-checklist.md`.

**Dewey (voice subset)**

- `AGT.RUN.600.101`–`650.102.COR` (full table in #187 decision 9).
- `AGT.RUN.210.001`, `210.101`, `220.101`–`220.105`, `410.001`–`410.203`, `360.001.DSK`.

**Tests — what to run**

```bash
cargo fmt --all --check
cargo build -p central-shell
cargo build -p central-shell --features plugin-ai
cargo clippy -p central-plugin-ai -- -D warnings
cargo test -p central-plugin-ai
cargo test -p central-plugin-ai --test voice_embedded_smoke
```

**How to verify**

- `ls crates/voice-core crates/voice-server` fails; `plugins/ai/src/voice/core` exists.
- `grep -rnE 'VC\.[A-Z]{2}\.' plugins/ai` is empty.
- `cargo run -p central-plugin-ai --bin voice-server` serves `/v1/realtime` and status (manual or integration tests).
- Core `main.rs` has no `spawn_embedded_voice`.
- `cargo tree -p central-shell -e normal | grep -cE 'voice-server|whisper'` prints `0`.

---

### Phase 6 — Step 6: Central agent UI and Central Talk leave core shell (#282 PR 3)

| Field | Value |
| --- | --- |
| **Work item** | CNTRL-F-053 / **closes #282** |
| **PR title** | `CNTRL-F-053 step 6: Central agent UI in AI plugin` |
| **Depends on** | Phase 5; phase 2 **recommended** for slot rendering |
| **Unblocks** | **CNTRL-F-018 #144** (in-app voice; code home + Central Talk window) |

**Scope**

- `ui/agt/*.slint` → `plugins/ai/ui/agt/`; Agents Central + Central Talk windows (plugin-owned panels).
- `db-core/src/sprint33.rs` → `plugins/ai/src/assistant.rs`; `AGT.RUN.010.201` migrates `sprint33_ai.json` on first start.
- `AiPlugin` contributes: Ask Central Agent + Ctrl+J (`SHL.TOP.150.201`), status (`SHL.TOP.150.101`), HQ pin (`SHL.DOK.120.201`), `pepper` command, Settings › AI rows (voice dashboard/settings buttons).
- Delete from core: `ai_enabled`, `CentralTalkDrawer`, embedded Central agent chrome, `topbar.rs` pepper query, sprint30 central_talk shortcut row where moved.
- Decision 12 renames in core (`pepper_suggestion` → `suggestion`, colours).
- Move AGT UI tests to `plugins/ai/tests/agt.rs`; shell `tests/plugin_ai.rs` for integration with `required-features = ["plugin-ai"]`.

**Dewey**

- `SHL.TOP.150.101.DSK`, `SHL.TOP.150.201.DSK`, `SHL.DOK.120.201.DSK`, `AGT.CMD.210.207.DSK`, `AGT.RUN.010.201.COR`, existing `AGT.*` in moved tests.

**Tests**

```bash
cargo fmt --all --check
cargo build -p central-shell
cargo build -p central-shell --features plugin-ai
cargo test -p central-plugin-ai --test agt
cargo test -p central-shell --features plugin-ai --test plugin_ai
cargo test -p central-shell --features plugin-ai shl_top_150_201
```

**How to verify**

- Without `plugin-ai`: no Ask Central Agent, no Central agent status, Ctrl+J inert, no `ui/agt` in shell tree.
- With `plugin-ai` + AI off in Marketplace: same; turn AI on → controls appear with same `accessible-label` codes.
- Central Talk and HQ open as **plugin windows** (`plugins/ai/ui/agt/`).

---

### Phase 7 — Step 7: Agent type `pack` (not #282)

| Field | Value |
| --- | --- |
| **Depends on** | Phase 6 |

**Scope:** Remove `AgentProperties` from `db-core`; plugin registers type (`AGT.RUN.110.201`); `types.md` / `properties.md` → `pack`.

**Tests:** `agt_run_110_201_*`, moved `shl_spc_210_*` in `plugin_ai.rs`.

---

### Phase 8 — Step 8: `DEV.OPS.080.102` gate and release (not #282)

| Field | Value |
| --- | --- |
| **Depends on** | Phases 5–7 |

**Scope:** `dev_ops_080_102_*`, `AGT.RUN` in taxonomy, `scripts/release.sh --with-ai`, dewey-index + roadmap rows, Figma screens.

**Tests**

```bash
cargo test -p db-core dev_ops_080_102
cargo deny check licenses
```

**How to verify**

- `grep -rniE 'pepper|central_talk|ai_enabled|voice_server' apps/central-shell/src apps/central-shell/ui crates/*/src` → 0 matches (except allowed comments/docs if any).

---

## Acceptance criteria (voice-specific subset of #187)

- [ ] `crates/` contains no `voice-core` or `voice-server` directories.
- [ ] `grep -rnE 'VC\\.[A-Z]{2}\\.' plugins/ai` is empty; tests renamed to `AGT.RUN.*` keys.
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
- In-app voice: [voice-f018-central-talk-tts-stt.md](voice-f018-central-talk-tts-stt.md)
- Retroactive talk engine: CNTRL-F-052 / PR [#146](https://github.com/PoweredUpLabs/Central/pull/146)