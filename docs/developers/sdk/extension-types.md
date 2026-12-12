# Central extension types and ownership tiers

> **Work item:** `CNTRL-T-039` (#366)  
> **Audience:** Anyone extending Central — the Slint shell (`apps/central-shell`), a vault partition (**Space**), or the Extension Library.

Central is one **shell**, one **vault**, and many **Spaces**. Everything inside the vault is an **object** with a **type** and **properties**; **views** project objects on Zone 4; **packs**, **plugins**, **connectors**, and **tools** install into a Space through the marketplace (`MKT.*`) or the compile-time surface catalog (`crates/installed-surfaces`).

This guide names **five extension types** (what you are building) and **four ownership tiers** (who ships it and how it reaches a vault). The dimensions are **orthogonal**: a **connector** can be local-only or community-published; a **pack** can be first-party while the **plugins** it references stay optional.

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

| Type | Role in Central | Usual location | Dewey layer |
|------|-----------------|----------------|-------------|
| **App** | Own binary or container; not loaded as a plugin guest | `apps/*` | `SHL.*` (UI), `ENG.SRV` (headless) |
| **Plugin** | `central-plugin-sdk` + `plugin.toml`; host draws UI on seams | `plugins/*` | `PLG.*`, `AGT.*` (AI) |
| **Connector** | Auth + sync into vault objects; no Zone 4 product UI | `extensions/conn-*` | `PLG.*` ingestion (e.g. `PLG.ATP`, `PLG.BNK`) |
| **Extension** | Smallest hook in shell/editor/chrome; may share a `tool-*` crate | inside `extensions/*` | `TOL.*.350.*`, `SHL.*` mounts |
| **Pack** | Installable bundle — types, properties, templates, views; may *reference* tools/plugins | `packs/*` + `installed-surfaces` | `PCK.*` |

**Note on `tool-*` crates:** Central also has full **in-app tools** (`TOL.LDG`, `TOL.BIL`, `TOL.TIM`, …) that mount ledger views, bento widgets, and MCP tools in Zone 4. They are **heavier** than the **Extension** type here. A `tool-ledger-finance` crate is a **tool surface**, not a lightweight Extension; see §6.

### 1.1 App

**What it is**

A **standalone Central-facing application**: its own process or container, its own lifecycle, and permissions outside the plugin sandbox. Today that is the **desktop shell** (`apps/central-shell`) and the **NAS/ Docker node** (`apps/server-node`). Users launch it directly; it opens the vault and hosts every plugin seam.

**What it is NOT**

- Not a `plugins/*` guest compiled into the shell (`TierProof::FirstPartyBuild`).
- Not a **Pack** — packs inject schema into a Space; they do not replace the shell.
- Not an in-Space **tool** canvas (`TOL.*` views inside Zone 4).

**When to use it instead of the other four**

- You need a **separate deployable** (headless sync node, future mobile shell) that still speaks Central’s vault/sync contracts.
- The UX cannot fit plugin seams (panels, Ctrl+K commands, settings pages) owned by `central-shell`.

**Crate / package ownership**

- One crate under `apps/<name>/`.
- Depends on workspace `crates/*`; never on another `apps/*` crate.
- All `plugins/` and `extensions/` targets assume the shell is running.

**Dewey map**

| Binary | Layer · module |
|--------|----------------|
| `central-shell` | `SHL.HST` (frame, tokens), `SHL.CHN` / `SHL.SPC` / `SHL.TOP` / `SHL.RSB`, Zone 4 `CVS.*` |
| `server-node` | `ENG.SRV` |

**(proposed)** `SHL.APP` — module for additional UI apps that are not the core four-zone shell (needs owner + Figma approval).

---

### 1.2 Plugin

**What it is**

Rust code that runs **inside the shell process** (native feature or Wasm via `ENG.XRT`), declared by **`plugin.toml`** and the [`Plugin`](../../../crates/plugin-sdk/src/lib.rs) trait. The plugin returns plain structs for **panels**, **commands**, **top bar / status / channel pins**, **settings pages**, and **MCP tools**; Slint in `central-shell` (or the AI plugin’s bundled UI for Agent screens) paints them with `CentralTokens`.

Examples: **Pepper** and Agent Hub (`plugins/ai`, `central-plugin-ai`, `PLG.AIX`), **Finance** bank setup (`plugins/finance`, `PLG.BNK`), **Hello** seam demo (`plugins/hello`).

**What it is NOT**

- Not a **Pack** — plugins execute every turn; packs mainly inject schema and catalog metadata.
- Not a **connector-only** crate without a manifest (SimpleFIN sync lives *inside* `central-plugin-finance`, not as `extensions/conn-simplefin`).
- Not a separate **App** — even `plugins/ai` Slint under `plugins/ai/ui/agt/` is still seam-driven UI for the host.

**When to use it instead of the other four**

- You need Extension Library install/uninstall (`MKT.TPL.210.201.DSK`), `[permissions]` on types and `network` domains, or MCP exposure to Pepper.
- Setup flows belong in a **panel** modal (`CVS.PNL.030.001`) — see Finance `bank.connect` panels.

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

### 1.4 Extension (lightweight add-on)

**What it is**

The **smallest** change to Central behaviour or chrome inside an existing Space — a **`/invoice` slash embed** (`TOL.BIL.350.201.DSK` in `tool-billbot`), a **timer pill** on `SHL.TOP` (`TOL.TIM.350.201.DSK`), or a thin Wasm guest via `ExtRuntime::install_a_la_carte_wasm`. May live as a module inside a `tool-*` crate rather than its own Cargo package.

**What it is NOT**

- Not a full **`TOL.*` tool** with schema injection, bento cards, and dedicated views (`tool-ledger-finance` is **tool-scale**, §6).
- Not a **Plugin** with its own Extension Library card and multi-seam `plugin.toml` unless it grows into one.
- Not a **Pack** — no bundled type-pack JSON.

**When to use it instead of the other four**

- One or two touch points in the block editor or top bar are enough.
- You are experimenting before promoting to `tool-*` or `plugins/*`.

**Crate ownership rules**

- Submodule of `extensions/tool-*` or optional Wasm blob; no separate marketplace card required.
- Still obeys vault queries and UCAN when touching objects.

**Dewey map**

Hooks reuse the parent tool or shell module: `TOL.BIL.350.201.DSK`, `TOL.TIM.350.201.DSK`. Cosmetic-only changes may eventually use `SHL.HST` token overrides.

**(proposed)** `SHL.HST.130.*` — shell appearance extensions if we outgrow `design-tokens.slint` alone.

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

## 3. Type × ownership matrix (5 × 4)

|  | **Local** | **External** | **Community** | **First-party** |
|--|-----------|--------------|---------------|-----------------|
| **App** | `cargo run -p central-shell` on a dev vault | — | — | `central-shell` + `server-node` shipped releases |
| **Plugin** | `--features plugin-hello` dev-only | Future: signed third-party Wasm in Extension Library | Future: `tier = "community"` after review | `central-plugin-ai`, `central-plugin-finance` |
| **Connector** | `central-github-kanban` CLI (`conn-github-projects`) | Future: external bank bridge listing | Future: community `conn-*` on marketplace | `conn-anytype-mcp`; `PLG.BNK` inside Finance plugin |
| **Extension** | Feature-gated slash/pill in monorepo | Future: sideload Wasm shim | Hub-delivered micro-tweak | `tool-billbot` `/invoice` embed (`TOL.BIL.350.201.DSK`) |
| **Pack** | `install_type_pack` in tests / local vault only | Future: external signed `.pack` CID | Future: community pack on `MKT.TPK` | `pack-media-library`, CRM/JRN injectors, freelance ops JSON |

---

## 4. Which type should I pick?

1. **New top-level binary or Docker node for Central?** → **App** (`apps/`).
2. **Extension Library plugin, settings, MCP, bank/agent setup modals?** → **Plugin** (`plugins/` + `plugin.toml` + `central-plugin-sdk`).
3. **Talk to Gmail, banks, GitHub APIs and write objects?** → **Connector** (`extensions/conn-*` or submodule inside a plugin).
4. **One editor slash, one top-bar pill, tiny Wasm?** → **Extension** (inside existing `tool-*` or `ext-runtime`).
5. **Ship a CRM/journal/media **starting schema** for a Space (types, properties, templates, views)?** → **Pack** (`packs/` JSON and/or `installed-surfaces` injector, `PCK.*`).
6. **Full Zone 4 tool** (ledger board, timer bento, voting board) **with Rust logic**? → build a **`tool-*`** crate (`TOL.*`) — tool-scale work, not a Pack; optionally **reference** it from a pack manifest.

**Tier:** PoweredUpLabs monorepo → **first-party** unless explicitly experimental (**local**). Publishing for others → **community** / **external** through `MKT.*` or `HUB.*`.

---

## 5. Comparison table (five types)

| | App | Plugin | Connector | Extension | Pack |
|---|-----|--------|-----------|-----------|------|
| Runs in shell process | — (is the host) | Yes | Often yes (IPC/native) | Yes / Wasm | No (install step only) |
| `plugin.toml` | No | Yes | Via paired plugin usually | Rare | No |
| Zone 4 canvas | Own zones | Via seams / plugin UI | No | Hook only | Injects views |
| Vault writes | Full vault API | Via `[permissions]` | Sync + objects | Scoped | Schema/templates |
| Extension Library | No | `MKT.TPL` | With plugin/pack | Sometimes Wasm | `MKT.TPK` |
| Central example | `central-shell` | `central-plugin-ai` | `conn-anytype-mcp` | Billbot slash | `pack-media-library` |

---

## 6. Repository inventory

| Path | Type | Tier | Dewey | Honest misfit |
|------|------|------|-------|----------------|
| `apps/central-shell` | App | First-party | `SHL.*` | Host for everything |
| `apps/server-node` | App | First-party | `ENG.SRV` | |
| `plugins/ai` | Plugin | First-party | `PLG.AIX`, `AGT.*` | Large Agent UI — still seams |
| `plugins/finance` | Plugin + connector | First-party | `PLG.BNK` | Bank bridge not `conn-*` |
| `plugins/hello` | Plugin | First-party | — | SDK sample |
| `extensions/tool-ledger-finance` | Tool (`TOL`) | First-party | `TOL.LDG` | Not lightweight Extension |
| `extensions/tool-billbot` | Tool + Extension hook | First-party | `TOL.BIL` | |
| `extensions/tool-time-engine` | Tool | First-party | `TOL.TIM` | |
| `extensions/tool-community-engine` | Tool | First-party | `TOL.VOT` | “community” = voting, not tier |
| `extensions/conn-anytype-mcp` | Connector | First-party | `PLG.ATP` | |
| `extensions/conn-github-projects` | Connector | Local / FP | `PLG.GIT` *(proposed)* | Not in Extension Library |
| `extensions/hw-media-automation` | Hardware | First-party | `PLG.MED` | `hw-*` name ≠ `conn-*` |
| `extensions/hw-solana-nfc` | Hardware | First-party | `PLG.NFC` | |
| `packs/pack-media-library` | Pack | First-party | *(no dedicated `PCK` code)* | Uses generic type-pack install |
| `packs/pack-freelance-ops` | Pack | First-party | *(manifest only)* | Declares tools + connector refs |
| `installed-surfaces` CRM/JRN | Pack | First-party | `PCK.CRM`, `PCK.JRN` | Rust injectors, not JSON files only |

---

## 7. Marketplace and hubs

| Tab | Dewey | What installs |
|-----|-------|----------------|
| Plugins | `MKT.TPL` | Compiled plugins (`MKT.TPL.210.201.DSK`); categories `MKT.TPL.110.101` |
| Packs | `MKT.TPK` | Type/template/view bundles into active Space |
| Community Hubs | `MKT.THB` | Join/host flows; spaces under `HUB.CUS` and future `HUB.<MMM>` |

Tools/connectors with no `MKT` entry stay **local tier** until wired into a pack manifest or plugin card.

---

## 8. Related reading

- [`docs/developers/README.md`](../README.md) §7  
- [`crates/plugin-sdk/README.md`](../../../crates/plugin-sdk/README.md)  
- [`docs/rules/agent-mandate.md`](../../rules/agent-mandate.md)  
- [`docs/taxonomy/v4-modules.yaml`](../../taxonomy/v4-modules.yaml)  
- Content catalog when adding types/properties: [`docs/content-model/types.md`](../../content-model/types.md)