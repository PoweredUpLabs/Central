# Central extension types, ownership tiers, and surfaces

> **Work item:** `CNTRL-T-039` (#366)  
> **Audience:** Anyone extending Central — the Slint shell (`apps/central-shell`), a vault partition (**Space**), or the Extension Library.

Central is one **shell**, one **vault**, and many **Spaces**. Everything inside the vault is an **object** with a **type** and **properties**; **views** project objects on Zone 4; **packs**, **plugins**, **connectors**, and other **extensions** install into a Space through the marketplace (`MKT.*`) or the compile-time catalog (`crates/installed-surfaces`).

This guide names **five extension types** (what you are building), **four ownership tiers** (who ships it and how it reaches a vault), and **six surface types** (where the user sees it in or around the shell). All three dimensions are **orthogonal**: one **plugin** can be first-party, ship on the marketplace, and mount both a **canvas** view and a **widget**; a **pack** can inject **canvas** views without owning a **phone** app.

One crate can implement **multiple surfaces** (“Lego bits”) under one Dewey module family — see §3 and the Tempo / **time engine** example (`extensions/tool-time-engine`, `TOL.TIM`).

Addressing uses Dewey v4: `LLL.MMM.CCC.III.PPP`. The last segment `PPP` is a **platform** (`DSK`, `COR`, `SVR`, …), never an ownership marker. Say **property**, never relation.

Stack model: [`docs/ARCHITECTURE.md`](../../ARCHITECTURE.md). Plugin seams and `[permissions]`: [`central-plugin-sdk`](../../../crates/plugin-sdk/README.md). Registry (read-only): [`docs/taxonomy/dewey.md`](../../taxonomy/dewey.md).

---

## 0. Central vocabulary (read once)

| Term | In this repo |
|------|----------------|
| **Shell** | `apps/central-shell` — Zones 1–5 (`SHL.CHN`, `SHL.SPC`, `SHL.TOP`, Zone 4 `CVS.*`, `SHL.RSB`) |
| **Vault** | `crates/db-core` — Automerge objects + SQLite index per Space |
| **Extension Library** | Marketplace overlay — Plugins tab `MKT.TPL`, Packs tab `MKT.TPK`, Community Hubs `MKT.THB` |
| **Plugin host** | `crates/ext-runtime` — Wasm/IPC; `plugin.toml` parsed by `central-plugin-sdk` |
| **Type pack install** | `installed_surfaces::install_type_pack` — injects types/properties from JSON into the active Space |
| **Access ledger** | Who may read/write objects — plugins, connectors, and Pepper are grantees ([`ARCHITECTURE.md`](../../ARCHITECTURE.md)) |

---

## 1. Five extension types

Powerline order for classification: **App → Connector → Pack → Plugin → Extension (catch-all)**. Use the decision tree in §4 first.

| Type | Role in Central | Usual location | Dewey layer |
|------|-----------------|----------------|-------------|
| **App** | Independent **entry point** and lifecycle; can boot **without** `central-shell` | `apps/*`, future companion bins | `SHL.*`, `ENG.SRV` |
| **Plugin** | Extends a **host** via `central-plugin-sdk` / seams; **no** independent entry point | `plugins/*` + `plugin.toml` | `PLG.*`, `AGT.*` |
| **Connector** | External-service **auth + sync** into the vault; no product UI | `extensions/conn-*`, sync inside some plugins | `PLG.*` ingestion |
| **Pack** | Installable **template bundle** (types, properties, templates, views) | `packs/*`, `installed-surfaces` injectors | `PCK.*` |
| **Extension** | **Catch-all** — anything on Central core that is not App, Plugin, Connector, or Pack | `extensions/tool-*`, `extensions/hw-*`, Wasm guests, shared libs | `TOL.*`, `ENG.XRT`, … |

The **`TOL`** layer in Dewey names **tool product modules** (ledger, timer, billbot). Those crates are **Extension** type in this taxonomy unless they later gain `plugin.toml` and become **Plugins**.

### 1.1 App

**What it is**

An **App** owns an **independent entry point** (`main`, container CMD, OS launcher). It can **start, run, and stop without** the Central desktop shell, even when it reads the same vault or sync (`ENG.SYN`). Examples: **`apps/central-shell`** (primary UI host), **`apps/server-node`** (headless NAS/Docker node), **`extensions/conn-github-projects`** binary **`central-github-kanban`** (operator CLI), and **(proposed)** detached Tempo **taskbar** / **Wear OS** companions that share `TOL.TIM` but ship as their own binaries.

**What it is NOT**

- Not a **`plugins/*` module** — plugins cannot launch alone; the shell (or another App host) must already be running with the plugin loaded.
- Not a **Pack** (data injection only) or a headless **Connector** (no standalone “app” UX — connector code may still live inside an App or Extension crate).

**When to use it instead of the other four**

- Users (or the OS) must **open something directly** — desktop shell, mobile build, NAS node, dock timer window, watch face, admin CLI.
- You may still **integrate** with `central-shell` (shared vault, deep links) without being compiled into it.

**Crate / package ownership**

- Primary crate under `apps/<name>/` or `extensions/<name>/src/bin/*.rs` when the binary is the product.
- May depend on workspace `crates/*` and Extension library crates (e.g. future `tempo-bar` App depending on `tool-time-engine`).

**Dewey map**

| Binary | Layer · module |
|--------|----------------|
| `central-shell` | `SHL.HST` (frame, tokens), `SHL.CHN` / `SHL.SPC` / `SHL.TOP` / `SHL.RSB`, Zone 4 `CVS.*` |
| `server-node` | `ENG.SRV` |

**(proposed)** `SHL.APP` — module for additional UI apps that are not the core four-zone shell (needs owner + Figma approval).

---

### 1.2 Plugin

**What it is**

A **Plugin** extends a **host application** through a defined API — today [`central-plugin-sdk`](../../../crates/plugin-sdk/README.md) seams (`panels`, `commands`, `topbar_launchers`, …) plus **`plugin.toml`**. It has **no independent entry point**: `cargo run -p central-plugin-ai` is not a product; users run **`central-shell`** with `--features plugin-ai` (or toggle install in `MKT.TPL`).

Examples: **`plugins/ai`** (`central-plugin-ai`, Agent Hub / Pepper, `PLG.AIX`), **`plugins/finance`** (bank setup UI + packaged connector sync, `PLG.BNK`), **`plugins/hello`** (seam reference).

**What it is NOT**

- Not an **App** — including `plugins/ai` Slint under `plugins/ai/ui/agt/`: that UI is still **hosted** by the shell process; there is no separate `main` users launch for the AI plugin alone.
- Not an **Extension** catch-all — if it ships `plugin.toml` and registers on `MKT.TPL`, classify as **Plugin** even when it also contains connector code (Finance).
- Not a **Pack**.

**When to use it instead of the other four**

- Behaviour must plug into **`central-shell`** (or a future host App) via seams, with Extension Library install (`MKT.TPL.210.201.DSK`) and `[permissions]` on types, `network`, and MCP.

**Crate ownership rules**

- `plugins/<name>/` + `plugin.toml`; `[plugin].id` in kebab case.
- First-party ids: `central-plugin-*` + `tier = "central-verified"` + host `TierProof::FirstPartyBuild` ([`effective_tier`](../../../crates/plugin-sdk/src/manifest.rs)).
- **Only** `central-plugin-sdk` as Central crate dependency (`eng_ops_080_101`).
- One `central-shell` Cargo feature per bundled first-party plugin (`plugin-ai`, `plugin-hello`).

**Dewey map**

| Crate | Modules · example IDs |
|-------|------------------------|
| `plugins/ai` | `PLG.AIX.*`, `AGT.CMD.*`, `AGT.OBJ.*`, `AGT.DRW.*` |
| `plugins/finance` | `PLG.BNK.410.201.DSK`, `PLG.BNK.610.201.DSK` |
| `plugins/hello` | Seam demo; category `misc` in `MKT.TPL` |

---

### 1.3 Connector

**What it is**

Code whose job is to **move data between Central and an external service** — OAuth/API tokens in the OS secret store, scheduled sync, ingestion into typed objects (`transaction`, `system/connector`, mail-derived notes, etc.). Connectors do **not** own a Zone 4 layout; status and setup appear via a **plugin** panel or Settings.

Examples: **Anytype MCP** client (`extensions/conn-anytype-mcp`, `PLG.ATP.610.201.DSK`); **GitHub Projects** Kanban bridge (`extensions/conn-github-projects`, cited in tests as `PLG.GIT.610.201.DSK`); bank feeds executed inside **`plugins/finance`** (`PLG.BNK.610.*`).

**What it is NOT**

- Not **`tool-ledger-finance`** — that mounts **views** and MCP for objects already in the vault (`TOL.LDG`).
- Not a vault **`system/connector` object** alone — that record is data; this type is the **Rust bridge** that updates it.
- Not **`hw-*`** — DaVinci/OBS and NFC use hardware plugin slots (`PLG.MED`, `PLG.NFC`) but the same “no storefront UI” rule applies.

**When to use it instead of the other four**

- Most work is **credentials, rate limits, mapping API payloads → object properties**, and conflict-safe writes to `db-core`.
- Any UI is a short setup wizard (Finance bank picker `PLG.BNK.410.001.DSK`) or logging — not a ledger board.

**Crate ownership rules**

- Prefer `extensions/conn-<service>/`.
- Declare `network` and `secrets` in the **plugin** manifest that ships the connector to users (`central-plugin-finance` lists `simplefin.org`, `plaid.com`).
- Workspace connectors without `plugin.toml` are linked from Rust/CLI only (**local tier**, §2.4).

**Dewey map**

| Path | `v4-modules.yaml` | Notes |
|------|-------------------|--------|
| `conn-anytype-mcp` | `PLG.ATP` | Matches taxonomy |
| `conn-github-projects` | — | Tests use `PLG.GIT`; not in `dewey.md` / `v4-modules.yaml` yet |
| `plugins/finance` (`bank_sync`) | `PLG.BNK` | Connector **logic** in a **plugin** crate — intentional for `MKT.TPL` |

**(proposed)** `PLG.GIT` — GitHub Projects module (code and allow-list already use the id).

Reserved ingestion slots without crates yet: `PLG.GML`, `PLG.GCL` (Gmail, Google Calendar).

---

### 1.4 Extension (catch-all)

**What it is**

**Extension** is the broad bucket for anything built on Central’s core (`db-core`, vault, spaces, `installed-surfaces`, `ext-runtime`) that is **not** an App, Plugin, Connector, or Pack. Most **`extensions/tool-*`** and **`extensions/hw-*`** crates are Extensions: they add behaviour (schemas, views, MCP, scheduling math, IPC) and mount **surfaces** inside a host App — usually `central-shell` — without `plugin.toml`.

Examples: **`tool-time-engine`** (`TOL.TIM`), **`tool-ledger-finance`** (`TOL.LDG`), **`tool-billbot`**, **`tool-community-engine`**, **`hw-solana-nfc`**, **`hw-media-automation`**, Wasm tools installed via `ENG.XRT`.

**What it is NOT**

- Not a taxonomy for “small only” — a full ledger engine is still **Extension** type; size is expressed through **surfaces** and Dewey `TOL.*`, not a separate type.
- Not a **Plugin** unless you add `plugin.toml` and host registration.
- Not a **Connector** if its primary job is UI + vault logic rather than external API bridging (ledger) — unless the crate is *only* sync (then Connector).

**When to use it (default)**

- After the decision tree (§4): not independent boot, not pack template bundle, not plugin seams, not connector-only → **Extension**.

**Crate ownership rules**

- Typical home: `extensions/<name>/` linked from `installed-surfaces` or the shell; may share one crate across many Dewey surfaces (Lego bits, §3.2).
- Obeys vault UCAN and workspace gates; no `central-plugin-sdk` requirement unless you also ship a Plugin wrapper.

**Dewey map**

Follow product module: `TOL.LDG.*`, `TOL.TIM.*`, `PLG.MED` / `PLG.NFC` for hardware bridges. **Catch-all** does not mean “no Dewey” — use the module that matches the feature.

---

### 1.5 Pack

**What it is**

An **installable template bundle** for a **Space**: packaged types, **properties**, **templates**, saved **views**, and (in catalog manifests) **references** to tools and connectors the Space should enable. Installing a pack runs through the **Packs** marketplace tab (`MKT.TPK`) or `install_type_pack` / `install_required_packs` in `crates/installed-surfaces` — it writes into the vault schema and `installed_packs` state for that Space, not a new process.

Central examples:

- **Sovereign CRM** — `pack-sovereign-crm`, Rust injector `crm.rs`, Dewey `PCK.CRM.110.201.DSK` (account/deal types + pipeline).
- **Second-Brain Journal** — `pack-second-brain-journal`, `journal.rs`, `PCK.JRN.110.201.DSK` (daily/weekly/source templates).
- **Type packs from JSON** — `packs/pack-media-library/type-pack.json`, `packs/pack-freelance-ops/type-pack.json` embedded via `include_str!` in `type_pack.rs`.
- **Rich manifest (future-shaped)** — `packs/pack-freelance-ops/manifest.json` lists views plus `tool-ledger-finance`, `tool-billbot`, and a banking connector id — shows how a pack *bundles* runnable surfaces with a Space.

**What it is NOT**

- Not **executable extension code** by itself — JSON/Rust injectors do not replace `plugins/*` or `tool-*` crates.
- Not a **Plugin** — no `plugin.toml`, no Wasm host load.
- Not the **shell App** — installing `pack-media-library` does not ship a new binary.

**When to use it instead of the other four**

- You want a **ready-made starting point** (CRM pipeline, journal templates, media catalog types) without forcing users to hand-build types in the type editor (`SHL.SPC.220.202.DSK`).
- Optional: declare dependencies on **pack** ids in `plugin.toml` `[requires].packs` (`MKT.TPK.210.203.DSK`).

**Crate / package ownership**

| Form | Where |
|------|--------|
| **JSON type pack** | `packs/pack-<id>/type-pack.json` (+ optional `manifest.json` for signed CID metadata) |
| **Rust-first pack** | Injector in `crates/installed-surfaces/src/{crm,journal}.rs`; constants like `CRM_PACK_ID` |
| **No standalone crate required** | Bundled JSON is data; marketplace CID signing described in `manifest.json` (freelance ops) |

Third-party pack module codes: registered at publish time (`v4-modules.yaml` — only `PCK.CRM` and `PCK.JRN` are seeded today).

**Dewey map (registry only)**

| Module | ID (from `dewey.md`) | Repo anchor |
|--------|----------------------|-------------|
| `PCK.CRM` | `PCK.CRM.110.201.DSK` | `installed-surfaces` CRM injector |
| `PCK.JRN` | `PCK.JRN.110.201.DSK` | Journal injector |

Other folders under `packs/` (`pack-community-events`, `pack-discourse-voting`) hold manifests for roadmap packs — **no `PCK.*` module** in the locked registry yet. Treat as **(proposed)** until Powerline assigns `PCK.<MMM>`.

Marketplace UI: `MKT.TPK.210.201.DSK` (preview/inject), install flow tests `mkt_tpk_210_202`, plugin dependency install `mkt_tpk_210_203`.

---

## 2. Ownership tiers (unchanged)

Tiers describe **provenance and distribution** into a vault — not Dewey `PPP`.

| Tier | Meaning | Today in Central |
|------|---------|------------------|
| **First-party** | PoweredUpLabs / Powerline | `tier = "central-verified"`, `central-plugin-*`, `TierProof::FirstPartyBuild`; packs/tools compiled via `installed-surfaces` |
| **Community** | Contributed, reviewed, not first-party | `tier = "community"` or signed `marketplace-verified` (signature path incomplete) |
| **External** | Outside PoweredUpLabs ecosystem | Same manifest fields; host **downgrades** false `central-verified` claims ([`effective_tier`](../../../crates/plugin-sdk/src/manifest.rs)) |
| **Local** | Machine-only; not marketplace/hub distributed | `conn-github-projects` CLI, dev `plugin-hello` feature, unreleased `extensions/*` not in `MKT.TPL` |

### 2.1 First-party

| | |
|--|--|
| **Naming** | `central-plugin-*`; `pack-*` ids; `tool-*` / `conn-*` in monorepo |
| **Distribution** | Shipped in release builds; toggled under `MKT.TPL` / `MKT.TPK` |
| **Permissions** | Full trust within `[permissions]`; plugins/connectors on access ledger |
| **Dewey** | Registered `PLG` / `TOL` / `PCK` modules; `PPP` = platform only |

### 2.2 Community

| | |
|--|--|
| **Naming** | Publisher kebab ids; no `central-plugin-` unless actually PoweredUpLabs |
| **Distribution** | `MKT.TPL`, `MKT.TPK` after review; hubs via `MKT.THB` / `HUB.CUS` |
| **Permissions** | Wasm sandbox `ENG.XRT`; MCP effect classes for Pepper (#141) |
| **Dewey** | New `PCK.<MMM>` / `PLG.<MMM>` when published |

### 2.3 External

| | |
|--|--|
| **Naming** | Avoid impersonating `central-*` prefixes |
| **Distribution** | Marketplace or third-party hub (`HUB.<MMM>` when registered) |
| **Permissions** | Treated as community unless marketplace-signed |
| **Dewey** | Hub-specific `HUB.<MMM>` for hosted community Spaces |

### 2.4 Local

| | |
|--|--|
| **Naming** | Any workspace crate |
| **Distribution** | `cargo build`, feature flags, operator-run CLIs — **not** `MKT.*` |
| **Permissions** | Operator responsibility; vault UCAN still applies |
| **Dewey** | Functional codes only; ownership not in `PPP` |

### 2.5 Recording ownership (comparison)

| Mechanism | Verdict |
|-----------|---------|
| `plugin.toml` `tier` + host `TierProof` | **Use now** for plugins (`MKT.TPL` badges) |
| **(proposed)** `plugin.toml` `distribution = "local" \| "marketplace" \| "hub"` | Separate local-only from community trust |
| Prefixes (`central-plugin-`, `tool-`, `conn-`) | Hint only; not authoritative |
| `HUB.<MMM>` | For **hub-hosted** bundles, not every connector |
| `PPP` as ownership | **Forbidden** — platform slot only |

---

## 3. Six surface types (where UI lives)

A **surface** is a mount point in or around `central-shell` (or a sibling **App** on another `PPP`). Surfaces are declared per feature, not per extension type: the same `tool-time-engine` logic can feed a Zone 4 timeline (**canvas**), a bento card (**widget**), and a dock timer (**taskbar**).

`central-plugin-sdk` today exposes **seams** (`panels`, `commands`, `topbar_launchers`, …) in `[contributes]` — not a `[[surfaces]]` table. Treat seams as today's desktop implementation; the table below is the **product model** this guide uses. **(proposed)** unify with explicit surface declarations in `plugin.toml` (§3.7).

### 3.1 Surface reference (four columns each)

| Surface | What it renders | Where it lives (Central shell) | Detach from shell? | Lifecycle · host |
|---------|-----------------|--------------------------------|--------------------|------------------|
| **Canvas** | Full Zone 4 body: block editor (`CVS.BLK`), query/board/timeline **views** (`CVS.QRY`), or dashboard canvas (`CVS.DSH` when the layout is the main mode) | Zone 4 · e.g. `TOL.TIM.210.201.DSK` (timeline / auto-scheduler mount), `TOL.LDG.210.201.DSK` (ledger view), `CVS.BLK.180.203.DSK` (block chrome) | **No** — always inside the shell window's canvas | **Start:** Space selected + user opens view/object. **Stop:** navigate away or close object tab (`SHL.TOP.115.101.DSK`). **Host:** `central-shell` + `ui-bridge` models |
| **Widget** | Small card or pill: bento slot on a dashboard, timer chip, status strip | Bento router `CVS.DSH.010.001.DSK`; tool widgets in **300** slots on `CVS.DSH` or tool module **310** (e.g. `TOL.TIM.310.101.DSK` Active Billable Timer); top-bar pill `TOL.TIM.350.201.DSK` (`SHL.TOP`) | **Yes (goal)** — pin to Space dashboard (`CVS.DSH.220.101.DSK`); detached desk/phone/watch widgets use a separate **App** host | **Start:** dashboard visible or top bar shown. **Suspend:** shell minimized (widgets may persist on dashboard layout). **Host:** `central-shell` for in-shell widgets; detached → **App** |
| **Sidebar** | Inspector rows, edit-type band, tool shortcut links, plugin **panel** data shown in Zone 5 | Zone 5 `SHL.RSB.*` (properties `SHL.RSB.210.101.DSK`, edit-type `SHL.RSB.220.101.DSK`); Zone 2 `SHL.SPC` widgets rail (`SHL.SPC.230.103.DSK` installed tool shortcuts); Zone 1 `SHL.CHN` when pinned (`SHL.HST.120.101.DSK` plugin slots) | **No** for `SHL.RSB` / `SHL.SPC` — fixed chrome width (320px RSB, 200px SPC) | **Start:** toggle Properties (`SHL.RSB.110.301.DSK`) or open edit-type mode. **Stop:** close sidebar / switch mode. **Host:** `central-shell` Slint trees under `ui/rsb/`, `ui/space-sidebar.slint` |
| **Taskbar app** | Standalone OS affordance: dock icon, click opens a **dedicated window** (timer bar, mini ledger) | Dewey index maps **tempo-bar** → `TOL.TIM.150.101.DSK` (taskbar/dock timer); notification/dock badge direction `SHL.CHN.240.101.DSK` *(roadmap)* | **Yes** — separate window/process from main shell frame (`SHL.HST.010.001.DSK`) | **Start:** user launches from OS dock or shell delegate. **Suspend:** OS background rules. **Stop:** quit window. **Host:** **(proposed)** companion `App` or shell child window — not fully built for Tempo yet |
| **Wear OS** | Glanceable timer/control surface on Android Wear | Platform `AND` (see `PLG.NFC.410.401.AND` for NFC on Android); no Tempo wearable in tree yet | **Yes** — Wear OS app separate from desktop shell | **Start:** watch app open. **Suspend:** wrist-down / ambient. **Stop:** user exit. **Host:** future Wear **App** + sync via vault/`ENG.SYN` **(proposed)** |
| **Phone** | Full mobile Central UI: adaptive chrome, touch layouts | `SHL.HST.020.001.MOB` (bottom nav); tablet/widgets `SHL.HST.060.001.MOB` *(roadmap)*; shared logic `ENG.*.COR` | **Yes** — mobile **App** (Slint MOB/Web) not embedded in desktop exe | **Start:** mobile app launch. **Stop:** OS lifecycle. **Host:** mobile `central-shell` build target **(proposed** for tool-specific phone surfaces) |

### 3.2 “Lego bits” — one extension, many surfaces

Central tools/plugins should behave like **one Lego kit**:

- **One crate** (`extensions/tool-time-engine`) and **one Dewey module** (`TOL.TIM`) for product identity.
- **Several surfaces**, each with its own `LLL.MMM.CCC.III.PPP` id: same `MMM` (`TIM`), different **CCC/III** (210 canvas vs 310 widget vs 150 taskbar) and **PPP** (`DSK` desktop vs `MOB` phone vs `AND` Wear).
- Shared Rust (`inject_time_block_schema`, scheduling helpers) feeds every surface; only the Slint/host adapter changes.

Finance mirrors the pattern across layers: `TOL.LDG.210.201.DSK` (canvas ledger) + `TOL.LDG.310.101.DSK` (bento widget) from one `tool-ledger-finance` crate.

### 3.3 Worked example: Tempo (time engine)

| Surface | Dewey (registry) | Repo / status |
|---------|------------------|---------------|
| **Canvas** | `TOL.TIM.210.201.DSK` — mount auto-scheduler into TimelineView | Logic in `tool-time-engine`; UI mount on roadmap/tests |
| **Widget** | `TOL.TIM.310.101.DSK` — Active Billable Timer bento; `TOL.TIM.350.201.DSK` — compact pill on `SHL.TOP` | Registered in `dewey.md` **TOL.TIM** |
| **Sidebar** | `SHL.SPC.230.103.DSK` — installed tool shortcut in Space sidebar (generic slot; Tempo would register a link) | Shell rail, not Tempo-specific code yet |
| **Taskbar** | `TOL.TIM.150.101.DSK` — **tempo-bar** (listed in `dewey.md` §8.2 index) | **(proposed)** standalone **App** (`apps/tempo-bar` or bin) sharing `tool-time-engine`; not a Plugin |
| **Wear OS** | **(proposed)** `TOL.TIM.410.101.AND` | Standalone **Wear App** sharing `TOL.TIM` + sync — same rule as taskbar |
| **Phone** | **(proposed)** `TOL.TIM.210.201.MOB` — same III as desktop canvas, `MOB` platform | **App** (`central-shell` MOB target) unless a pocket-only Tempo binary ships separately |

Schema injection for all surfaces: `TOL.TIM.110.201.DSK` (`inject_time_block_schema` in `tool-time-engine`).

**Type vs surface (one line):** Canvas, widget, and sidebar Tempo mounts are **Extension** code hosted by **`central-shell`**; **taskbar** and **Wear OS** Tempo are **Apps** with their own entry points but the **same `TOL.TIM` Dewey family** and shared `tool-time-engine` crate.

### 3.4 **(proposed)** `plugin.toml` surface declarations

Not parsed by `central-plugin-sdk` today (`Contributes` has seam ids only). Intended shape for Tempo once `plugins/tempo` ships:

```toml
# (proposed) [[surfaces]] on central-plugin-tempo — shares crate/tool-time-engine

[[surfaces]]
kind = "canvas"
dewey = "TOL.TIM.210.201.DSK"
host = "central-shell"

[[surfaces]]
kind = "widget"
dewey = "TOL.TIM.310.101.DSK"
host = "central-shell"

[[surfaces]]
kind = "widget"
dewey = "TOL.TIM.350.201.DSK"
host = "central-shell"  # top-bar variant

[[surfaces]]
kind = "sidebar"
dewey = "SHL.SPC.230.103.DSK"
host = "central-shell"

[[surfaces]]
kind = "taskbar"
dewey = "TOL.TIM.150.101.DSK"
host = "tempo-bar"  # (proposed) App entry point, not central-shell

[[surfaces]]
kind = "wear-os"
dewey = "TOL.TIM.410.101.AND"  # (proposed)

[[surfaces]]
kind = "phone"
dewey = "TOL.TIM.210.201.MOB"  # (proposed)
```

Plugin panels that render in Zone 5 still map to **sidebar** surfaces (data from `[contributes.panels]`, host draws in `CVS.PNL` / `SHL.RSB` modes). Example: Finance bank setup `PLG.BNK.410.201.DSK` → **sidebar/canvas modal**, not a Wear surface.

### 3.5 Surface × extension type (6 × 5)

| Surface | App | Plugin | Connector | Extension | Pack |
|---------|-----|--------|-----------|-----------|------|
| **Canvas** | **Conditional** — `central-shell` hosts Zone 4 | **Yes** — Agent object view `AGT.OBJ`, plugin-driven panels | **No** — **conditional** status via paired Plugin only | **Yes** — primary home for `tool-*` views (`TOL.*.210.*`, `CVS.QRY` mounts) | **Yes** — injected `system/view` (`pack-freelance-ops`) |
| **Widget** | **Conditional** — only if a **standalone App** paints a widget chrome | **Yes** — HQ cards, tool `TOL.*.310.*` when plugin-wrapped | **No** | **Yes** — bento + top bar from Extension crates (`TOL.TIM.310/350`) | **Conditional** — pack references Extension tools that register widgets |
| **Sidebar** | **No** | **Yes** — `SHL.RSB`, `SHL.SPC` seams, settings | **Conditional** — Finance bank list `PLG.BNK.510.*` via Plugin | **Yes** — tool shortcuts, inspector hooks | **No** |
| **Taskbar app** | **Yes** — dock timer / companion binary (**Tempo** `TOL.TIM.150`) | **No** — plugins lack independent dock entry | **No** | **No** — detached taskbar is an **App**; in-shell timer pill is **widget** surface on Extension | **No** |
| **Wear OS** | **Yes** — Wear binary sharing `TOL.TIM` **(proposed)** | **No** | **No** | **No** — watch face is **App**, not catch-all Extension | **No** |
| **Phone** | **Yes** — `central-shell` MOB / pocket **App** | **Conditional** — plugin seams on mobile host when built | **No** | **Conditional** — Extension surfaces on MOB only when shell hosts them | **No** |

### 3.6 Which surface should I pick?

| User job | Surface |
|----------|---------|
| Edit objects, boards, timelines, dashboards as the main focus | **Canvas** (`CVS.*`, `TOL.*.210.*`) |
| At-a-glance status on a Space dashboard or top bar | **Widget** (`CVS.DSH` / `TOL.*.310.*`, `SHL.TOP` / `350`) |
| Properties, type editing, tool shortcuts in chrome | **Sidebar** (`SHL.RSB`, `SHL.SPC`) |
| Always-visible timer/ledger outside the main window | **Taskbar app** (`TOL.TIM.150.*` pattern) |
| Wrist glance, NFC-adjacent flows | **Wear OS** (`*.AND`) |
| Pocket-sized full UI | **Phone** (`*.MOB` + `SHL.HST.020.001.MOB`) |

Pick the **extension type** with §4 first, **tier** (§2), then **surfaces** (§3.6). Register every surface id in tests (`tol_tim_*`) without duplicating Dewey modules.

---

## 4. Developer decision tree (type)

### 4.1 Flowchart

```mermaid
flowchart TD
  start([New Central deliverable]) --> q1{Boots independently<br/>without central-shell?}
  q1 -->|Yes| app[App]
  q1 -->|No| q2{Bridges external service<br/>auth + sync, no product UI?}
  q2 -->|Yes| conn[Connector]
  q2 -->|No| q3{Installable template bundle<br/>types, properties, templates, views?}
  q3 -->|Yes| pack[Pack]
  q3 -->|No| q4{Extends host through defined API<br/>plugin.toml / seams, no own entry point?}
  q4 -->|Yes| plug[Plugin]
  q4 -->|No| ext[Extension — catch-all]
  app --> next[Choose ownership tier §2<br/>and surfaces §3]
  conn --> next
  pack --> next
  plug --> next
  ext --> next
```

### 4.2 Numbered steps

1. **Q1 — Independent boot?** If the user or OS can launch it without `central-shell` already running → **App** (shell, `server-node`, `central-github-kanban`, future Tempo taskbar/Wear binaries).
2. **Q2 — Connector?** If the work is external API **auth + sync** into vault objects and there is **no** product UI → **Connector** (`conn-anytype-mcp`; bank sync logic inside Finance is still **connector code**, but the shipped product type is **Plugin** because of `plugin.toml`).
3. **Q3 — Pack?** If delivery is a **template bundle** for a Space (types, properties, templates, views; optional references to tools) → **Pack**.
4. **Q4 — Plugin?** If it only runs when a **host** loads it via **`central-plugin-sdk`** / seams and has **no** standalone `main` → **Plugin**.
5. **Otherwise → Extension** — everything else on Central core (`tool-*`, `hw-*`, most Wasm, shared libraries).
6. Then pick **ownership tier** (§2) and **surface(s)** (§3.6). Use **Lego bits** (§3.2) when one product spans multiple surfaces; use a separate **App** when a surface needs its own entry point (Tempo taskbar/Wear).

---

## 5. Type × ownership matrix (5 × 4)

|  | **Local** | **External** | **Community** | **First-party** |
|--|-----------|--------------|---------------|-----------------|
| **App** | Dev `cargo run -p central-shell`; operator `central-github-kanban` | — | — | `central-shell`, `server-node` releases |
| **Plugin** | `--features plugin-hello` only | Future: signed Wasm on `MKT.TPL` | `tier = "community"` after review | `central-plugin-ai`, `central-plugin-finance` |
| **Connector** | `conn-github-projects` library + CLI env | Future: third-party sync crate | Community `conn-*` | `conn-anytype-mcp`; `PLG.BNK` sync in Finance |
| **Extension** | Unpublished `extensions/*` | Sideload Wasm **(proposed)** | Hub-shipped Extension crate | All `tool-*`, `hw-*`, `installed-surfaces` wiring |
| **Pack** | `install_type_pack` in tests | Signed external `.pack` **(proposed)** | Community `MKT.TPK` | `pack-media-library`, CRM/JRN, freelance ops |

---

## 6. Comparison table (five types)

| | App | Plugin | Connector | Extension | Pack |
|---|-----|--------|-----------|-----------|------|
| Independent entry point | **Yes** | **No** | **No** (CLI/library only) | **No** (hosted by App/shell) | **No** (install action) |
| `plugin.toml` | No | **Yes** | Rare; often paired Plugin | No (unless also a Plugin) | No |
| Typical host | OS / container | `central-shell` | App, Plugin, or Extension crate | `central-shell`, `ENG.XRT` | `install_type_pack` |
| Extension Library | No | `MKT.TPL` | Via Plugin/pack metadata | Catalog via pack / compile-time | `MKT.TPK` |
| Central example | `central-shell` | `central-plugin-ai` | `conn-anytype-mcp` | `tool-time-engine` | `pack-media-library` |

---

## 7. Repository inventory

| Path | Type | Why this type | Tier | Dewey |
|------|------|---------------|------|-------|
| `apps/central-shell` | App | Users launch the desktop binary; hosts Plugins/Extensions | First-party | `SHL.*` |
| `apps/server-node` | App | Headless container/NAS entry point | First-party | `ENG.SRV` |
| `extensions/conn-github-projects` (`central-github-kanban`) | **App** (bin) + **Connector** (lib) | CLI **boots alone** → App; sync library → Connector | Local / FP | `PLG.GIT` *(proposed)* |
| `plugins/ai` | Plugin | `plugin.toml`; no launch without shell + `plugin-ai` | First-party | `PLG.AIX`, `AGT.*` |
| `plugins/finance` | Plugin | Extension Library card + seams; bank sync is connector *code inside* | First-party | `PLG.BNK` |
| `plugins/hello` | Plugin | SDK seam sample | First-party | — |
| `extensions/tool-ledger-finance` | Extension | No `plugin.toml`; `TOL` logic in `extensions/` | First-party | `TOL.LDG` |
| `extensions/tool-billbot` | Extension | Catch-all tool crate | First-party | `TOL.BIL` |
| `extensions/tool-time-engine` | Extension | Shared engine; shell-hosted surfaces + future **Apps** for taskbar/Wear | First-party | `TOL.TIM` |
| `extensions/tool-community-engine` | Extension | Voting tool (“community” = product name) | First-party | `TOL.VOT` |
| `extensions/conn-anytype-mcp` | Connector | MCP bridge, no product UI | First-party | `PLG.ATP` |
| `extensions/hw-media-automation` | Extension | Hardware IPC, not external API connector | First-party | `PLG.MED` |
| `extensions/hw-solana-nfc` | Extension | NFC hardware bridge | First-party | `PLG.NFC` |
| `packs/pack-media-library` | Pack | First-party | *(no dedicated `PCK` code)* | Uses generic type-pack install |
| `packs/pack-freelance-ops` | Pack | First-party | *(manifest only)* | Declares tools + connector refs |
| `installed-surfaces` CRM/JRN | Pack | First-party | `PCK.CRM`, `PCK.JRN` | Rust injectors, not JSON files only |

---

## 8. Marketplace and hubs

| Tab | Dewey | What installs |
|-----|-------|----------------|
| Plugins | `MKT.TPL` | Compiled plugins (`MKT.TPL.210.201.DSK`); categories `MKT.TPL.110.101` |
| Packs | `MKT.TPK` | Type/template/view bundles into active Space |
| Community Hubs | `MKT.THB` | Join/host flows; spaces under `HUB.CUS` and future `HUB.<MMM>` |

Tools/connectors with no `MKT` entry stay **local tier** until wired into a pack manifest or plugin card.

---

## 9. Related reading

- [`docs/developers/README.md`](../README.md) §7  
- [`crates/plugin-sdk/README.md`](../../../crates/plugin-sdk/README.md)  
- [`docs/rules/agent-mandate.md`](../../rules/agent-mandate.md)  
- [`docs/taxonomy/v4-modules.yaml`](../../taxonomy/v4-modules.yaml)  
- Content catalog when adding types/properties: [`docs/content-model/types.md`](../../content-model/types.md)