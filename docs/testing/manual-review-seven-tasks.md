# Manual review — seven For Review tasks (2026-12-08)

Staging tip for this batch: **`staging/V26.12.08.B1-manual`** (local integration) → **`origin/staging`** after push. Prior remote staging: **`34536cb`**. Toolchain: **Rust 1.100.1**; Slint deps per [`.github/workflows/cargo-test.yml`](../../.github/workflows/cargo-test.yml) (`libfontconfig1-dev`, etc.).

---

## CT-108 — Central Talk / voice (PR #146)

- [ ] `rustup run 1.100.1 cargo build --release -p central-shell --bin central-shell --bin central-talk-tray`
  **Pass / Fail:**

- [ ] Embedded voice: `CENTRAL_VOICE_EMBEDDED=1 ./target/release/central-talk-tray` — Dashboard + Settings tabs, status poll
  **Pass / Fail:**

- [ ] `CENTRAL_VOICE_EMBEDDED=1 ./target/release/central-shell --voice-settings` and `--voice-dashboard`
  **Pass / Fail:**

- [ ] External: `cargo run -p voice-server` + tray without embedded; `GET http://127.0.0.1:8765/v1/voice/status` and Hermes `TALK_PROVIDER=local`
  **Pass / Fail:**

- [ ] Typography: UI uses vendored **JetBrains Mono Nerd Font** (`apps/central-shell/assets/fonts/`)
  **Pass / Fail:**

**Blockers:** PR #146 draft on `main`; agent merged locally to staging only.

---

## CT-112 — Figma Screens & Workflows page map

- [ ] Read Project store **figma-file-map.md**: Dewey v4 file `6VXAVTK9pJc1hTw0nyKvhu`; active builds on **`--- Screens`** (`154:45763` → Vault Entry `154:45767`, Home `264:41266`, Editor `1100:15042`, Views `1112:15041`); **`--- Apps`** → Agent Hub `234:17237`; archive **`References`** `154:27755` under **`--- Powerline's World`** (deleted pages: `1:2`, `55:9349`, `158:17242`)
  **Pass / Fail:**

- [ ] Confirm `cursor/figma-slint-sync` agent watches allow-listed **`--- Screens`** / **`--- Apps`** node IDs (not deleted Staging / Production / Dev pages)
  **Pass / Fail:**

**Blockers:** **central-ui** file key unknown; **Team Library** source file URL needed from Joshua; `teG1` / `TM96` files need share for full page maps.

---

## CT-110 — CNTRL prefix + Projects board

- [ ] Dry-run script in Project store **internal/cntrl-rename-and-board.md** — 33 titles, 41 body refs
  **Pass / Fail:**

- [ ] On Deandra (or Joshua `gh` login): apply renames + add issues to Projects v2 with `project` scope
  **Pass / Fail:**

**Blockers:** Cloud agent token read-only; no `gh issue edit` / `project` scope.

---

## CT-107 — Test Wave G on Omarchy

- [ ] Install **v26.12.02b3** RC on Hyprland/Omarchy (staging contains Wave G merge `2296e2c`)
  **Pass / Fail:**

- [ ] Run parity checklist from Anytype plan §4 / store omarchy docs
  **Pass / Fail:**

- [ ] Joshua signals OK to promote staging → main
  **Pass / Fail:**

**Blockers:** Joshua-only install; agent does not merge to `main`.

---

## CT-73 — Anytype 1:1 object database MVP plan

- [ ] Plan doc present: Project store **docs/anytype-parity-plan.md**
  **Pass / Fail:**

- [ ] Staging contains sprint 34–59 engine work; manual spot-check one Wave (e.g. onboarding S50) on built shell
  **Pass / Fail:**

**Blockers:** Full product UI still partial; CT-107 gates main promotion.

---

## CT-13 — Wireframe every v4 Dewey component (Figma)

- [ ] Open linked shell reference in store media `figma-v4-full-shell.png`
  **Pass / Fail:**

- [ ] Compare coverage vs Dewey v4 production page sections in Figma file map
  **Pass / Fail:**

**Blockers:** Not every component wireframed in a **new** file; partial reference asset only.

---

## CT-5 — Try live vault shell on Win11

- [ ] Run store artifact `central-shell-win11.exe` on Joshua's Win11 machine
  **Pass / Fail:**

- [ ] Vault create/open smoke (no regression vs Linux staging)
  **Pass / Fail:**

**Blockers:** Joshua-only; exe may predate today's staging voice work.

---

## How to run local staging (after build)

```sh
cd /path/to/Central
git fetch origin && git checkout staging/V26.12.08.B1-manual   # or origin/staging after push
rustup run 1.100.1 cargo build --release -p central-shell --bin central-shell --bin central-talk-tray

export CENTRAL_VOICE_EMBEDDED=1
./target/release/central-talk-tray
# or:
./target/release/central-shell --voice-dashboard
```

Voice env: `~/.local/share/central-vault/voice.env`; see Project store **docs/voice-settings-dashboard.md**.