# Central extension types, ownership tiers, and surfaces

> **Work item:** `CNTRL-T-039` (#366)  
> **Audience:** Anyone extending Central — the Slint shell (`apps/central-shell`), a vault partition (**Space**), or the Marketplace.

Central is one **shell**, one **vault**, and many **Spaces**. Everything inside the vault is an **object** with a **type** and **properties**; **views** project objects on Zone 4; **packs**, **plugins**, **connectors**, and other **Marketplace extensions** install into a Space through the **Marketplace** (`EXT.MKT.*`) or the compile-time catalog (`crates/installed-surfaces`). **Extensions** (umbrella): plugins (connectors included), tools, apps, community hubs, templates, packs, layouts, and dashboards on **`EXT.MKT.*`**. **Skills are not extensions on the Marketplace** — **`AGT.SKL`** lives in **Agents Central** (`APP.AGT`) only (§1.3, §8.2).

This guide names **six extension types** (what you are building), **Community Templates** (user-contributed **content** for surfaces — not code), **four ownership tiers** (who ships it and how it reaches a vault), and **six surface types** (where the user sees it in or around the shell). **Pack** is the **only container type**: it may ship **any other extension type** as a dependency (§1.5). **Connectors** are a **subtype of Plugin** (`PLG.*` with connector subtype — §1.2.1), not a seventh type. Types, templates, tiers, and surfaces are **mostly orthogonal**: **Tools** and **Skills** have no UI of their own (Tools do work; Skills teach the agent); hosts render surfaces; **Community Templates** are content-only and do not bundle Apps, Plugins, Tools, or Skills unless wrapped in a **Pack**.

**Tools** (`TOL.*`) and **surfaces** split cleanly: e.g. `tool-time-engine` is the **Tool**; Tempo canvas/bento/sidebar live on **Extension** or **Plugin** hosts in `central-shell`; dock/Wear/phone builds are **Apps** on **`APP.*`** **(proposed)** — see §1.1 and §3.

Addressing uses Dewey v4: `LLL.MMM.CCC.III.PPP`. The last segment `PPP` is a **platform** (`DSK`, `COR`, `SVR`, …), never an ownership marker. Say **property**, never relation.

Stack model: [`docs/ARCHITECTURE.md`](../../ARCHITECTURE.md). Plugin seams and `[permissions]`: [`central-plugin-sdk`](../../../crates/plugin-sdk/README.md). Registry (read-only): [`docs/taxonomy/dewey.md`](../../taxonomy/dewey.md). Canonical **types and properties** catalogue: §9 (Unified Object Type and Property Library).

---

## Naming rule: people never see "extension"

**Decided by Powerline, 2026-12-26.** "Extension" is our internal collective name for apps, plugins, connectors, packs, tools and hubs.

- In the app, the feature is called **Marketplace**. Never "Extension Library", "Extension Marketplace" or "Extensions".
- Each item goes by its own kind: app, plugin, connector, pack, tool or hub.
- This covers everything a person can read: titles, buttons, placeholders, messages, errors, tooltips and Figma frames.
- Internal names stay as they are: the `extensions/` folder, crate names, code names and Dewey codes. A file extension, such as `.pdf`, is a different word and is fine.

---

## 0. Central vocabulary (read once)

| Term | In this repo |
|------|----------------|
| **Shell** | `apps/central-shell` — Zones 1–5 (`SHL.DOK`, `SHL.RAL`, `SHL.TOP`, Zone 4 `CVS.*`, `SHL.RAL`) |
| **Vault** | `crates/db-core` — Automerge objects + SQLite index per Space |
| **Marketplace** | `EXT.MKT` (Extensions: marketplace): **getting new things**, the discovery and install surface. Implementations live on **`APP`**, **`PLG`**, **`TOL`**, **`PCK`**, **`HUB`**, etc. (§8.1). **Skills excluded** — **`AGT.SKL`** in Agents Central only. |
| **Extensions** (umbrella and area) | Plugins (connectors included), tools, apps, community hubs, templates, packs, layouts, dashboards, and the area that holds them: the marketplace (`EXT.MKT`) and the extension hub (`EXT.MGR`, Extensions: installed hub). **Not Skills**. Distinct from the **Extension** catch-all *type* (§1). |
| **Community Template** | User-uploaded **surface** layout or content bundle — not an extension **type**; see §1.8 |
| **Plugin host** | `crates/ext-runtime` — Wasm/IPC; `plugin.toml` parsed by `central-plugin-sdk` |
| **Type pack install** | `installed_surfaces::install_type_pack` — injects types/properties from JSON into the active Space |
| **Access ledger** | Who may read/write objects — plugins, connectors, and the Central agent are grantees ([`ARCHITECTURE.md`](../../ARCHITECTURE.md)) |

---

## 1. Six extension types

Powerline decision order: **App → Plugin → Skill → Tool → Pack → Extension (catch-all)** (§4). Classify external **auth + sync** bridges as **Plugin (connector subtype)** (§1.2.1), not a separate type — **Approved by Joshua (Powerline), 2026-12-12**.

| Type | Role in Central | Usual location | Dewey layer |
|------|-----------------|----------------|-------------|
| **App** | Independent **UI + lifecycle**; boots **without** requiring the shell as host; owns surfaces (dock, taskbar, Wear, phone) | `apps/*`, companion bins | **`APP.*` (proposed, [#370](https://github.com/PoweredUpLabs/Central/issues/370))** |
| **Plugin** | Extends a **host** API (`central-plugin-sdk` / seams); **no** own entry point; **connector subtype** = external auth + sync (§1.2.1) | `plugins/*` + `plugin.toml`; some `extensions/conn-*` | `PLG.*`; agent UI also `AGT.*` / **`APP.AGT.*` (proposed)** |
| **Skill** | **Agent playbook** — teaches the Central agent *when/how* to combine Tools and Plugins | `extensions/skill-*` **(proposed)**; **not** `EXT.MKT` | **`AGT.SKL.*` (proposed)** — Agents Central / **`APP.AGT.*`** |
| **Tool** | **Capability / utility** — invoked by others; **no** direct user UI | `extensions/tool-*` | **`TOL.*`** |
| **Pack** | **Container** — signed bundle of dependencies + schema/templates | `packs/*`, `installed-surfaces` | `PCK.*` |
| **Extension** | **Catch-all** for everything else on Central core | `extensions/hw-*`, shell glue, Wasm, UI hosts | `SHL.*`, `CVS.*`, `ENG.EXH`, … |

### 1.1 App

**What it is**

An **App** owns an **independent entry point** (`main`, container CMD, OS launcher / **dock icon**). It can **start, run, and stop without** the Central desktop shell, even when it reads the same vault or sync (`ENG.SYN`). Apps own the **six surface types** when the user opens a dedicated window or device build (canvas, bento, sidebar, taskbar, Wear OS, phone) — the things you click on the dock.

**Dewey:** New work classifies under the **`APP`** layer **(proposed)** — module codes per app (`APP.AGT`, `APP.TIM`, …). The layer is being registered in **[#370](https://github.com/PoweredUpLabs/Central/issues/370) / CNTRL-T-041** in `docs/taxonomy/` (not in this PR). Marketplace **browse/install** UI stays on **`EXT.MKT.*`** where relevant; installed App artifacts carry **`APP.*`** ids.

Examples: **`apps/central-shell`** (primary shell binary today), **Agents App** epic ([#369](https://github.com/PoweredUpLabs/Central/issues/369) / CNTRL-F-083 — first-party **App** for all Central agent workflows and six surfaces), **`apps/server-node`** (headless NAS/Docker node), **`extensions/conn-github-projects`** binary **`central-github-kanban`** (operator CLI), and **(proposed)** detached Tempo **taskbar** / **Wear OS** / **phone** companions (`APP.TIM.*`) that share `tool-time-engine` but ship as their own binaries.

**What it is NOT**

- Not a **`plugins/*` module** — plugins cannot launch alone; the shell (or another App host) must already be running with the plugin loaded.
- Not a **Pack** (data injection only); connector sync inside a **Plugin** crate is not an **App** (no standalone “app” UX for that sync alone).

**When to use it instead of the other five extension types**

- Users (or the OS) must **open something directly** — desktop shell, mobile build, NAS node, dock timer window, watch face, admin CLI.
- A former **Tool** **promotes** to App when it gains its **own lifecycle and UI surface** and can boot independently.

**Crate / package ownership**

- Primary crate under `apps/<name>/` or `extensions/<name>/src/bin/*.rs` when the binary is the product.
- May depend on workspace `crates/*` and Extension library crates (e.g. future `tempo-bar` App depending on `tool-time-engine`).

**Dewey map**

| Binary / product | Codes **in repo today** | **`APP.*` mapping (proposed)** |
|------------------|-------------------------|--------------------------------|
| `central-shell` | `SHL.ENT`, `SHL.DOK` / `SHL.RAL` / `SHL.TOP`, Zone 4 `CVS.*` | **Flag:** shell chrome may stay **`SHL`/`CVS`**; the **shell binary** as a dock **App** may gain **`APP.HST.*`** under #370 — Powerline decides; **no code moves in this PR**. |
| `server-node` | `ENG.SRV` | **Flag:** headless node may stay **`ENG.SRV`** or map to **`APP.SRV.*`** when the App layer lands. |
| `central-github-kanban` | `PLG.GIT` *(proposed)* on connector lib | **Flag:** CLI **App** binary → **`APP.GIT.*` (proposed)**. |
| **Agents App** ([#369](https://github.com/PoweredUpLabs/Central/issues/369)) | Today agent UI mostly **`AGT.RUN`**, **`AGT.*`** under **`plugins/ai`** Plugin | **`APP.AGT.*` (proposed)** — target home for **Agents Central**, chat, approvals, schedules, BYO keys, voice, Skills catalogue, and mobile/Wear/taskbar surfaces (`APP.AGT.210.201.DSK`). |
| Tempo companions (taskbar / Wear / phone) | `PLG.TPO.150` / `410` patterns in docs | **`APP.TIM.*` (proposed)** — **App** hosts; engine stays **`PLG.TPO`**. |

Dock-first Apps use **`APP.<MMM>`** from first publish. **Skills** use **`AGT.SKL`**, not **`APP.*`** — **Approved by Joshua (Powerline), 2026-12-12**. See [`dewey-proposed.md`](../../taxonomy/dewey-proposed.md).

---

### 1.2 Plugin

**What it is**

A **Plugin** extends a **host application** through a defined API — today [`central-plugin-sdk`](../../../crates/plugin-sdk/README.md) seams (`panels`, `commands`, `topbar_launchers`, …) plus **`plugin.toml`**. It has **no independent entry point**: `cargo run -p central-plugin-ai` is not a product; users run **`central-shell`** with `--features plugin-ai` (or toggle install in `EXT.MKT.213`).

Examples: **`plugins/finance`** (bank setup UI + connector-subtype sync, `PLG.BNK`), **`plugins/hello`** (general plugin seam reference). **Agents Central** today ships as **`plugins/ai`** / **`AGT.RUN`** (transitional — migrates to **`APP.AGT`**, §1.1.1); it is **not** a connector-subtype plugin.

**What it is NOT**

- Not an **App** — including `plugins/ai` Slint under `plugins/ai/ui/agt/`: that UI is still **hosted** by the shell process; there is no separate `main` users launch for the AI plugin alone.
- Not an **Extension** catch-all — if it ships `plugin.toml` and registers on `EXT.MKT.213`, classify as **Plugin** even when it also contains connector code (Finance).
- Not a **Pack**.

**When to use it instead of the other five extension types**

- Behaviour must plug into **`central-shell`** (or another host App) via seams, with Marketplace install (`EXT.MKT.213.201.DSK`) and `[permissions]`.
- A **Tool** **promotes** to **Plugin** when the same capability is exposed **only** through a host API (`plugin.toml`) and still cannot boot alone.

**Crate ownership rules**

- `plugins/<name>/` + `plugin.toml`; `[plugin].id` in kebab case.
- First-party ids: `central-plugin-*` + `tier = "central-verified"` + host `TierProof::FirstPartyBuild` ([`effective_tier`](../../../crates/plugin-sdk/src/manifest.rs)).
- **Only** `central-plugin-sdk` as Central crate dependency (`dev_ops_080_101`).
- One `central-shell` Cargo feature per bundled first-party plugin (`plugin-ai`, `plugin-hello`).

**Dewey map**

| Crate | Modules · example IDs |
|-------|------------------------|
| `plugins/finance` | `PLG.BNK.410.201.DSK`, `PLG.BNK.610.201.DSK` |
| `plugins/hello` | Seam demo; category `misc` in `EXT.MKT.213` (general plugin — **not** connector subtype) |
| `plugins/ai` *(transitional)* | Adopted **`AGT.RUN.*`** + `AGT.*` UI slots — **migrates to `APP.AGT`** (§1.1.1), **not** connector subtype |

#### 1.2.1 Plugin subtype: connector

**Approved by Joshua (Powerline), 2026-12-12.** **Connectors are not a separate extension type.** They are **`PLG.*` plugins** whose primary job is **external auth + sync** into the vault (OAuth/API tokens in the OS secret store, scheduled sync, ingestion into typed objects). Setup/status UI still lives on **Plugin** surfaces (`PLG.BNK.410.*`, …). Connector-subtype plugins **list on `EXT.MKT.213`** with other plugins (**no Connectors storefront filter** — decision §1 withdrawn).

**Registered connector-subtype modules (six):** **`PLG.BNK`**, **`PLG.GML`**, **`PLG.GCL`**, **`PLG.NFC`**, **`PLG.MED`**, **`PLG.ATP`**. Proposed: **`PLG.GIT`** (GitHub); **Agents Central connector companions** ([#369](https://github.com/PoweredUpLabs/Central/issues/369)) **`AGT.BYK`** (BYO AI keys), **`AGT.VCE`** (voice models) — **Approved by Joshua (Powerline), 2026-12-12**. **`PLG.CHT` Central Talk** is a **full companion plugin**, **not** connector-subtype (§1.1.1). **`MKT.CNP`** **withdrawn**. **`AGT.RUN`** → **`APP.AGT`** (§1.1.1).

**What connector-style code is NOT**

- Not **`tool-ledger-finance`** — vault views/MCP over objects already in the vault (`APP.LDG`).
- Not a vault **`system/connector` object** alone — that record is data; the subtype is the **Rust bridge** plugin (or conn crate shipped as a plugin card).
- Not a separate top-level **Extension** when it ships as **`plugin.toml`** on **`EXT.MKT.213`**.

**Crate ownership**

- Prefer `plugins/<name>/` with `plugin.toml`, or `extensions/conn-<service>/` registered as a **plugin card** (`PLG.ATP`, proposed `PLG.GIT`).
- Declare `network` and `secrets` in the plugin manifest (`central-plugin-finance` → `simplefin.org`, `plaid.com`).
- Workspace-only conn libs without `plugin.toml` stay **local tier** (§2.4).

| Path | Module | Notes |
|------|--------|--------|
| `conn-anytype-mcp` | `PLG.ATP` | Connector-subtype plugin card |
| `conn-github-projects` | **`PLG.GIT` (proposed)** | Tests cite module; connector-subtype when adopted |
| `plugins/finance` (`bank_sync`) | `PLG.BNK` | Sync logic inside finance **Plugin** |
| `extensions/hw-solana-nfc` | `PLG.NFC` | Connector-subtype |
| `extensions/hw-media-automation` | `PLG.MED` | Connector-subtype |
| *(reserved)* | `PLG.GML`, `PLG.GCL` | Gmail / Calendar — connector subtype, crates TBD |
| *(proposed #369)* | `AGT.BYK`, `AGT.VCE` | Agents Central connector-subtype companions |
| *(proposed #369)* | **`PLG.CHT`** | **Central Talk** — full plugin on **`EXT.MKT.213`** |

---

#### 1.1.1 Worked example: Agents Central + companion plugins

**Approved by Joshua (Powerline), 2026-12-12.** The **Central agent** product is an **App**, not a connector:

| Layer | Role | Today | Target |
|-------|------|-------|--------|
| **`APP.AGT`** **(proposed)** | **Agents Central** — dock App, chat, approvals, Skills catalogue, six surfaces | UI/runtime mostly under **`plugins/ai`** + **`AGT.*`** | Own `apps/` / **`APP.AGT.*`** Dewey |
| **`AGT.RUN`** *(adopted)* | Transitional plugin module (12 🧪 `AGT.RUN.*` components, tests `agt_run_*`) | `plugins/ai`, `plugin.toml` | **Approved to migrate to APP.AGT (Joshua, 2026-12-12); codes unchanged until the migration PR (MAJOR)** |
| **`AGT.BYK` / `VCE`** **(proposed)** | **Connector-subtype** companions: BYO AI keys, remote voice model providers | Partially in `plugins/ai` / settings today | Plugin cards on **`EXT.MKT.213`** |
| **`PLG.CHT`** **(proposed)** | **Central Talk** — **full plugin**: own GUI (drawer/window), **backend talk-server binaries**, dedicated plugin crate; companion to Agents Central | Voice loop + STT/TTS in `plugins/ai` today (`AGT.RUN.61x`/`63x`/`65x` **candidates** for `PLG.CHT` in MAJOR migration — `dewey-proposed.md` §6) | Install on **`EXT.MKT.213`** **Plugins** tab; **`binary_distribution`** **(proposed)** in `plugin.toml` §1.9 |
| **`AGT.SKL`** **(proposed)** | Skills — agent-only, **not** `EXT.MKT`; catalogue in Agents Central | — | Bundles + enable UI in **`APP.AGT`** |

Reference pattern: **one App (`APP.AGT`)** + **connector-subtype companions (`AGT.BYK`, `AGT.VCE`)** + **one full companion plugin (`PLG.CHT` Central Talk)** + **Skills (`AGT.SKL`)**.

---

### 1.3 Skill

**What it is**

A **Skill** is a **packaged capability an AI agent** (the Central agent, `AGT.*` in **`plugins/ai`**) can **invoke**. It teaches the agent **how to perform a specific task** using the **Tools**, **Connectors**, **Plugins**, and APIs available in the vault — instructions, bindings, and guardrails, not executable vault logic by itself.

**What it contains**

| Piece | Purpose |
|-------|---------|
| **Instructions** | Task description, steps, and constraints for the agent loop |
| **Tool bindings** | Canonical ids of **Tools**, **Connectors**, and **Plugins** the skill may use (`tool-ledger-finance`, `central-plugin-finance`, …) |
| **Parameter schemas** | Inputs/outputs for the skill invocation (JSON schema **(proposed)**) |
| **Examples** | Optional few-shot or worked examples **(proposed)** |
| **Guardrails / permissions** | Allowed MCP effect classes and Tool grants — same vocabulary as agent policy ([#141](https://github.com/PoweredUpLabs/Central/issues/141), `plugins/ai/src/agent/policy.rs`, `AGT.RUN.510.401.COR`) |

**What it is NOT**

- Not a **Tool** — Tools **do** work (ledger math, scheduling, MCP handlers); Skills **describe when and how** to combine them. A Skill without Tools is documentation only.
- Not a **Plugin** — Plugins host UI and seams in the shell; **`central-plugin-ai`** is the **Plugin** that runs the Central agent. Skills install into the agent catalog; they do not add `plugin.toml` seams.
- Not a **Community Template** — Skills are agent-facing, not Zone 4 layout content.

**Where it lives**

- **Not on `EXT.MKT.*`** — **Approved by Joshua (Powerline), 2026-12-12.** Skills are **agent-only**: catalogue, enable, and pre-install UI live in **Agents Central** under **`APP.AGT.*`** ([#369](https://github.com/PoweredUpLabs/Central/issues/369)); artifact Dewey **`AGT.SKL.*`**. Requires AI plugin / `features ai` until Agents App ships.

**Packs**

- **Bundlable** like any non-core extension type (§1.5): `dependencies[]` row with `"type": "skill"`, listed under **`install_summary.dependencies.skill`** (§1.5.4).

**Dewey (proposed)**

| Role | Code | Notes |
|------|------|--------|
| Skill extension type | **`AGT.SKL.<MMM>`** | **`AGT`** layer (agent runtime), not **`APP`** or **`EXT.MKT`** — **Approved by Joshua (Powerline), 2026-12-12**. |
| Install / detail surface | **`AGT.SKL.210.201.DSK`** | Pre-install summary in Agents Central **(proposed)** |
| Marketplace browse | **(none)** | **Not** listed in the Marketplace; surfaced in **Agents Central** only |

See [`dewey-proposed.md`](../../taxonomy/dewey-proposed.md).

**Crate / package ownership**

- **No `MKT` listing required.** When a skill ships as a **pack dependency** or side-load bundle, it **still** SHOULD be **one crate** or one signed bundle tree (`extensions/skill-<name>/`) — same spirit as §1.9, but storefront discovery is **Agents Central**, not **`EXT.MKT.*`**.

---

### 1.4 Tool

**What it is**

A **Tool** is a **functional capability or utility** that performs a specific task on the vault (schemas, calculations, scheduling, MCP handlers, capability manifests). The user does **not** interact with the Tool directly — **Apps**, **Plugins**, and **Extensions** call into it. Tools map to the **`TOL`** Dewey layer and usually live in **`extensions/tool-*`**.

Examples: **`tool-time-engine`** (`PLG.TPO` — TimeBlock schema, radial scheduling, `capability_manifest()`), **`tool-ledger-finance`** (`APP.LDG`), **`tool-billbot`** (`PLG.INV`), **`tool-community-engine`** (`TOL.POL` / voting), future **`TOL.CLC`** calculators.

**What it is NOT**

- Not a **surface** — ledger boards (`APP.LDG.210.201.DSK`), timer bento (`PLG.TPO.310.101.DSK`), and `/invoice` slash embeds (`PLG.INV.350.201.DSK`) are **UI on a host type**, not the Tool itself.
- Not a **Plugin** unless the whole product is re-packaged with `plugin.toml` and host seams only (promotion).
- Not **connector-subtype Plugin** sync — Tools work on vault objects; a **Plugin (connector subtype)** may sync external data, then a Tool operates on vault objects.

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
| `tool-time-engine` | `PLG.TPO` | `PLG.TPO.110.201.DSK` (inject TimeBlock) |
| `tool-ledger-finance` | `APP.LDG` | `APP.LDG.110.201.DSK`, MCP `APP.LDG.510.501.DSK` |
| `tool-billbot` | `PLG.INV` | `PLG.INV.110.201.DSK`, MCP `PLG.INV.510.501.DSK` |

---

### 1.5 Pack

**What it is**

**Pack is the container type.** A **Pack** is a **cryptographically signed**, content-addressed (**BLAKE3 `cid`**), **self-contained installable unit** on **`EXT.MKT.212`** (or `install_type_pack` in tests). It **declares and ships all dependencies** so nothing is missing at install time ([`ARCHITECTURE.md`](../../ARCHITECTURE.md)).

**Only Packs** may **contain other extension types**. Apps, Plugins, Skills, Tools, Connectors, Extensions, and standalone Community Templates do **not** nest dependencies; they are listed **inside** a Pack’s **`dependencies[]`** (bundled artifact or referenced id).

| Dependency class | Extension types included | Vault / schema payloads (use Unified Library §9) |
|------------------|--------------------------|---------------------------------------------------|
| **Code & bridges** | **App**, **Plugin**, **Skill**, **Tool**, **Connector**, **Extension**, and **future taxonomy types** | Each `dependencies[]` row: **`type`** (open-ended string — see §1.5.4), `id`, `version`, `dewey`, `tier`, `bundled`, optional `library_id`, `cid` when bundled |
| **Surface content** | **Community Template** (any subtype §1.8.1) | `contents.community_templates[]` — same portable shape as hub uploads |
| **Schema & data** | *(not extension types — pack payloads)* | **`contents.object_types`**, **`contents.property_definitions`** (`library_id`), **`contents.seeded_objects`**, **`contents.templates`** (`system/template`) |

**Worked example — budgeting / freelance financial ops:** [`pack-freelance-ops`](../../../packs/pack-freelance-ops/manifest.json) is the in-repo precursor for a **budgeting pack** that pulls together ledger UI (**Extension** hosts in `central-shell`), **`tool-ledger-finance`** (`APP.LDG`), **`tool-billbot`** (`PLG.INV`), bank ingestion via **`central-plugin-finance`** (`PLG.BNK` — connector logic inside the plugin), and type/schema payloads in `type-pack.json` (Transaction, Invoice, …). A **(proposed)** row would add **`type: "app"`** only if a standalone budgeting binary ships beside the shell.

**What it is NOT**

- Not a replacement for the things it contains — a Pack **orchestrates install**; Tools/Plugins/Apps still have their own types when classified alone.
- Not a **Community Template** — templates inside a pack are **payload**; the **Pack** is the signed wrapper.

**When to use it instead of the other five extension types**

- You ship a **product slice** (budgeting, CRM, journal) that needs **multiple extension types + schema + templates** installed **atomically**.

**Container rule:** If the deliverable is “install these Tools, Plugins, Connectors, … together,” it is always a **Pack**, even when it also includes only content.

**Bundlable rule (future-proof):**

> **Any type that lives on top of the Central core is bundlable into a Pack as a dependency** — not only the types listed in this guide, but any type that exists in the taxonomy or is added later.

**Principle:** Packs are **dependency bundles**. If something sits **above** the core, a Pack may ship it. **Core** workspace crates are **not** bundlable dependencies — they ship with the product binary. The line follows [`AGENTS.md`](../../AGENTS.md) / [`docs/ARCHITECTURE.md`](../../ARCHITECTURE.md): **core** = `apps/central-shell`, `apps/server-node`, `crates/db-core`, `crates/db-sync`, `crates/ext-runtime`, `crates/ui-bridge`, `crates/storage-cas`, `crates/vault-keys`, and the shared engine stack; **above core** = `extensions/*`, `plugins/*`, `packs/*`, hub/marketplace payloads, and future taxonomy extension types. Packs **reference or bundle** the latter; they do not re-ship `db-core` or the shell crate.

**Crate / package ownership**

| Form | Where |
|------|--------|
| **JSON type pack** | `packs/pack-<id>/type-pack.json` (+ optional `manifest.json`) |
| **Rust-first pack** | `crates/installed-surfaces/src/{crm,journal}.rs` |

**Dewey map:** `PCK.CRM.110.201.DSK`, `PCK.JRN.110.201.DSK`; other pack folders **(proposed)** `PCK.<MMM>` until registered.

**Library reuse:** `contents.object_types` and `contents.property_definitions` MUST reference **canonical library ids** (§9) where a match exists — not ad hoc display names. Today’s `type-pack.json` uses human names; `install_type_pack` slug-matches and reuses (`crates/installed-surfaces/src/type_pack.rs`); the unified library makes that explicit in manifests **(proposed `library_id` fields)**.

#### 1.6.1 Pack vs Community Template

| | **Pack** | **Community Template** |
|---|----------|------------------------|
| **Who authors** | First-party or **curated** publishers | **Anyone** who can upload to a hub / marketplace flow |
| **Review & curation** | Gate before `EXT.MKT.212`; types/properties must match content model | Community moderation; lighter bar than a full pack |
| **Scope** | **Only container type** — **any** mix of Apps, Plugins, Skills, Tools, Connectors, Extensions, Community Templates, types, properties, seeded objects, object templates | **One** portable **content** unit — **cannot** declare or ship other extension types |
| **Dewey** | **`PCK.<MMM>`** | **`HUB.TMP.<MMM>`** **(proposed)** under layer **HUB** (public community spaces); discovery via **`EXT.MKT.211`**; hub hosting context **`HUB.CUS`** |
| **Tier** | Usually **First-party** or **External** signed; community packs possible after review | **Community** (default product pairing — see §2 note) |
| **Distribution** | **`EXT.MKT.212`** (Packs tab) | Community **hubs** and hub browse (`EXT.MKT.211`); not the Packs tab |
| **New types / properties / seeded records** | **Yes** — `object_types`, `property_definitions`, `seeded_objects`, `templates` in pack `contents` | **No** — may include **object-template** *content* but not `ObjectType` / property schema or seed rows |
| **Unit of portability** | **Signed Pack** — one `cid` + `signature` on `manifest.json`; installs atomically on **`EXT.MKT.212`** | **Single template manifest** — five lifecycle ops (§1.8.2); hub or side-load |
| **Bundling** | **`dependencies[]`** for extension types + **`contents`** for schema/templates | Standalone artifact; embeddable only inside a **Pack** |
| **Contains other extension types?** | **Yes** (only type that can) | **No** |

#### 1.6.2 Dependencies, Community Templates, and tier trust

A **Pack** is the **signed, install-as-a-unit container**. A **Community Template** is an **individual portable content unit** (dashboard layout, view preset, object starter, etc.). Template JSON may be copied into **`contents.community_templates[]`**; Tools/Plugins/etc. appear in **`dependencies[]`**:

| Situation | Classification |
|-----------|----------------|
| User uploads one layout to a hub | **Community Template** |
| Curator ships schema + three dashboard layouts in one signed `manifest.json` | **Pack** (schema optional; templates **bundled**) |
| Pack lists **`tool-ledger-finance`** + **`central-plugin-finance`** + schema | **Pack** — extension dependencies + `contents` (`pack-freelance-ops` pattern) |
| Pack contains **only** Community Templates, no code deps | Still **Pack** on **`EXT.MKT.212`** if signed — not a hub loose upload |

**Tier and signature (mixed-tier contents)**

| Field | Rule |
|-------|------|
| **Pack `signature` / `cid`** | Covers the **canonical machine manifest** (including **`install_summary`**) **and** every bundled blob. Host verifies **one** pack signature before **`EXT.MKT.212`** install (§1.5.4). |
| **Pack publisher tier** | The Pack card tier (First-party / Community / External) comes from the **pack manifest** + marketplace signing — may **differ** from dependencies inside. |
| **Per-item `tier` on each dependency / template** | **Retained** for badges and policy (e.g. Community tool inside a First-party pack). |
| **Effective trust per dependency** | Host still runs **`effective_tier`** on each Plugin/Tool/Connector claim (`central-plugin-sdk`) — false `central-verified` is **downgraded** even when the Pack is First-party. Pack signature gates **distribution**; **runtime tier** stays per artifact. |
| **Standalone hub template** | No pack wrapper — hub publisher + **(proposed)** template signature. |

#### 1.6.3 Install-time behaviour **(proposed)**

| Step | Behaviour |
|------|-----------|
| **Resolve** | Topological sort of `dependencies[]` by `type` and version constraints; satisfy `contents` library ids (§9); manifest inventory must match archive **(proposed)**. *Today:* type-only subset via `install_required_packs` / `missing_packs` (`pack_deps.rs`) when a plugin lists `[requires] packs`. |
| **Pre-install** | User reads full **`install_summary`** (§1.5.4) on **`EXT.MKT.212`** before confirm **(proposed)**. |
| **Already installed** | If dependency id + compatible version already in Space/vault, **skip** re-install (like `already_present` in `RequiredPacksInstall`) unless pack requires newer **(proposed)**. |
| **Version conflict** | Block install with explicit error, or prompt to upgrade dependency **(proposed)** — no silent downgrade. |
| **Atomicity** | **Target:** single transaction — schema, seeded objects, template apply, and dependency enablement **commit together** or **roll back**. *Today:* `install_required_packs` notes partial progress if a later pack fails; full pack rollback is **(proposed)**. |
| **Enable** | Plugins/Tools/Connectors: toggle `EXT.MKT.213` / compile features / register surfaces after vault writes succeed **(proposed)** unified orchestrator. |

*Tiers vs categories:* **Pack** and **Community Template** are not tiers themselves, but **Pack** today implies first-party or curated distribution on **`EXT.MKT.212`**, and **Community Template** implies **Community** tier. That is the **default marketplace pairing**, not a hard rule — a reviewed community **pack** can still land on `EXT.MKT.212` at Community tier; a Powerline-published surface layout could be first-party **content** without being a **Pack**.

#### 1.6.4 Exhaustive Pack manifest **(required)**

Every Pack **MUST** ship an **exhaustive, human-readable inventory** of **everything** being installed — counts and names per category. No user should download a Pack and discover **missing or undeclared** dependencies. The manifest is the **single source of truth** for what a Pack contains.

**Categories (minimum — list all that apply, including empty with count `0`):**

| Category | Where declared |
|----------|----------------|
| Object types | `contents.object_types` + `install_summary.object_types` |
| Properties | `contents.property_definitions` |
| Seeded objects | `contents.seeded_objects` |
| Object templates (`system/template`) | `contents.templates` |
| Skills | `dependencies[]` where `type` is `skill` |
| Tools | `dependencies[]` where `type` is `tool` |
| Plugins | `dependencies[]` where `type` is `plugin` |
| Connectors | `dependencies[]` where `type` is `connector` |
| Apps | `dependencies[]` where `type` is `app` |
| Extensions | `dependencies[]` where `type` is `extension` |
| Community templates | `contents.community_templates[]` — **group counts by `subtype`** (§1.8.1) |
| **Other / future types** | `dependencies[]` rows whose `type` is not in this table yet — still **named and counted** |

**One source, two outputs.** The machine-readable `manifest.json` (and nested `contents` / `dependencies`) is the **source**. A generated **`MANIFEST.md`** (or equivalent) and the **pre-install summary UI** are **derived from that source** at publish time so prose and JSON **cannot drift**.

**Per-item fields (dependencies and content rows):** `name` / `id`, **`type`** (open-ended string enum — see below), **`bundled`** vs **referenced**, **`version`**, **`tier`**, **`library_id`** (`lib:type:*` / `lib:prop:*` from §9) where applicable, **`dewey`**.

**`dependencies[].type` (open-ended):** A **string**, not a closed schema enum. Known values today: `app`, `plugin`, `skill`, `tool`, `connector`, `extension`. New taxonomy extension types add **new `type` strings** without a manifest schema version bump; hosts **(proposed)** map unknown `type` values to install handlers generically or reject with a clear error.

**Validation (proposed):** Pack linter and installer **reject** a Pack when (a) archive bytes or `cid` blobs contain an artifact **not listed** in the manifest, (b) a manifest entry is **missing** from the archive, or (c) a runtime dependency would be pulled that is **undeclared**.

**Signature:** The pack **`signature`** covers the **canonical machine manifest** (including `install_summary`) **and** every bundled blob in the archive. Changing inventory without re-signing invalidates the Pack.

**Pre-install view:** **`EXT.MKT.212.201.DSK`** (and quick-add **`EXT.MKT.212.202.DSK`**) show the full **`install_summary`** — every category, count, and name — before the user confirms install **(proposed)**; today’s packs tab preview is incomplete relative to this requirement.

---

### 1.6 Extension (catch-all)

**What it is**

**Extension** is everything on Central’s core that is **not** App, Plugin, Skill, Tool, or Pack (external sync ⇒ **Plugin connector subtype**, §1.2.1). Extensions **host surfaces** and **invoke Tools**.

Examples: **`central-shell`** code mounting `PLG.TPO.210.201.DSK`; Billbot **`/invoice` embed** (`PLG.INV.350.201.DSK`) — **Extension** surface calling **`tool-billbot`** **Tool**; **`hw-solana-nfc`**, **`hw-media-automation`**; `ENG.EXH` Wasm guests.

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

### 1.8 Community Templates (content category)

**What it is**

**Community Templates** are **user-contributed template bundles for specific surfaces** — dashboards, editors, views, canvases, bento layouts, and similar. Anyone with upload rights can publish them; any user can install them into a Space that already has the required types. They are **content, not code**: no `cargo` crate, no `plugin.toml`, no independent process or lifecycle.

- They **target surface kinds** from §3: **Canvas**, **Bento**, **Sidebar** (layout presets), and **(proposed)** phone layouts — wherever the host exposes “apply template”.
- They carry the **Community** ownership tier (§2.2) by default.

**What it is NOT**

- Not a **Pack** — packs inject **Space-level** schema (`types`, **properties**, templates, views). If the deliverable is a curated whole-Space bundle, classify **Pack** (§4, step 1b).
- Not a **Tool**, **Plugin**, or **App** — nothing executes at install beyond writing objects/layout JSON into the vault.
- Not **`HUB.CUS` alone** — that id is the **join/host hub** flow; template **artifacts** need their own module (below).

**Dewey map**

Registered **HUB** layer today covers public community spaces (`HUB.CUS.010.401.DSK` join/host). There is **no** registered module yet for downloadable surface templates. Until Powerline approves one:

| | |
|--|--|
| **(proposed)** module | **`HUB.TMP.<MMM>`** — community **surface template** families under layer **HUB** (same layer as hubs, distinct from **`PCK.*`**) |
| **Example id shape** | `HUB.TMP.DSH.110.201.DSK` **(proposed)** — dashboard canvas template publish slot |
| **Marketplace** | Browse/install alongside hubs: **`EXT.MKT.211.201.DSK`** (existing tab intent) |

Community content does **not** use a separate **`COM` layer** — only **`HUB.*`** modules (including proposed **`HUB.COM`**, which is a HUB module and not that layer; see [`docs/taxonomy/dewey-proposed.md`](../../taxonomy/dewey-proposed.md)).

**When to use**

- After §4 step **1a** (content, not functionality) and **not** a full Space schema bundle.

#### 1.8.1 Template subtypes (at least these)

Community Templates are not one blob format — contributors pick a **subtype** that matches the surface or structural element being templated. The list below is **at least these** six; hubs may add more (e.g. extra bento cards, sidebar inspector presets) under the same **`HUB.TMP.*` (proposed)** module with new `MMM` mnemonics.

**Pack overlap:** A **Pack** may bundle Community Templates **and** mint schema (`object_types`, `property_definitions`), seed **records** (`seeded_objects`), and ship **`system/template`** entries (`templates`). A standalone **Community Template** never includes those pack `contents` kinds — it only **fills or arranges** UI/content on types that already exist. Hub upload with new `ObjectType` / property definitions / seeded objects ⇒ **Pack**, not Community Template.

| Subtype | One line | Targets (surface / structure) | Maps to in Central (real codes) |
|---------|----------|-------------------------------|-----------------------------------|
| **Object templates** | Reusable starting bodies for **objects** (notes, records, entities) of an **existing** type | New-object flow, type default template, block-tree starter | `system/template` objects; editor `CVS.SCM.220.201.DSK` (template block-tree editor), `CVS.SCM.220.202.DSK` (apply template to new object); type defaults `SHL.RAL.330.101.DSK`–`330.202.DSK` (templates panel in edit-type sidebar `SHL.RAL.250.001.DSK`) |
| **Shell layout templates** | Preset for **where chrome sits** — channel/left side rails, top bar, right sidebar visibility, panel mode — not object content | Zones 1–3 + Zone 5 frame; adaptive shell | `SHL.ENT.010.001.DSK` (4-zone frame), `SHL.DOK.*`, `SHL.RAL.*`, `SHL.TOP.*`, `SHL.RAL.040.001.DSK`; mobile chrome `SHL.ENT.020.001.MOB` |
| **Dashboard templates** | Saved **bento layout** and bento arrangement for a Space or global Home dashboard | Dashboard **canvas** surface (§3) | `SHL.BNT` — `SHL.BNT.010.002.DSK` (bento router), `SHL.BNT.240.101.DSK` / `SHL.BNT.240.102.DSK` (global vs Space overview), `SHL.BNT.110.202.DSK` (customize layout); community publish slot `HUB.TMP.DSH.110.201.DSK` **(proposed)** |
| **Editor templates** | Block layout, slash commands, and editor chrome presets for editing **one object** | Zone 4 **block editor** canvas | `CVS.BLK` — `CVS.BLK.010.001.DSK` (object editor container), block types under `CVS.BLK.140.*` / `CVS.BLK.210.*`; tool slash embeds e.g. `PLG.INV.350.201.DSK` are **host Extension** surfaces, not template subtypes themselves |
| **View templates** | Saved **query view** definition: layout mode, filters, sorts, columns, grouping — applied to a type or set | Zone 4 **view** mount (not the block editor body) | `CVS.QRY` — `CVS.QRY.010.001.DSK` (view chrome), `CVS.QRY.120.203.DSK` (layout chooser), layout bodies `CVS.QRY.210.201.DSK` (table), `220.201.DSK` (kanban), `230.201.DSK` (timeline), `240.101.DSK` (gallery); new row defaults `CVS.QRY.010.202.DSK` |
| **Canvas templates** | Full Zone 4 **canvas mode** preset when the main body is not only a single object editor — dashboards, mounted tool timelines, or hybrid layouts | Zone 4 **canvas** (§3) | Parent modules `SHL.BNT`, `CVS.QRY`, `CVS.BLK`, and tool mounts `TOL.*.210.201.DSK` (e.g. `PLG.TPO.210.201.DSK`, `APP.LDG.210.201.DSK` on shell **Extension** hosts); community bundle id family `HUB.TMP.CVS.110.201.DSK` **(proposed)** when the preset spans modules |

#### 1.8.2 Portability spec

Every **Community Template** — whether uploaded alone or listed under a Pack’s **`contents.community_templates`** — MUST support the same five lifecycle operations. **Packs** add signing and **atomic install** of **`dependencies[]`** (all extension types) plus **`contents`** (schema/templates) in one **`EXT.MKT.212`** action (§1.5.2–§1.5.3).

**Lifecycle operations (required)**

| Operation | One line | Central mapping |
|-----------|----------|-----------------|
| **Upload** | Contributor pushes a self-contained bundle to a hub or catalog index. | **(proposed)** hub publisher API behind **`EXT.MKT.211.201.DSK`** (`apps/central-shell/ui/marketplace/hubs.slint`). |
| **Export** | Serialize the template from a Space into the portable manifest + asset files. | **(proposed)** template export job; *related today:* member Space export writes `manifest.json` to disk (`remove_space_member_with_export`, test `ENG.MBR.230.202.COR`) — member scope, not `HUB.TMP`. |
| **Import** | Load a portable bundle from disk or sync into a vault **without** marketplace UI. | **(proposed)** side-load importer; *analog today:* `install_type_pack` reads in-repo `type-pack.json` in tests (`crates/installed-surfaces/tests/ext_mkt_212_202.rs`). |
| **Download** | Fetch the bundle bytes (and thumbnails) by content address. | Pack manifests already declare **`cid`** (`packs/pack-freelance-ops/manifest.json`); sync stack: fetch blobs on demand over **`ENG.SYN` / iroh** ([`ARCHITECTURE.md`](../../ARCHITECTURE.md)). **(proposed)** same CID layout for standalone template bundles on hubs. |
| **Install** | Apply the template onto declared surface(s) in the active Space. | **Pack path:** show **`install_summary`** (§1.5.4) then `install_type_pack` + **`EXT.MKT.212.201.DSK`** / **`EXT.MKT.212.202.DSK`**. **Community Template path:** **(proposed)** apply handler keyed by subtype (§1.8.1) under **`EXT.MKT.211`**. |

**Pack portability (§1.5.4):** Machine `manifest.json` + generated **`MANIFEST.md`** share one source; **`signature`** binds both to the archive. Linter/installer reject undeclared blobs **(proposed)**.

**Packaging format requirements**

A template bundle MUST be **self-contained** (all render assets addressable from the manifest). Reuse pack naming where it fits (`pack_id`-style ids, `version`, `description`, `cid`, `author_pubkey`, `signature` on **pack** wrappers only).

| Required field | Meaning |
|----------------|---------|
| **`dewey`** | Primary Dewey id for the template family (e.g. `HUB.TMP.DSH.110.201.DSK` **(proposed)** or applying surface such as `SHL.BNT.240.102.DSK`). |
| **`tier`** | Ownership tier metadata (`community`, `external`, …) — same vocabulary as `plugin.toml` `tier`. |
| **`subtype`** | One of §1.8.1 (`object`, `shell_layout`, `dashboard`, `editor`, `view`, `canvas`). |
| **`surfaces`** | One or more of the six surface kinds (§3): `canvas`, `bento`, `sidebar`, `taskbar`, `wear_os`, `phone`. |
| **`assets`** | Content-addressed blobs (layouts, block trees, icons) referenced by **`cid`**; thumbnails optional. |
| **`compatibility`** | **(proposed)** `min_shell_version`, `required_types[]` (**canonical** `lib:type:*` ids from §9), optional `required_tools[]` — parallel to pack tool dependencies in `manifest.json`. |

**Manifest example (proposed)** — standalone Community Template; embedded copies omit top-level pack `signature` when nested under `community_templates[]`:

```json
{
  "template_id": "hub-dashboard-weekly-review",
  "name": "Weekly review bento",
  "version": "1.0.0",
  "description": "Space overview dashboard with capture and schedule bentos.",
  "dewey": "HUB.TMP.DSH.110.201.DSK",
  "tier": "community",
  "subtype": "dashboard",
  "surfaces": ["canvas", "bento"],
  "compatibility": {
    "min_shell_version": "0.1.0",
    "required_types": ["note", "time_block"]
  },
  "assets": {
    "layout": "bafy…layout-cid",
    "preview": "bafy…thumb-cid"
  },
  "cid": "f1e2…whole-bundle-cid",
  "author_pubkey": "ed25519-…",
  "signature": "sig-…"
}
```

**Pack manifest** — extend existing `packs/*/manifest.json`. Top-level **`cid`**, **`author_pubkey`**, **`signature`** cover **`manifest.json` + archive**. **`install_summary`** is the exhaustive inventory (§1.5.4); **`MANIFEST.md`** in the bundle is generated from the same source **(proposed)**.

```json
{
  "pack_id": "pack-example",
  "name": "Example starter kit",
  "version": "1.0.0",
  "description": "…",
  "cid": "f1e2…whole-pack-cid",
  "author_pubkey": "ed25519-…",
  "signature": "sig-…",
  "install_summary": {
    "object_types": { "count": 2, "names": ["Transaction", "Invoice"] },
    "property_definitions": { "count": 2, "names": ["Amount", "Status"] },
    "seeded_objects": { "count": 1, "names": ["Pack readme"] },
    "object_templates": { "count": 1, "names": ["daily-log"] },
    "community_templates": {
      "count": 2,
      "by_subtype": { "dashboard": 1, "view": 1 },
      "names": ["weekly-dashboard", "freelance-kanban-view"]
    },
    "dependencies": {
      "app": { "count": 0, "items": [] },
      "skill": { "count": 1, "items": [{ "id": "skill-reconcile-ledger", "bundled": true, "version": "0.1.0", "tier": "central-verified" }] },
      "plugin": { "count": 1, "items": [{ "id": "central-plugin-finance", "bundled": false, "version": ">=0.1.0", "tier": "central-verified" }] },
      "tool": { "count": 2, "items": [{ "id": "tool-ledger-finance", "bundled": true, "version": "0.1.0", "tier": "central-verified" }, { "id": "tool-billbot", "bundled": true, "version": "0.1.0", "tier": "central-verified" }] },
      "connector": { "count": 1, "items": [{ "id": "conn-banking-sync", "bundled": false, "version": "0.1.0", "tier": "central-verified" }] },
      "extension": { "count": 0, "items": [] }
    }
  },
  "contents": {
    "community_templates": [
      {
        "template_id": "weekly-dashboard",
        "dewey": "HUB.TMP.DSH.110.201.DSK",
        "tier": "community",
        "subtype": "dashboard",
        "surfaces": ["canvas", "bento"],
        "assets": { "layout": "bafy…" }
      },
      {
        "template_id": "freelance-kanban-view",
        "subtype": "view",
        "surfaces": ["canvas"],
        "assets": { "view": "bafy…" }
      }
    ],
    "object_types": [
      { "library_id": "lib:type:transaction", "name": "Transaction", "properties": ["lib:prop:amount", "lib:prop:status"] }
    ],
    "property_definitions": [
      { "library_id": "lib:prop:amount", "name": "Amount", "format": "number" },
      { "library_id": "lib:prop:status", "name": "Status", "format": "select", "options": [{ "name": "Posted" }] }
    ],
    "seeded_objects": [
      { "type": "note", "title": "Pack readme", "body_cid": "bafy…" }
    ],
    "templates": [
      { "type": "note", "template_id": "daily-log", "body_cid": "bafy…" }
    ]
  },
  "dependencies": [
    {
      "type": "plugin",
      "id": "central-plugin-finance",
      "version": ">=0.1.0",
      "dewey": "PLG.BNK.410.201.DSK",
      "tier": "central-verified",
      "bundled": false
    },
    {
      "type": "skill",
      "id": "skill-reconcile-ledger",
      "version": "0.1.0",
      "dewey": "AGT.SKL.210.201.DSK",
      "tier": "central-verified",
      "bundled": true,
      "cid": "bafy…skill-manifest"
    },
    {
      "type": "tool",
      "id": "tool-ledger-finance",
      "version": "0.1.0",
      "dewey": "APP.LDG.110.201.DSK",
      "tier": "central-verified",
      "bundled": true,
      "cid": "bafy…tool-ledger-wasm-or-metadata"
    },
    {
      "type": "tool",
      "id": "tool-billbot",
      "version": "0.1.0",
      "dewey": "PLG.INV.110.201.DSK",
      "tier": "central-verified",
      "bundled": true,
      "cid": "bafy…"
    },
    {
      "type": "connector",
      "id": "conn-banking-sync",
      "version": "0.1.0",
      "dewey": "PLG.BNK.610.201.DSK",
      "tier": "central-verified",
      "bundled": false,
      "note": "connector logic ships inside central-plugin-finance today"
    }
  ]
}
```

Today’s [`pack-freelance-ops/manifest.json`](../../../packs/pack-freelance-ops/manifest.json) uses legacy top-level **`tools[]`**, **`connectors[]`**, **`views[]`**, **`templates[]`** without **`install_summary`** — map each row to **`dependencies[]`** (`type`: `tool` | `connector` | …) or **`contents`**, and generate summary counts when migrating. `pack-media-library/type-pack.json` maps to **`contents.object_types`** + **`contents.property_definitions`** only.

---

### 1.9 Crate-per-item (marketplace installables)

**Rule (normative):** Every **installable item** that appears as its own listing in the **Marketplace** MUST ship as **exactly one workspace crate** (or one `apps/<name>/` / `packs/pack-<id>/` package tree with its own `Cargo.toml` when the product is an App or Pack). The marketplace (**`EXT.MKT.*`**) **only lists, describes, and installs** artifacts built from that crate; it MUST NOT be the sole home of executable logic, sync bridges, or tool implementations. **Hubs** that host community wikis, shared workspaces, bundled packs, or hub-local apps follow the same rule: each **hub product** or **hub-hosted app** has its own crate; **Community Templates** (§1.8) are **content bundles** (CID manifests), not crates. **Extension** is the catch-all type for anything built on top of the core that is not App, Plugin, Skill, Tool, or Pack — each marketplace-listed **Extension** MUST still be one crate under `extensions/<id>/`. **Skills** are not marketplace-listed (§1.3); **connector-subtype** plugins are **`PLG.*`** on **`EXT.MKT.213`**, not a separate type.

**Binary distribution (proposed):** A **Plugin** that ships **backend binaries** (daemons, talk servers, CLI helpers) alongside its library crate **MUST** declare **`binary_distribution`** in `plugin.toml` **(proposed)** — a manifest section listing **per-platform artifacts** (OS/arch, relative path or content address, optional version pin) installed or unpacked with the plugin card. Example shape only **(proposed, not implemented):** `[[binary_distribution]]` rows with `target = "linux-x86_64"`, `path = "bin/central-talk-server"`. Central Talk (**`PLG.CHT`**, §1.1.1) is the reference case — **Approved by Joshua (Powerline), 2026-12-12**.

**Mapping:** Dewey **layer** codes identify the artifact family; **`EXT.MKT`** tabs are storefront chrome only. The authoritative **Marketplace representation** table (with browse/install/manage behaviour) is §8.1 — this table MUST stay aligned with it.

| Extension type | Dewey layer · module | Crate location convention | `EXT.MKT` tab |
|----------------|----------------------|---------------------------|-------------------|
| **Hub host** | **`HUB.CUS`** | `extensions/hub-<id>/` **(proposed)** | **`EXT.MKT.211`** |
| **Community template** | **`HUB.TMP.*` (proposed)** | CID content bundle (no crate — §1.8) | **`EXT.MKT.211`** (+ **`EXT.MKT.217` (deferred)**) |
| **Layout/dashboard product** | **`HUB.LYT` (proposed)** | Hub manifest + bundled assets **(proposed)** | **`EXT.MKT.211`** / **`EXT.MKT.217` (deferred)** |
| **Community types/properties** | **`HUB.COM` (proposed)** → `lib:*` | Ingest pipeline **(proposed)**; no standalone shopper crate | Publish via **`EXT.MKT.211`**; browse library **`CVS.SCM` (proposed)**. Formerly `HUB.CTM`. |
| **Community workspace** | **`HUB.SWS` (proposed)** | Hub-backed workspace product **(proposed)** | **`EXT.MKT.211`**. Formerly `HUB.WSP`. |
| **Community pack upload** | **`HUB.PCK` (proposed)** → **`PCK`** | Authoring on hub; install tree `packs/pack-<id>/` | Publish **`EXT.MKT.211`**; install **`EXT.MKT.212`**. Formerly `HUB.UPK`. |
| **Community tool upload** | **`HUB.TOL` (proposed)** → **`TOL`** | `extensions/tool-<name>/` after install | Publish **`EXT.MKT.211`** *(hubs-only scope TBD)*; install **`EXT.MKT.214`**. Formerly `HUB.UTL`. |
| **Pack (installed)** | **`PCK.<MMM>`** | `packs/pack-<id>/` (+ optional `crates/installed-surfaces` injector) | **`EXT.MKT.212`** |
| **Plugin** | **`PLG.<MMM>`** (general) | `plugins/<name>/` + `plugin.toml` | **`EXT.MKT.213`** |
| **Plugin (connector subtype)** | **`PLG.BNK`/`GML`/`GCL`/`NFC`/`MED`/`ATP`** (+ **`GIT`/`BYK`/`VCE` proposed**) | `plugins/*` or `extensions/conn-*` | **`EXT.MKT.213`** |
| **Plugin (Central Talk)** | **`PLG.CHT` (proposed)** · companion to **`APP.AGT`** | dedicated plugin crate + **`binary_distribution`** **(proposed)** | **`EXT.MKT.213`** |
| **Tool** | **`TOL.<MMM>`** | `extensions/tool-<name>/` | **`EXT.MKT.214`** (`category = tools` listings; **`MKT.TTL` retired #213**) |
| **Skill** | **`AGT.SKL.*` (proposed)** | `extensions/skill-<name>/` **(proposed)** | **(not in `EXT.MKT`)** — Agents Central **`APP.AGT.*`** |
| **App** | **`APP.<MMM>` (proposed)** | `apps/<name>/` | **`EXT.MKT.215` (proposed)** |
| **Extension** (catch-all) | **OPEN** | `extensions/<id>/` (incl. `hw-*`) | Local / pack dep. until a **`EXT.MKT.*`** listing exists |

**`PLG` module vs crate today** (`docs/taxonomy/v4-modules.yaml` `localPath` — honest audit):

| `PLG` module | `localPath` in registry | In-repo crate / notes |
|--------------|-------------------------|------------------------|
| **ATP** | `extensions/conn-anytype-mcp` | Yes — connector crate |
| **BNK** | `plugins/finance` | Yes — plugin crate (bank sync connector logic inside) |
| **AIX** | `plugins/ai` | Yes — plugin crate |
| **NFC** | `extensions/hw-solana-nfc` | Yes — hardware **Extension** crate |
| **MED** | `extensions/hw-media-automation` | Yes — hardware **Extension** crate |
| **GML** | *(none)* | **Gap** — reserved Gmail module, no crate yet |
| **GCL** | *(none)* | **Gap** — reserved Google Calendar module, no crate yet |
| **GIT** | *(not in `v4-modules.yaml`)* | **Gap** — `extensions/conn-github-projects` exists; module **`PLG.GIT` (proposed)** only |

See also §8.1 and [`dewey-proposed.md`](../../taxonomy/dewey-proposed.md) crate-per-item inbox row (paired with `dewey.md` **0.3.0**).

---

## 2. Ownership tiers (unchanged)

Tiers describe **provenance and distribution** into a vault — not Dewey `PPP`. They are **orthogonal** to extension **type** and to **Community Templates** (§1.8): e.g. a **Tool** can be Community-tier code; a **Pack** is usually First-party but may be Community after review; **Community Templates** are **always content at Community tier** by product default, not because tier constrains what you can build.

| Tier | Meaning | Today in Central |
|------|---------|------------------|
| **First-party** | PoweredUpLabs / Powerline | `tier = "central-verified"`, `central-plugin-*`, `TierProof::FirstPartyBuild`; packs/tools compiled via `installed-surfaces` |
| **Community** | Contributed, reviewed, not first-party | `tier = "community"` or signed `marketplace-verified` (signature path incomplete) |
| **External** | Outside PoweredUpLabs ecosystem | Same manifest fields; host **downgrades** false `central-verified` claims ([`effective_tier`](../../../crates/plugin-sdk/src/manifest.rs)) |
| **Local** | Machine-only; not marketplace/hub distributed | `conn-github-projects` CLI, dev `plugin-hello` feature, unreleased `extensions/*` not in `EXT.MKT.213` |

**Packs vs tiers:** A Pack’s **own** marketplace tier (the card on **`EXT.MKT.212`**) can differ from **dependencies inside** (e.g. First-party `pack-freelance-ops` listing Community-tier hub templates). **Pack signature** proves publisher intent for the **bundle**; each dependency keeps its **`tier`** field for display; **`effective_tier`** still downgrades dishonest `central-verified` claims per dependency at enable time (§1.5.2).

### 2.1 First-party

| | |
|--|--|
| **Naming** | `central-plugin-*`; `pack-*` ids; `tool-*` / `conn-*` in monorepo |
| **Distribution** | Shipped in release builds; toggled under `EXT.MKT.213` / `EXT.MKT.212` |
| **Permissions** | Full trust within `[permissions]`; plugins/connectors on access ledger |
| **Dewey** | Registered `PLG` / `TOL` / `PCK` modules; `PPP` = platform only |

### 2.2 Community

| | |
|--|--|
| **Naming** | Publisher kebab ids; no `central-plugin-` unless actually PoweredUpLabs |
| **Distribution** | `EXT.MKT.213`, `EXT.MKT.212` after review; hubs via `EXT.MKT.211` / `HUB.CUS` |
| **Permissions** | Wasm sandbox `ENG.EXH`; MCP effect classes for the Central agent (#141) |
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
| **Distribution** | `cargo build`, feature flags, operator-run CLIs — **not** `EXT.MKT.*` |
| **Permissions** | Operator responsibility; vault UCAN still applies |
| **Dewey** | Functional codes only; ownership not in `PPP` |

### 2.5 Recording ownership (comparison)

| Mechanism | Verdict |
|-----------|---------|
| `plugin.toml` `tier` + host `TierProof` | **Use now** for plugins (`EXT.MKT.213` badges) |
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
| **Canvas** | Full Zone 4 body: block editor (`CVS.BLK`), query/board/timeline **views** (`CVS.QRY`), or dashboard canvas (`SHL.BNT` when the layout is the main mode) | Zone 4 · e.g. `PLG.TPO.210.201.DSK` (timeline / auto-scheduler mount), `APP.LDG.210.201.DSK` (ledger view), `CVS.BLK.180.203.DSK` (block chrome) | **No** — always inside the shell window's canvas | **Start:** Space selected + user opens view/object. **Stop:** navigate away or close object tab (`SHL.TTL.115.101.DSK`). **Host:** `central-shell` + `ui-bridge` models |
| **Bento** *(surface kind)* | Small card or pill: bento slot on a dashboard, timer chip, status strip | Bento router `SHL.BNT.010.002.DSK`; tool Bentos in **300** slots on `SHL.BNT` or tool module **310** (e.g. `PLG.TPO.310.101.DSK` Active Billable Timer); top-bar pill `PLG.TPO.350.201.DSK` (`SHL.TOP`) | **Yes (goal)** — pin to Space dashboard (`SHL.BNT.240.102.DSK`); detached desk/phone/watch Bentos use a separate **App** host | **Start:** dashboard visible or top bar shown. **Suspend:** shell minimized (Bentos may persist on dashboard layout). **Host:** `central-shell` for in-shell Bentos; detached → **App** |
| **Sidebar** | Inspector rows, edit-type band, tool shortcut links, plugin **panel** data shown in Zone 5 | Zone 5 `SHL.RAL.*` (properties `SHL.RAL.270.001.DSK`, edit-type `SHL.RAL.250.001.DSK`); Zone 2 `SHL.RAL` left side rail (`SHL.RAL.210.005.DSK` installed tool shortcuts); Zone 1 `SHL.DOK` when pinned (`SHL.ENT.120.101.DSK` plugin slots) | **No** for `SHL.RAL` / `SHL.RAL` — fixed chrome width (320px RSB, 200px SPC) | **Start:** toggle Properties (`SHL.RAL.040.301.DSK`) or open edit-type mode. **Stop:** close sidebar / switch mode. **Host:** `central-shell` Slint trees under `ui/rsb/`, `ui/space-sidebar.slint` |
| **Taskbar app** | Standalone OS affordance: dock icon, click opens a **dedicated window** (timer bar, mini ledger) | Dewey index maps **tempo-bar** → `PLG.TPO.150.101.DSK` (taskbar/dock timer); notification/dock badge direction `SHL.DOK.240.101.DSK` *(roadmap)* | **Yes** — separate window/process from main shell frame (`SHL.ENT.010.001.DSK`) | **Start:** user launches from OS dock or shell delegate. **Suspend:** OS background rules. **Stop:** quit window. **Host:** **(proposed)** companion `App` or shell child window — not fully built for Tempo yet |
| **Wear OS** | Glanceable timer/control surface on Android Wear | Platform `AND` (see `PLG.NFC.410.401.AND` for NFC on Android); no Tempo wearable in tree yet | **Yes** — Wear OS app separate from desktop shell | **Start:** watch app open. **Suspend:** wrist-down / ambient. **Stop:** user exit. **Host:** future Wear **App** + sync via vault/`ENG.SYN` **(proposed)** |
| **Phone** | Full mobile Central UI: adaptive chrome, touch layouts | `SHL.ENT.020.001.MOB` (bottom nav); tablet/bentos `SHL.ENT.060.001.MOB` *(roadmap)*; shared logic `ENG.*.COR` | **Yes** — mobile **App** (Slint MOB/Web) not embedded in desktop exe | **Start:** mobile app launch. **Stop:** OS lifecycle. **Host:** mobile `central-shell` build target **(proposed** for tool-specific phone surfaces) |

### 3.2 “Lego bits” — one Tool, many surfaces on hosts

- **One Tool crate** (`extensions/tool-time-engine`) + **`PLG.TPO`** Dewey module for capability (schema, scheduling, MCP).
- **Several surfaces** on **host types**, sharing the `PLG.TPO` id family: **CCC/III/PPP** differ per surface (`210` canvas on `DSK`, `150` taskbar, `410` **(proposed)** on `AND`).
- **Tools** and **Skills** have **no** surface column in §3.5 — only hosts render UI; Skills are agent-facing only.

Ledger: **`tool-ledger-finance`** (**Tool**) + `central-shell` (**Extension**) hosts `APP.LDG.210.201.DSK` / `APP.LDG.310.101.DSK`.

### 3.3 Worked example: Tempo (time engine)

| Layer | Type | What |
|-------|------|------|
| **Engine** | **Tool** | `extensions/tool-time-engine` — `PLG.TPO.110.201.DSK` schema inject, scheduling API, `capability_manifest()` |
| **Canvas** | **Extension** (shell host) | `PLG.TPO.210.201.DSK` timeline mount in Zone 4 — calls Tool |
| **Bento** *(surface)* | **Extension** (shell host) | `PLG.TPO.310.101.DSK` bento; `PLG.TPO.350.201.DSK` top-bar pill — calls Tool |
| **Sidebar** | **Extension** (shell host) | `SHL.RAL.210.005.DSK` tool shortcut — navigates to Tool-backed views |
| **Taskbar** | **App** **(proposed)** | `PLG.TPO.150.101.DSK` tempo-bar — own entry point; uses same **Tool** crate |
| **Wear OS** | **App** **(proposed)** | `PLG.TPO.410.101.AND` — Wear binary; uses same **Tool** crate |

**One line:** Tempo **logic** = **Tool**; in-shell views = **Extension** surfaces over that Tool; dock/Wear = **Apps** in the `PLG.TPO` family.

### 3.3b Worked example: Billbot

| Layer | Type | What |
|-------|------|------|
| **Engine** | **Tool** | `extensions/tool-billbot` — invoice schemas (`PLG.INV.110.201.DSK`), MCP `PLG.INV.510.501.DSK` |
| **Slash embed** | **Extension** (shell host) | `PLG.INV.350.201.DSK` `/invoice` in block editor — UI that invokes the Tool |

Future **`plugins/tempo`** or plugin-wrapped Billbot would shift **some** surfaces to **Plugin** hosts while the engine crate can remain **Tool** type.

### 3.4 **(proposed)** `plugin.toml` surface declarations

Not parsed by `central-plugin-sdk` today (`Contributes` has seam ids only). Intended shape for Tempo once `plugins/tempo` ships:

> **Schema token decision (CNTRL-T-067):** `kind = "bento"` below is the proposed manifest **surface kind** name. Product UI and Dewey docs use **Bento** (`SHL.BNT`). It was renamed from `widget` on 2026-12-30; change it again only with an SDK bump.

```toml
# (proposed) [[surfaces]] on a Plugin or Extension host — invokes tool-time-engine (Tool)

[[surfaces]]
kind = "canvas"
dewey = "PLG.TPO.210.201.DSK"
host = "central-shell"

[[surfaces]]
kind = "bento"
dewey = "PLG.TPO.310.101.DSK"
host = "central-shell"

[[surfaces]]
kind = "bento"
dewey = "PLG.TPO.350.201.DSK"
host = "central-shell"  # top-bar variant

[[surfaces]]
kind = "sidebar"
dewey = "SHL.RAL.210.005.DSK"
host = "central-shell"

[[surfaces]]
kind = "taskbar"
dewey = "PLG.TPO.150.101.DSK"
host = "tempo-bar"  # (proposed) App entry point, not central-shell

[[surfaces]]
kind = "wear-os"
dewey = "PLG.TPO.410.101.AND"  # (proposed)

[[surfaces]]
kind = "phone"
dewey = "PLG.TPO.210.201.MOB"  # (proposed)
```

Plugin panels that render in Zone 5 still map to **sidebar** surfaces (data from `[contributes.panels]`, host draws in `SHL.RAL` modes). Example: Finance bank setup `PLG.BNK.410.201.DSK` → **sidebar/canvas modal**, not a Wear surface.

### 3.5 Surface × extension type × Community Template (7 × 6 + content)

**Skill and Tool columns:** **No** on every row — Tools are invoked, not displayed; Skills teach the agent and do not own shell surfaces. **Community Template** column: **Yes** or **Conditional** on surfaces users can template; hosts still render the layout.

| Surface | App | Plugin | Skill | Tool | Connector | Extension | Pack | **Community Template** |
|---------|-----|--------|-------|------|-----------|-----------|------|------------------------|
| **Canvas** | **Conditional** — shell is Zone 4 host | **Yes** — `AGT.PRF`, plugin panels | **No** | **No** | **No** | **Yes** — hosts `TOL.*.210.*`, `CVS.QRY` over Tools | **Yes** — injected views (`pack-freelance-ops`); rendered by host | **Yes** — dashboard / view / editor layouts (`SHL.BNT`, `CVS.QRY`, `CVS.BLK`) |
| **Bento** *(surface)* | **Conditional** — standalone App chrome | **Yes** — Agents Central / bento when plugin hosts | **No** | **No** | **No** | **Yes** — `TOL.*.310/350` Bentos over Tools | **Conditional** — via referenced Tools + host | **Yes** — bento card layouts (`SHL.BNT.240.102`) |
| **Sidebar** | **No** | **Yes** — `SHL.RAL`, settings | **No** | **No** | **Conditional** — status via Plugin (`PLG.BNK.510.*`) | **Yes** — shortcuts, inspector | **No** | **Conditional** — inspector/layout presets where host allows |
| **Taskbar** | **Yes** — Tempo dock **App** `PLG.TPO.150` | **No** | **No** | **No** | **No** | **No** — in-shell pill is **bento**, not taskbar | **No** | **No** |
| **Wear OS** | **Yes** — Wear **App** **(proposed)** | **No** | **No** | **No** | **No** | **No** | **No** | **Conditional** **(proposed)** — glance layouts if Wear host supports apply |
| **Phone** | **Yes** — MOB **App** | **Conditional** | **No** | **No** | **No** | **Conditional** — shell-hosted MOB UI | **No** | **Conditional** **(proposed)** — MOB canvas/bento templates |

### 3.6 Which surface should I pick?

| User job | Surface |
|----------|---------|
| Edit objects, boards, timelines, dashboards as the main focus | **Canvas** (`CVS.*`, `TOL.*.210.*`) |
| At-a-glance status on a Space dashboard or top bar | **Bento** surface (`SHL.BNT` / `TOL.*.310.*`, `SHL.TOP` / `350`) |
| Properties, type editing, tool shortcuts in chrome | **Sidebar** (`SHL.RAL`) |
| Always-visible timer/ledger outside the main window | **Taskbar app** (`PLG.TPO.150.*` pattern) |
| Wrist glance, NFC-adjacent flows | **Wear OS** (`*.AND`) |
| Pocket-sized full UI | **Phone** (`*.MOB` + `SHL.ENT.020.001.MOB`) |

Pick the **extension type** with §4 first, **tier** (§2), then **surfaces** (§3.6). Register every surface id in tests (`plg_tpo_*`) without duplicating Dewey modules.

---

## 4. Developer decision tree (type)

### 4.1 Flowchart

```mermaid
flowchart TD
  start([New Central deliverable]) --> q0{Signed Pack container —<br/>ships deps as one unit?}
  q0 -->|Yes| pack[Pack]
  q0 -->|No| q0t{Standalone content-only<br/>Community Template?}
  q0t -->|Yes| tmpl[Community Template]
  q0t -->|No| q1{Own UI and lifecycle —<br/>boots independently?}
  q1 -->|Yes| app[App]
  q1 -->|No| q2{Extends a host through<br/>defined API plugin.toml / seams?}
  q2 -->|Yes| plug[Plugin]
  q2 -->|No| q2s{Teaches an AI agent when/how<br/>to perform tasks?}
  q2s -->|Yes| skill[Skill]
  q2s -->|No| q3{Functional capability invoked<br/>by others — no direct UI?}
  q3 -->|Yes| tool[Tool]
  q3 -->|No| q4{Bridges external service<br/>auth + sync?}
  q4 -->|Yes| plug
  q4 -->|No| q5{Installable template bundle<br/>for a Space — code path?}
  q5 -->|Yes| pack
  q5 -->|No| ext[Extension — catch-all]
  app --> next[Ownership tier §2<br/>then surfaces §3]
  plug --> next
  skill --> next
  tool --> next
  pack --> next
  tmpl --> next
  ext --> next
```

### 4.2 Numbered steps

1. **Signed Pack container** that installs **as one unit** on **`EXT.MKT.212`** and declares **`dependencies[]`** (Apps, Plugins, Skills, Tools, Connectors, Extensions) and/or **`contents`** (Community Templates, library types/properties, seeded objects, object templates)? → **Pack** (§1.5 — **only** type that may contain other extension types).  
   - **1b.** Single **content-only** portable template (§1.8.2 five ops), **no** bundled extension dependencies — hub upload? → **Community Template**; tier **Community** by default; **`HUB.TMP.*` (proposed)**. *Tie-break:* needs Tools/Plugins/Skills/schema/seed data ⇒ **Pack**, not hub template.
2. **Own UI + lifecycle, boots independently?** → **App** (`APP.*` **(proposed)** — `central-shell`, **Agents App** [#369](https://github.com/PoweredUpLabs/Central/issues/369), `server-node`, `central-github-kanban`, Tempo taskbar/Wear/phone **`APP.TIM.*`**).
3. **Extends a host API, no own entry point?** → **Plugin** (`central-plugin-finance`, `conn-anytype-mcp` on **`EXT.MKT.213`**). *External auth + sync* ⇒ **Plugin (connector subtype)** §1.2.1. *Agents Central:* product is **`APP.AGT`** (§1.1.1); today’s **`plugins/ai`** / **`AGT.RUN`** is transitional **Plugin**, not connector-subtype.
4. **Packaged playbook that teaches the Central agent *when/how* to combine Tools and Plugins for a task** (instructions, bindings, schemas, guardrails)? → **Skill** (`AGT.SKL.*` **(proposed)**). *Tie-break vs **Tool**:* performs vault work or exposes MCP handlers ⇒ **Tool**, not Skill. *Tie-break vs **Plugin**:* adds shell seams or is the AI **host** (`central-plugin-ai`) ⇒ **Plugin** until **Agents App** ([#369](https://github.com/PoweredUpLabs/Central/issues/369)); Skill catalogue in **Agents Central** only.
5. **Capability invoked by others, no user-facing UI?** → **Tool** (`extensions/tool-*`, `TOL.*`).
6. **Rust/JSON pack injector** (`install_type_pack`, CRM/JRN) without a full dependency manifest? → still **Pack** when distributed as a marketplace bundle; prefer explicit **`dependencies[]`** in new manifests.
7. **Otherwise → Extension** (catch-all — UI hosts, Wasm glue; **not** connector-subtype plugins).
8. Then **ownership tier** (§2) and **surface(s)** (§3.6), and **library reuse** (§9) for any new type/property names in packs or templates. **Tools** and **Skills** never own surfaces; hosts call Tools. **Community Templates** declare `surfaces` + `subtype` in the portable manifest (§1.8.2); `compatibility.required_types[]` uses canonical **`lib:type:*`** ids.

---

## 5. Type × ownership matrix (6 × 4 + Community Template)

|  | **Local** | **External** | **Community** | **First-party** | **Contained in Pack?** |
|--|-----------|--------------|---------------|-----------------|-------------------------|
| **App** | Dev `cargo run -p central-shell`; `central-github-kanban` | — | — | `central-shell`, `server-node` | **Yes** — `dependencies[]` **(proposed)** |
| **Plugin** | `--features plugin-hello` | Signed Wasm `EXT.MKT.213` **(proposed)** | `tier = community` | `central-plugin-ai`, `central-plugin-finance` | **Yes** — e.g. `central-plugin-finance` in budgeting pack |
| **Skill** | Dev skill manifest in workspace **(proposed)** | Third-party `AGT.SKL` **(proposed)** | Community skill after review **(proposed)** | — *(catalogue in **Agents Central** #369; not in the marketplace)* | **Yes** — `dependencies[]` `type: "skill"` **(proposed)** |
| **Tool** | Unpublished `tool-*` in workspace | Third-party `tool-*` **(proposed)** | Community `TOL` crate | `tool-time-engine`, `tool-ledger-finance`, … | **Yes** — `pack-freelance-ops` `tools[]` precursor |
| *(Plugin connector subtype)* | *(rows above)* | Third-party `conn-*` / plugin cards | Community sync | `PLG.BNK`, `PLG.ATP`, `AGT.BYK` *(proposed)*, … | **Yes** — manifest `connectors[]` / `dependencies[]` `type: "connector"` |
| **Pack** | `install_type_pack` in tests | External signed pack | Community pack on `EXT.MKT.212` | `pack-freelance-ops` | **N/A** — only **Pack** nests types; **Pack tier ≠ dependency tiers** (§1.5.2) |
| **Extension** | `hw-*`, dev UI glue | Hub Wasm **(proposed)** | Community Extension | Shell mounts over Tools | **Yes** — e.g. shell glue referenced **(proposed)** |
| **Community Template** | Side-load import **(proposed)** | Signed standalone **(proposed)** | Hub / `EXT.MKT.211` default | — | **Yes** — `contents.community_templates[]` |

**Pack containment:** **Only Pack** may list other types in **`dependencies[]`**. Every **non-core** extension type row above is **bundlable** into a Pack (§1.5 bundlable rule). **Pack** card tier can differ from bundled item tiers (§1.5.2).

---

## 6. Comparison table (six types + Community Template)

| | App | Plugin *(incl. connector subtype §1.2.1)* | Skill | Tool | Pack | Extension | **Community Template** |
|---|-----|--------|-------|------|------|-----------|------------------------|
| User interacts directly | **Yes** | Via host UI | **No** (agent invokes) | **No** | Via host after install | Via hosted surfaces | Via host after apply |
| Independent boot | **Yes** | **No** | **No** | **No** | **No** | **No** | **No** |
| Owns UI surfaces | **Yes** | Via host | **No** | **No** | **No** (hosts render) | **Yes** (typical host) | **No** (supplies layout **content**) |
| Contains other extension types | **No** | **No** | **No** | **No** | **Yes** (only type) | **No** | **No** |
| Bundlable into a Pack | **Yes** | **Yes** | **Yes** | **Yes** | — | **Yes** | **Yes** (as `contents`, not `dependencies`) |
| `plugin.toml` | No | **Yes** | No | No | No | No | No |
| Dewey home | **`APP.*` (proposed, #370)**; today `SHL.*` / `ENG.SRV` *(migration flagged)* | `PLG.*` (+ connector subtype modules); agent UI → **`APP.AGT.*`** #369 | **`AGT.SKL.*` (proposed)** | **`TOL.*`** | **`PCK.*`** | `CVS.*`, `SHL.*`, … | **`HUB.TMP.*` (proposed)** |
| Portable lifecycle (§1.8.2) | — | — | — | — | Via pack `cid` / `EXT.MKT.212` | — | **Upload / export / import / download / install** (hub path **proposed**) |
| Example | **Agents Central** **`APP.AGT.*`** (today `plugins/ai` / `AGT.RUN` transitional) | `conn-anytype-mcp` **`PLG.ATP`**; finance **`PLG.BNK`** | `skill-reconcile-ledger` **`AGT.SKL.*`** | `tool-time-engine` | `pack-freelance-ops` | Shell timeline UI over Tempo | Community dashboard on `SHL.BNT` |

---

## 7. Repository inventory

| Path | Type | Why this type | Tier | Dewey |
|------|------|---------------|------|-------|
| `apps/central-shell` | **App** (binary) + hosts **Extension** surfaces for Tools | User-launched shell; Zone 4/`SHL` UI calls `TOL.*` crates | First-party | `SHL.*`, `CVS.*` — **`APP.HST.*` migration flagged** (#370) |
| **Agents Central** ([#369](https://github.com/PoweredUpLabs/Central/issues/369)) | **App** **(proposed)** | Central agent app; connectors **`AGT.BYK`/`VCE`**; Central Talk plugin **`PLG.CHT`**; Skills **`AGT.SKL`** | First-party **(proposed)** | **`APP.AGT.*`**; transitional **`AGT.RUN`** until MAJOR migration |
| `apps/server-node` | App | Headless container/NAS entry point | First-party | `ENG.SRV` — **`APP.SRV.*` migration flagged** |
| `extensions/conn-github-projects` (`central-github-kanban`) | **App** (bin) + **Connector** (lib) | CLI **boots alone** → App; sync library → Connector | Local / FP | `PLG.GIT` *(proposed)* |
| `plugins/ai` | **App** target / **Plugin** today | Transitional **`AGT.RUN`** host; migrates to **`APP.AGT`** (MAJOR); **not** connector subtype | First-party | `AGT.RUN`, `AGT.*` → **`APP.AGT.*`** |
| `plugins/finance` | Plugin | Marketplace card + seams; bank sync is connector *code inside* | First-party | `PLG.BNK` |
| `plugins/hello` | Plugin | SDK seam sample | First-party | — |
| `extensions/tool-ledger-finance` | **Tool** | Capability only; views on shell **Extension** | First-party | `APP.LDG` |
| `extensions/tool-billbot` | **Tool** | `/invoice` embed = **Extension** surface (`PLG.INV.350`) | First-party | `PLG.INV` |
| `extensions/tool-time-engine` | **Tool** | Engine; canvas/bento = shell **Extension**; dock/Wear = **Apps** | First-party | `PLG.TPO` |
| `extensions/tool-community-engine` | **Tool** | Voting capability (“community” = product name) | First-party | `TOL.POL` |
| `extensions/conn-anytype-mcp` | Plugin (connector subtype) | MCP bridge card on `EXT.MKT.213` | First-party | `PLG.ATP` |
| *(not in monorepo yet)* | **Skill** | Agent playbook; pack `dependencies[]`; Agents Central only | Community / External **(proposed)** | **`AGT.SKL.*` (proposed)** |
| *(not in monorepo yet)* | **Community Template** | Surface layout/content; hub upload | Community | `HUB.TMP.*` **(proposed)** |
| `extensions/hw-media-automation` | Plugin (connector subtype) | Media automation IPC | First-party | `PLG.MED` |
| `extensions/hw-solana-nfc` | Plugin (connector subtype) | NFC hardware bridge | First-party | `PLG.NFC` |
| `packs/pack-media-library` | Pack | JSON type-pack only | First-party | *(no dedicated `PCK` module)* |
| `packs/pack-freelance-ops` | Pack | Container: **`tool-ledger-finance`**, **`tool-billbot`**, bank connector, types/views (`dependencies[]` precursor) | First-party | Manifest + `type-pack.json` |
| `installed-surfaces` CRM/JRN | Pack | Rust injectors into Space | First-party | `PCK.CRM`, `PCK.JRN` |

---

## 8. Marketplace and hubs

**`EXT.MKT`** (Extensions: marketplace) is the **universal discovery and install surface** for Marketplace **extensions** (umbrella §0). **Skills are not in the marketplace.** Runtime stays on source layers — §1.9 **crate-per-item** rule.

**Strict tab scoping (Joshua, 2026-12-12):** five type tabs — **`EXT.MKT.211`**, **`EXT.MKT.212`**, **`EXT.MKT.217`** *(deferred)*, **`EXT.MKT.213`**, **`EXT.MKT.214`** — each **single-kind**; **`EXT.MKT`** is frame/search only. Remaining violations → [`dewey-proposed.md`](../../taxonomy/dewey-proposed.md) § Strict tab scoping audit.

**Adopted storefront modules:** `EXT.MKT`, **`EXT.MKT.211`**, **`EXT.MKT.212`**, **`EXT.MKT.217`** *(deferred)*, **`EXT.MKT.213`**, **`EXT.MKT.214`**. **`MKT.TTL` retired #213** → **`EXT.MKT.214` reinstated** (Joshua 2026-12-12). **`MKT.CNP`** / **`MKT.EXT`** withdrawn; since 8.0.0 `EXT` is the layer. Tabs: `.211` Hubs, `.212` Packs, `.213` Plugins, `.214` Tools, `.217` Templates.

### 8.1 Marketplace representation

One row per **extension type** the storefront must surface. *Powerline decisions* on proposed tab codes are noted in [`dewey-proposed.md`](../../taxonomy/dewey-proposed.md).

| Extension type | Source layer · crate | `EXT.MKT` tab | Browse / install / manage |
|----------------|---------------------|---------------------|---------------------------|
| **Hub host** | `HUB` · `extensions/hub-<id>/` **(proposed)** | **`EXT.MKT.211`** | Browse/join hubs (`EXT.MKT.211.201.DSK`); manage membership in Space settings **(proposed)** |
| **Community template** | `HUB.TMP` · CID manifest (no crate) | **`EXT.MKT.211`**; **`EXT.MKT.212`** when in pack; **`EXT.MKT.217` deferred** | Upload on hub; download/install per §1.8.2 |
| **Layout/dashboard product** | `HUB.LYT` **(proposed)** · hub product manifest | **`EXT.MKT.211`** / **`EXT.MKT.212`**; **`EXT.MKT.217` deferred** | Browse product cards; distinct from atomic **`HUB.TMP`** |
| **Community types/properties** | `HUB.COM` **(proposed)** · ingest → `lib:*` | **`EXT.MKT.211`** publish; library **`CVS.SCM` (proposed)** browse | Publish normalizes to Unified Library (§9.7); install = enable types in Space from library. Formerly `HUB.CTM`. |
| **Community workspace** | `HUB.SWS` **(proposed)** | **`EXT.MKT.211`** | Join shared workspace product; manage sync membership **(proposed)**. Formerly `HUB.WSP`. |
| **Community pack upload** | `HUB.PCK` **(proposed)** → install **`PCK`** | Publish **`EXT.MKT.211`**; install **`EXT.MKT.212`** | Upload on hub; user installs signed pack on Packs tab; runtime **`PCK.*`**. Formerly `HUB.UPK`. |
| **Pack (installed)** | `PCK` · `packs/pack-<id>/` | **`EXT.MKT.212`** | Preview **`install_summary`**; atomic install `EXT.MKT.212.201.DSK` / quick-add `EXT.MKT.212.202.DSK`; remove from Space **(proposed)** |
| **Plugin** | `PLG` · `plugins/<name>/` | **`EXT.MKT.213`** | Category chips; install/toggle `EXT.MKT.213.201.DSK` |
| **Plugin (connector subtype)** | `PLG` · six modules + proposed GIT/BYK/VCE | **`EXT.MKT.213`** | Not a separate extension type; lists with other plugins |
| **Plugin (Central Talk)** | **`PLG.CHT` (proposed)** · GUI + server binaries | **`EXT.MKT.213`** Plugins tab | **`binary_distribution`** **(proposed)** §1.9 |
| **Tool** | `TOL` · `extensions/tool-<name>/` | **`EXT.MKT.214`** | `category = tools` registry rows; install `EXT.MKT.214.201.DSK` |
| **Community tool upload** | `HUB.TOL` **(proposed)** → **`TOL`** | Publish **`EXT.MKT.211`**; install **`EXT.MKT.214`** | Hub publish → **`TOL`** runtime. Formerly `HUB.UTL`. |
| **App** | `APP` · `apps/<name>/` | **`EXT.MKT.215` (proposed)** | e.g. **Agents Central** `APP.AGT` — not `MKT` for Skills |
| **Skill** | **`AGT.SKL`** · `extensions/skill-*` **(proposed)** | **(not in `EXT.MKT`)** | **Agents Central** (`APP.AGT`); `AGT.SKL.210.201.DSK` **(proposed)** |
| **Extension** (catch-all) | OPEN · `extensions/<id>/` | Local / **`EXT.MKT.*`** when listed | Catch-all **type**; not the Marketplace umbrella term |

Listings with no `MKT` row stay **local tier** until wired into a tab, pack `dependencies[]`, or hub publish path. **Curated multi-artifact** community sets may ship as **Packs** on **`EXT.MKT.212`** instead of loose hub uploads.

### 8.2 Marketplace & PLG decisions — Approved by Joshua (Powerline), 2026-12-12

Full text in [`dewey-proposed.md`](../../taxonomy/dewey-proposed.md) § Marketplace tab decisions and § Central AI → Agent CC.

1. **Connectors storefront filter withdrawn** — no Connectors chip; **`MKT.CNP` withdrawn**; connector-subtype **`PLG.*`** lists on **`EXT.MKT.213`** with other plugins.
2. **Unified Marketplace** — no **`MKT.EXT`**; **`EXT.MKT.213`** plugins tab adopted alongside **`EXT.MKT.211`**, **`EXT.MKT.212`**, deferred **`EXT.MKT.217`**.
3. **`EXT.MKT.217` deferred** — **templates-only** tab (*formerly `MKT.HCT`*).
4. **Strict tab scoping** — five single-type tabs incl. **`EXT.MKT.214`**; Tools chip removed from **`EXT.MKT.213`** (Joshua 2026-12-12).
5. **Skills agent-only** — **`AGT.SKL`**, Agents Central (`APP.AGT`), not the marketplace.
6. **`AGT.RUN` → `APP.AGT`** — Agents Central is an **App**, not connector-subtype; **`AGT.RUN.*` codes unchanged** until **MAJOR** migration PR.

---

## 9. Unified Object Type and Property Library

### 9.1 Purpose

The **Unified Object Type and Property Library** is the exhaustive catalogue of object types and properties Central (and the ecosystem) can name — as complete as we can make it over time. It is the **single source** developers, users, pack authors, and Community Template publishers **pull from** when defining schema or declaring dependencies.

It extends the Types & Properties catalog tables ([`docs/types-and-properties/types.md`](../../types-and-properties/types.md), [`properties.md`](../../types-and-properties/properties.md)) and the runtime enums in [`crates/db-core/src/types.rs`](../../../crates/db-core/src/types.rs) (`ObjectType`, `PropertyFormat`), but is meant to grow **beyond** what ships in any one Space.

**Follow-up:** Populating the full library is **out of scope** for CNTRL-T-039; this section defines the model and seed examples only.

### 9.2 Not in the base install

The **full** library does **not** ship with the base app install. Alpha Spaces still get the **seed library** via `install_central_seed_library` (`ENG.VLT.250.203.COR`, [`crates/db-core/src/catalog.rs`](../../../crates/db-core/src/catalog.rs)) — the built-in types listed in `types.md` — but that is a **subset**, not the unified catalogue.

| Delivery | Status | Consumption |
|----------|--------|-------------|
| **Human reference** | [`types.md`](../../types-and-properties/types.md) / [`properties.md`](../../types-and-properties/properties.md) today | Docs + PR review |
| **Browsable in-app catalogue** | **(proposed)** Marketplace or Types panel (`CVS.SCM`) “Library” tab | Pick types/properties when editing a Space; “did you mean” on create |
| **Machine-readable registry** | **(proposed)** `packs/unified-library/registry.json` (or dedicated repo) versioned beside packs | SDK, `install_type_pack`, pack linter, Community Template `compatibility` resolver |
| **Pack / template manifests** | **(proposed)** `library_id` on `contents.object_types` / `property_definitions` and `required_types[]` | Install-time alias + format checks (§9.4) |

### 9.3 Why it exists

Without a shared catalogue, **near-duplicate** types and properties appear when users, packs, or hubs use slightly different names for the same concept — e.g. **Person** vs **Contact** vs **Contacts**, or **Due date** vs `due_date` vs **deadline**. Those duplicates fragment views, packs, and templates. The library gives one **canonical** entry per concept and maps synonyms to it.

### 9.4 Reuse rule

| Actor | Rule |
|-------|------|
| **Users** | Before creating a custom type or property in the UI, **search the library** (proposed in-app browse). Prefer an existing canonical entry. |
| **Developers** | New built-ins go through `types.md` / `properties.md` and `ObjectType` only when the core app needs them (existing Types & Properties catalog rules). |
| **Pack authors** | `contents.object_types` / `property_definitions` MUST list **`library_id`** when the concept exists in the library; display `name` is optional UI text. |
| **Community Template authors** | `compatibility.required_types[]` MUST use **`lib:type:<key>`** canonical ids, not free-text labels. |

**Today’s partial behaviour:** `install_type_pack` already **reuses** types when `slug(name)` or case-insensitive singular name matches (`type_pack.rs`), and **skips** properties when the same key exists with a **different** `PropertyFormat` (`skipped_properties`). The unified library makes those rules explicit and alias-aware **(proposed)**.

### 9.5 Canonical registry and aliases **(proposed model)**

**Canonical id format** (stable wire key, not a Dewey ID):

- Types: `lib:type:<key>` where `<key>` is `snake_case` (same normalization as `type_pack::slug`: lowercase, non-alphanumerics → `_`).
- Properties: `lib:prop:<key>` with the same rules.

**Dewey relationship:** Registered definition codes stay on the Types & Properties catalog rows only — e.g. `ENG.VLT.310.109.COR` (**Profile**), `ENG.VLT.320.222.COR` (**Due date**). A library entry **references** at most one such code when the row exists; do **not** invent new `ENG.VLT.*` codes in this guide. UI/feature Dewey (`CVS.SCM.*`, `PCK.*`) is unrelated to `lib:*` ids.

| Mechanism | Definition |
|-----------|------------|
| **Aliases / synonyms** | Extra strings on a library entry (`contacts`, `contact`, `human`, `person` → `lib:type:profile`). |
| **Normalisation** | Compare after trim, lower-case, plural stripping **(proposed)**, separator fold (`due-date` → `due_date`). |
| **Near-match detection** | At **user create-type** and at **pack/template install** **(proposed)** UI: Levenshtein / token overlap against aliases; show **“Did you mean `lib:type:profile`?”** |
| **On clash** | **(proposed)** resolver picks one of: **map** (install uses canonical id), **merge** (user confirms combining), **namespace** (keep separate only when publisher sets explicit `namespace:` prefix and library has no match — last resort). |
| **Format compatibility** | Same canonical property, different `PropertyFormat` → **block** install (today: `skipped_properties` in `TypePackInstall`); user must rename or fix the pack. |
| **New entries** | Propose row in `types.md` / `properties.md` + **(proposed)** `registry.json` PR; Powerline / Types & Properties catalog review (existing AGENTS rules). |
| **Versioning** | Registry `version` semver; entries may set `deprecated: true` and `replaced_by: "lib:type:…"`; packs declare `min_library_version` **(proposed)**. |

### 9.6 Seed examples (illustrative only)

Real types/properties from this repo — **not** the full library.

| Canonical id | Display name | Aliases (examples) | Dewey (registered) | In code / install today |
|--------------|--------------|-------------------|--------------------|-------------------------|
| `lib:type:note` | Note | `page`, `document` (informal) | `ENG.VLT.310.107.COR` | `ObjectType::Note`; seed library |
| `lib:type:task` | Task | `todo`, `action item` **(proposed)** | `ENG.VLT.310.113.COR` | `ObjectType::Task`; seed library |
| `lib:type:profile` | Profile | `person`, `contact`, `contacts`, `human` | `ENG.VLT.310.109.COR` | `ObjectType::Profile` (`types.md` Anytype equiv. `contact`) |
| `lib:type:transaction` | Transaction | `txn`, `ledger entry` **(proposed)** | `ENG.VLT.310.561.FIN` | `ObjectType::Transaction`; `pack-freelance-ops/type-pack.json` |
| `lib:prop:due_date` | Due date | `dueDate`, `deadline`, `due` **(proposed)** | `ENG.VLT.320.222.COR` | Task property; `PropertyFormat::Date` |
| `lib:prop:status` | Status | `stage`, `state` **(proposed)** | `ENG.VLT.320.270.COR` | Task **Select**; board columns |

**System types** (`system/template`, `system/type`, `system/property`, …) stay **locked** tier (`schema_tier.rs`, `types.md`); the library lists them for reference but packs cannot redefine them.

### 9.7 Community hub contributions **(proposed intake)**

All **`HUB`**-scoped community artifacts — templates (`HUB.TMP`), layout products (`HUB.LYT`), uploaded packs (`HUB.PCK`), contributed tools (`HUB.TOL`), and schema uploads (`HUB.COM`) — **MUST** normalize object types and properties into the **Unified Library** (`lib:type:*`, `lib:prop:*`) on publish or on first install into a vault, whichever path lands first in product. Hub browse (**`EXT.MKT.211`**) is discovery; **canonical ids** live in the library registry (§9.5), not in free-text hub copy. **`PCK` / `EXT.MKT.212`** remain the **installed pack runtime** after a pack graduates from hub upload to signed install.

---

## 10. Related reading

- [`docs/developers/README.md`](../README.md) §7  
- [`crates/plugin-sdk/README.md`](../../../crates/plugin-sdk/README.md)  
- [`docs/rules/agent-mandate.md`](../../rules/agent-mandate.md)  
- [`docs/taxonomy/v4-modules.yaml`](../../taxonomy/v4-modules.yaml)  
- Content catalog (canonical definitions today): [`docs/types-and-properties/types.md`](../../types-and-properties/types.md), [`properties.md`](../../types-and-properties/properties.md)  
- Pack install reuse/skips: [`crates/installed-surfaces/src/type_pack.rs`](../../../crates/installed-surfaces/src/type_pack.rs)