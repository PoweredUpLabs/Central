# Central extension types, ownership tiers, and surfaces

> **Work item:** `CNTRL-T-039` (#366)  
> **Audience:** Anyone extending Central — the Slint shell (`apps/central-shell`), a vault partition (**Space**), or the Extension Library.

Central is one **shell**, one **vault**, and many **Spaces**. Everything inside the vault is an **object** with a **type** and **properties**; **views** project objects on Zone 4; **packs**, **plugins**, **connectors**, and other **extensions** install into a Space through the marketplace (`MKT.*`) or the compile-time catalog (`crates/installed-surfaces`).

This guide names **six extension types** (what you are building), **four ownership tiers** (who ships it and how it reaches a vault), and **six surface types** (where the user sees it in or around the shell). All three dimensions are **orthogonal**: a **Tool** has no UI of its own; an **Extension** (or **Plugin** / **App**) hosts surfaces that call into it; a **Pack** can inject views that display Tool output without being the Tool.

**Tools** (`TOL.*`) and **surfaces** split cleanly: e.g. `tool-time-engine` is the **Tool**; Tempo canvas/widget/sidebar live on **Extension** or **Plugin** hosts in `central-shell`; dock/Wear builds are **Apps** — see §3.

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

## 1. Six extension types

Powerline decision order: **App → Plugin → Tool → Connector → Pack → Extension (catch-all)** (§4).

| Type | Role in Central | Usual location | Dewey layer |
|------|-----------------|----------------|-------------|
| **App** | Independent **UI + lifecycle**; boots **without** requiring the shell as host | `apps/*`, companion bins | `SHL.*`, `ENG.SRV` |
| **Plugin** | Extends a **host** API (`central-plugin-sdk` / seams); **no** own entry point | `plugins/*` + `plugin.toml` | `PLG.*`, `AGT.*` |
| **Tool** | **Capability / utility** — invoked by others; **no** direct user UI | `extensions/tool-*` | **`TOL.*`** |
| **Connector** | External **auth + sync** into the vault; no product UI | `extensions/conn-*`, sync in plugins | `PLG.*` ingestion |
| **Pack** | Installable **template bundle** for a Space | `packs/*`, `installed-surfaces` | `PCK.*` |
| **Extension** | **Catch-all** for everything else on Central core | `extensions/hw-*`, shell glue, Wasm, UI hosts | `SHL.*`, `CVS.*`, `ENG.XRT`, … |

### 1.1 App

**What it is**

An **App** owns an **independent entry point** (`main`, container CMD, OS launcher). It can **start, run, and stop without** the Central desktop shell, even when it reads the same vault or sync (`ENG.SYN`). Examples: **`apps/central-shell`** (primary UI host), **`apps/server-node`** (headless NAS/Docker node), **`extensions/conn-github-projects`** binary **`central-github-kanban`** (operator CLI), and **(proposed)** detached Tempo **taskbar** / **Wear OS** companions that share `TOL.TIM` but ship as their own binaries.

**What it is NOT**

- Not a **`plugins/*` module** — plugins cannot launch alone; the shell (or another App host) must already be running with the plugin loaded.
- Not a **Pack** (data injection only) or a headless **Connector** (no standalone “app” UX — connector code may still live inside an App or Extension crate).

**When to use it instead of the other five**

- Users (or the OS) must **open something directly** — desktop shell, mobile build, NAS node, dock timer window, watch face, admin CLI.
- A former **Tool** **promotes** to App when it gains its **own lifecycle and UI surface** and can boot independently.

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

**When to use it instead of the other five**

- Behaviour must plug into **`central-shell`** (or another host App) via seams, with Extension Library install (`MKT.TPL.210.201.DSK`) and `[permissions]`.
- A **Tool** **promotes** to **Plugin** when the same capability is exposed **only** through a host API (`plugin.toml`) and still cannot boot alone.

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

### 1.3 Tool

**What it is**

A **Tool** is a **functional capability or utility** that performs a specific task on the vault (schemas, calculations, scheduling, MCP handlers, capability manifests). The user does **not** interact with the Tool directly — **Apps**, **Plugins**, and **Extensions** call into it. Tools map to the **`TOL`** Dewey layer and usually live in **`extensions/tool-*`**.

Examples: **`tool-time-engine`** (`TOL.TIM` — TimeBlock schema, radial scheduling, `capability_manifest()`), **`tool-ledger-finance`** (`TOL.LDG`), **`tool-billbot`** (`TOL.BIL`), **`tool-community-engine`** (`TOL.VOT` / voting), future **`TOL.CAL`** calculators.

**What it is NOT**

- Not a **surface** — ledger boards (`TOL.LDG.210.201.DSK`), timer bento (`TOL.TIM.310.101.DSK`), and `/invoice` slash embeds (`TOL.BIL.350.201.DSK`) are **UI on a host type**, not the Tool itself.
- Not a **Plugin** unless the whole product is re-packaged with `plugin.toml` and host seams only (promotion).
- Not a **Connector** — Tools work on vault objects; they do not own external API bridges (though a Plugin may call a Tool after a Connector syncs).

**Promotion**

| Becomes | When |
|---------|------|
| **App** | Own lifecycle + UI surface + independent boot (e.g. Tempo dock/Wear binary calling the same engine). |
| **Plugin** | Capability exposed **only** through `central-plugin-sdk` on a host; no standalone utility entry. |

**Crate ownership rules**

- `extensions/tool-<name>/`; registered from `installed-surfaces` and referenced in pack manifests (`pack-freelance-ops/manifest.json` → `tool-ledger-finance`, `tool-billbot`).
- Exposes Rust API + Dewey **`TOL.<MMM>.110.*`** schema/MCP slots; **210/310/350** ids belong to **hosts** that render surfaces.

**Dewey map**

| Crate | Module | Tool-side IDs (logic / schema) |
|-------|--------|--------------------------------|
| `tool-time-engine` | `TOL.TIM` | `TOL.TIM.110.201.DSK` (inject TimeBlock) |
| `tool-ledger-finance` | `TOL.LDG` | `TOL.LDG.110.201.DSK`, MCP `TOL.LDG.510.501.DSK` |
| `tool-billbot` | `TOL.BIL` | `TOL.BIL.110.201.DSK`, MCP `TOL.BIL.510.501.DSK` |

---

### 1.4 Connector

**What it is**

Code whose job is to **move data between Central and an external service** — OAuth/API tokens in the OS secret store, scheduled sync, ingestion into typed objects (`transaction`, `system/connector`, mail-derived notes, etc.). Connectors do **not** own a Zone 4 layout; status and setup appear via a **plugin** panel or Settings.

Examples: **Anytype MCP** client (`extensions/conn-anytype-mcp`, `PLG.ATP.610.201.DSK`); **GitHub Projects** Kanban bridge (`extensions/conn-github-projects`, cited in tests as `PLG.GIT.610.201.DSK`); bank feeds executed inside **`plugins/finance`** (`PLG.BNK.610.*`).

**What it is NOT**

- Not **`tool-ledger-finance`** — that mounts **views** and MCP for objects already in the vault (`TOL.LDG`).
- Not a vault **`system/connector` object** alone — that record is data; this type is the **Rust bridge** that updates it.
- Not **`hw-*`** — DaVinci/OBS and NFC use hardware plugin slots (`PLG.MED`, `PLG.NFC`) but the same “no storefront UI” rule applies.

**When to use it instead of the other five**

- Most work is **credentials, rate limits, mapping API payloads → object properties**, and conflict-safe writes to `db-core`.
- Setup UI belongs on a **Plugin** surface (`PLG.BNK.410.*`), not on the Connector type.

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

### 1.5 Pack

**What it is**

An **installable template bundle** for a **Space**: packaged types, **properties**, **templates**, saved **views**, and (in catalog manifests) **references** to **Tools** and connectors the Space should enable. Installing a pack runs through **Packs** (`MKT.TPK`) or `install_type_pack` — it writes schema into the vault, not a new process.

Central examples: **CRM** / **Journal** injectors (`PCK.CRM`, `PCK.JRN`), **`pack-media-library`**, **`pack-freelance-ops`** (manifest references `tool-ledger-finance`, `tool-billbot`).

**What it is NOT**

- Not a **Tool**, **Plugin**, or **App** — packs do not execute tool logic; they install data and pointers.
- Not user-facing surfaces — views injected from a pack are rendered by the shell (**Extension** / **App** hosts).

**When to use it instead of the other five**

- Delivery is a **starting template** for a Space (types, properties, templates, views).

**Crate / package ownership**

| Form | Where |
|------|--------|
| **JSON type pack** | `packs/pack-<id>/type-pack.json` (+ optional `manifest.json`) |
| **Rust-first pack** | `crates/installed-surfaces/src/{crm,journal}.rs` |

**Dewey map:** `PCK.CRM.110.201.DSK`, `PCK.JRN.110.201.DSK`; other pack folders **(proposed)** `PCK.<MMM>` until registered.

---

### 1.6 Extension (catch-all)

**What it is**

**Extension** is everything on Central’s core that is **not** App, Plugin, Tool, Connector, or Pack. Extensions **host surfaces** and **invoke Tools**.

Examples: **`central-shell`** code mounting `TOL.TIM.210.201.DSK`; Billbot **`/invoice` embed** (`TOL.BIL.350.201.DSK`) — **Extension** surface calling **`tool-billbot`** **Tool**; **`hw-solana-nfc`**, **`hw-media-automation`**; `ENG.XRT` Wasm guests.

**What it is NOT**

- Not a **Tool** (`extensions/tool-*` engine crates).
- Not a **Plugin** without `plugin.toml`.

**When to use it (default)**

- Decision tree step 6.

**Crate ownership rules**

- `extensions/hw-*`, shell UI glue, view/slash modules that call `TOL` APIs.

**Dewey map**

Host/surface ids: `CVS.*`, `SHL.*`, `TOL.*.210/310/350` on the **renderer**; hardware `PLG.MED`, `PLG.NFC`.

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

A **surface** is where the user sees UI. **Tools** do not own surfaces — **`central-shell`** (**Extension** host), **Plugins**, or **Apps** mount surfaces that **call** `TOL.*` APIs (Lego bits, §3.2).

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

### 3.2 “Lego bits” — one Tool, many surfaces on hosts

- **One Tool crate** (`extensions/tool-time-engine`) + **`TOL.TIM`** Dewey module for capability (schema, scheduling, MCP).
- **Several surfaces** on **host types**, sharing the `TOL.TIM` id family: **CCC/III/PPP** differ per surface (`210` canvas on `DSK`, `150` taskbar, `410` **(proposed)** on `AND`).
- The **Tool** has **no** surface column in §3.5 — only hosts render UI.

Ledger: **`tool-ledger-finance`** (**Tool**) + `central-shell` (**Extension**) hosts `TOL.LDG.210.201.DSK` / `TOL.LDG.310.101.DSK`.

### 3.3 Worked example: Tempo (time engine)

| Layer | Type | What |
|-------|------|------|
| **Engine** | **Tool** | `extensions/tool-time-engine` — `TOL.TIM.110.201.DSK` schema inject, scheduling API, `capability_manifest()` |
| **Canvas** | **Extension** (shell host) | `TOL.TIM.210.201.DSK` timeline mount in Zone 4 — calls Tool |
| **Widget** | **Extension** (shell host) | `TOL.TIM.310.101.DSK` bento; `TOL.TIM.350.201.DSK` top-bar pill — calls Tool |
| **Sidebar** | **Extension** (shell host) | `SHL.SPC.230.103.DSK` tool shortcut — navigates to Tool-backed views |
| **Taskbar** | **App** **(proposed)** | `TOL.TIM.150.101.DSK` tempo-bar — own entry point; uses same **Tool** crate |
| **Wear OS** | **App** **(proposed)** | `TOL.TIM.410.101.AND` — Wear binary; uses same **Tool** crate |

**One line:** Tempo **logic** = **Tool**; in-shell views = **Extension** surfaces over that Tool; dock/Wear = **Apps** in the `TOL.TIM` family.

### 3.3b Worked example: Billbot

| Layer | Type | What |
|-------|------|------|
| **Engine** | **Tool** | `extensions/tool-billbot` — invoice schemas (`TOL.BIL.110.201.DSK`), MCP `TOL.BIL.510.501.DSK` |
| **Slash embed** | **Extension** (shell host) | `TOL.BIL.350.201.DSK` `/invoice` in block editor — UI that invokes the Tool |

Future **`plugins/tempo`** or plugin-wrapped Billbot would shift **some** surfaces to **Plugin** hosts while the engine crate can remain **Tool** type.

### 3.4 **(proposed)** `plugin.toml` surface declarations

Not parsed by `central-plugin-sdk` today (`Contributes` has seam ids only). Intended shape for Tempo once `plugins/tempo` ships:

```toml
# (proposed) [[surfaces]] on a Plugin or Extension host — invokes tool-time-engine (Tool)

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

### 3.5 Surface × extension type (6 × 6)

**Tool column:** **No** on every row — Tools are invoked, not displayed.

| Surface | App | Plugin | Tool | Connector | Extension | Pack |
|---------|-----|--------|------|-----------|-----------|------|
| **Canvas** | **Conditional** — shell is Zone 4 host | **Yes** — `AGT.OBJ`, plugin panels | **No** | **No** | **Yes** — hosts `TOL.*.210.*`, `CVS.QRY` over Tools | **Yes** — injected views (`pack-freelance-ops`); rendered by host |
| **Widget** | **Conditional** — standalone App chrome | **Yes** — HQ / bento when plugin hosts | **No** | **No** | **Yes** — `TOL.*.310/350` widgets over Tools | **Conditional** — via referenced Tools + host |
| **Sidebar** | **No** | **Yes** — `SHL.RSB`, `SHL.SPC`, settings | **No** | **Conditional** — status via Plugin (`PLG.BNK.510.*`) | **Yes** — shortcuts, inspector | **No** |
| **Taskbar** | **Yes** — Tempo dock **App** `TOL.TIM.150` | **No** | **No** | **No** | **No** — in-shell pill is **widget**, not taskbar | **No** |
| **Wear OS** | **Yes** — Wear **App** **(proposed)** | **No** | **No** | **No** | **No** | **No** |
| **Phone** | **Yes** — MOB **App** | **Conditional** | **No** | **No** | **Conditional** — shell-hosted MOB UI | **No** |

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
  start([New Central deliverable]) --> q1{Own UI and lifecycle —<br/>boots independently?}
  q1 -->|Yes| app[App]
  q1 -->|No| q2{Extends a host through<br/>defined API plugin.toml / seams?}
  q2 -->|Yes| plug[Plugin]
  q2 -->|No| q3{Functional capability invoked<br/>by others — no direct UI?}
  q3 -->|Yes| tool[Tool]
  q3 -->|No| q4{Bridges external service<br/>auth + sync?}
  q4 -->|Yes| conn[Connector]
  q4 -->|No| q5{Installable template bundle<br/>types, properties, templates, views?}
  q5 -->|Yes| pack[Pack]
  q5 -->|No| ext[Extension — catch-all]
  app --> next[Ownership tier §2<br/>then surfaces §3]
  plug --> next
  tool --> next
  conn --> next
  pack --> next
  ext --> next
```

### 4.2 Numbered steps

1. **Own UI + lifecycle, boots independently?** → **App** (`central-shell`, `server-node`, `central-github-kanban`, Tempo taskbar/Wear **Apps**).
2. **Extends a host API, no own entry point?** → **Plugin** (`central-plugin-ai`, `central-plugin-finance`). *Tie-break:* if the artifact ships with **`plugin.toml`** on `MKT.TPL`, classify **Plugin** even when most code is connector sync (`central-plugin-finance`).
3. **Capability invoked by others, no user-facing UI?** → **Tool** (`extensions/tool-*`, `TOL.*`).
4. **External auth + sync, no product UI?** → **Connector** (`conn-anytype-mcp`; not the Finance **Plugin** crate as a whole).
5. **Template bundle for a Space?** → **Pack**.
6. **Otherwise → Extension** (catch-all — UI hosts, `hw-*`, Wasm glue).
7. Then **ownership tier** (§2) and **surface(s)** (§3.6). Tools never own surfaces; hosts call Tools.

---

## 5. Type × ownership matrix (6 × 4)

|  | **Local** | **External** | **Community** | **First-party** |
|--|-----------|--------------|---------------|-----------------|
| **App** | Dev `cargo run -p central-shell`; `central-github-kanban` | — | — | `central-shell`, `server-node` |
| **Plugin** | `--features plugin-hello` | Signed Wasm `MKT.TPL` **(proposed)** | `tier = community` | `central-plugin-ai`, `central-plugin-finance` |
| **Tool** | Unpublished `tool-*` in workspace | Third-party `tool-*` in pack **(proposed)** | Community `TOL` crate | `tool-time-engine`, `tool-ledger-finance`, … |
| **Connector** | `conn-github-projects` lib | Third-party `conn-*` | Community sync | `conn-anytype-mcp` |
| **Pack** | `install_type_pack` in tests | External signed pack **(proposed)** | `MKT.TPK` | CRM/JRN, `pack-media-library` |
| **Extension** | `hw-*`, dev UI glue | Hub Wasm **(proposed)** | Community Extension | Shell mounts over Tools |

---

## 6. Comparison table (six types)

| | App | Plugin | Tool | Connector | Pack | Extension |
|---|-----|--------|------|-----------|------|-----------|
| User interacts directly | **Yes** | Via host UI | **No** | **No** | Via host after install | Via hosted surfaces |
| Independent boot | **Yes** | **No** | **No** | **No** | **No** | **No** |
| Owns UI surfaces | **Yes** | Via host | **No** | **No** | **No** (hosts render) | **Yes** (typical host) |
| `plugin.toml` | No | **Yes** | No | Rare | No | No |
| Dewey home | `SHL.*`, `ENG.SRV` | `PLG.*`, `AGT.*` | **`TOL.*`** | `PLG.*` ingest | **`PCK.*`** | `CVS.*`, `SHL.*`, … |
| Example | `central-shell` | `central-plugin-ai` | `tool-time-engine` | `conn-anytype-mcp` | `pack-media-library` | Shell timeline UI over Tempo |

---

## 7. Repository inventory

| Path | Type | Why this type | Tier | Dewey |
|------|------|---------------|------|-------|
| `apps/central-shell` | **App** (binary) + hosts **Extension** surfaces for Tools | User-launched shell; Zone 4/`SHL` UI calls `TOL.*` crates | First-party | `SHL.*`, `CVS.*` |
| `apps/server-node` | App | Headless container/NAS entry point | First-party | `ENG.SRV` |
| `extensions/conn-github-projects` (`central-github-kanban`) | **App** (bin) + **Connector** (lib) | CLI **boots alone** → App; sync library → Connector | Local / FP | `PLG.GIT` *(proposed)* |
| `plugins/ai` | Plugin | `plugin.toml`; no launch without shell + `plugin-ai` | First-party | `PLG.AIX`, `AGT.*` |
| `plugins/finance` | Plugin | Extension Library card + seams; bank sync is connector *code inside* | First-party | `PLG.BNK` |
| `plugins/hello` | Plugin | SDK seam sample | First-party | — |
| `extensions/tool-ledger-finance` | **Tool** | Capability only; views on shell **Extension** | First-party | `TOL.LDG` |
| `extensions/tool-billbot` | **Tool** | `/invoice` embed = **Extension** surface (`TOL.BIL.350`) | First-party | `TOL.BIL` |
| `extensions/tool-time-engine` | **Tool** | Engine; canvas/widget = shell **Extension**; dock/Wear = **Apps** | First-party | `TOL.TIM` |
| `extensions/tool-community-engine` | **Tool** | Voting capability (“community” = product name) | First-party | `TOL.VOT` |
| `apps/central-shell` (TOL UI mounts) | **Extension** (host) | Renders `TOL.*.210/310/350` over Tool crates | First-party | `CVS.*`, `SHL.*` |
| `extensions/conn-anytype-mcp` | Connector | MCP bridge, no product UI | First-party | `PLG.ATP` |
| `extensions/hw-media-automation` | Extension | Hardware IPC, not external API connector | First-party | `PLG.MED` |
| `extensions/hw-solana-nfc` | Extension | NFC hardware bridge | First-party | `PLG.NFC` |
| `packs/pack-media-library` | Pack | JSON type-pack only | First-party | *(no dedicated `PCK` module)* |
| `packs/pack-freelance-ops` | Pack | Manifest references **Tool** ids + views for hosts | First-party | Manifest + `type-pack.json` |
| `installed-surfaces` CRM/JRN | Pack | Rust injectors into Space | First-party | `PCK.CRM`, `PCK.JRN` |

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