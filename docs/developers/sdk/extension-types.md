# Central extension types, ownership tiers, and surfaces

> **Work item:** `CNTRL-T-039` (#366)  
> **Audience:** Anyone extending Central — the Slint shell (`apps/central-shell`), a vault partition (**Space**), or the Extension Library.

Central is one **shell**, one **vault**, and many **Spaces**. Everything inside the vault is an **object** with a **type** and **properties**; **views** project objects on Zone 4; **packs**, **plugins**, **connectors**, and other **extensions** install into a Space through the marketplace (`MKT.*`) or the compile-time catalog (`crates/installed-surfaces`).

This guide names **six extension types** (what you are building), **Community Templates** (user-contributed **content** for surfaces — not code), **four ownership tiers** (who ships it and how it reaches a vault), and **six surface types** (where the user sees it in or around the shell). Types, templates, tiers, and surfaces are **mostly orthogonal**: a **Tool** has no UI of its own; an **Extension** (or **Plugin** / **App**) hosts surfaces that call into it; a **Pack** can inject views that display Tool output without being the Tool; **Community Templates** install as data on a chosen surface and always ship at the **Community** tier (§1.7, §2).

**Tools** (`TOL.*`) and **surfaces** split cleanly: e.g. `tool-time-engine` is the **Tool**; Tempo canvas/widget/sidebar live on **Extension** or **Plugin** hosts in `central-shell`; dock/Wear builds are **Apps** — see §3.

Addressing uses Dewey v4: `LLL.MMM.CCC.III.PPP`. The last segment `PPP` is a **platform** (`DSK`, `COR`, `SVR`, …), never an ownership marker. Say **property**, never relation.

Stack model: [`docs/ARCHITECTURE.md`](../../ARCHITECTURE.md). Plugin seams and `[permissions]`: [`central-plugin-sdk`](../../../crates/plugin-sdk/README.md). Registry (read-only): [`docs/taxonomy/dewey.md`](../../taxonomy/dewey.md). Canonical **types and properties** catalogue: §9 (Unified Object Type and Property Library).

---

## 0. Central vocabulary (read once)

| Term | In this repo |
|------|----------------|
| **Shell** | `apps/central-shell` — Zones 1–5 (`SHL.CHN`, `SHL.SPC`, `SHL.TOP`, Zone 4 `CVS.*`, `SHL.RSB`) |
| **Vault** | `crates/db-core` — Automerge objects + SQLite index per Space |
| **Extension Library** | Marketplace overlay — Plugins tab `MKT.TPL`, Packs tab `MKT.TPK`, Community Hubs `MKT.THB` (surface templates and hub-published layouts) |
| **Community Template** | User-uploaded **surface** layout or content bundle — not an extension **type**; see §1.7 |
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

A **cryptographically signed**, content-addressed (**BLAKE3 `cid`**) **installable unit** that writes into a **Space** in **one transaction** on **`MKT.TPK`** or via `installed_surfaces::install_type_pack` ([`ARCHITECTURE.md`](../../ARCHITECTURE.md)). A pack may contain **any combination** (including none) of the following **contents** — see manifest `contents` (§1.7.2):

| Content kind | What it is | Typical source today |
|--------------|------------|----------------------|
| **Community templates** | Portable surface bundles of **any subtype** (§1.7.1): object, shell layout, dashboard, editor, view, canvas | **(proposed)** `contents.community_templates[]`; same payloads as hub uploads (§1.7.2) |
| **Object types** | `ObjectType` definitions installed into the Space | `type-pack.json` `types[]` (`pack-media-library`); `PCK.*.110.*` injectors |
| **Pre-made property definitions** | Property slots and formats bound to types (select options, object properties, etc.) | `type-pack.json` `properties[]` |
| **Pre-made object definitions** | **Seeded objects / records** — real vault objects written at install (not just type schema) | **(proposed)** `contents.seeded_objects[]`; *precursor:* Journal pack injects template **objects** in Rust (`crates/installed-surfaces/src/journal.rs`) |
| **Templates** | **`system/template`** object templates — reusable block trees for new objects of a type | `manifest.json` `templates[]` (often empty today); `CVS.SCM.220.*`; Journal daily/weekly templates |

> **Pending Powerline:** additional Pack contents — to be confirmed.

Optional **manifest siblings** (not `contents` kinds, but still part of many packs): **`tools[]`** and **`connectors[]`** pointers (`pack-freelance-ops/manifest.json`), and legacy top-level **`views[]`** (saved query views — prefer **community template** subtype `view` in new manifests).

Installing a pack writes vault data; it does not start a new process.

Central examples: **CRM** / **Journal** injectors (`PCK.CRM`, `PCK.JRN`), **`pack-media-library`**, **`pack-freelance-ops`** (manifest references `tool-ledger-finance`, `tool-billbot`).

**What it is NOT**

- Not a **Tool**, **Plugin**, or **App** — packs do not execute tool logic; they install data and pointers.
- Not user-facing surfaces — views injected from a pack are rendered by the shell (**Extension** / **App** hosts).

**When to use it instead of the other five**

- Delivery is a **signed starter kit** for a Space: any mix of schema, seeded records, object templates, and bundled Community Templates.

**Crate / package ownership**

| Form | Where |
|------|--------|
| **JSON type pack** | `packs/pack-<id>/type-pack.json` (+ optional `manifest.json`) |
| **Rust-first pack** | `crates/installed-surfaces/src/{crm,journal}.rs` |

**Dewey map:** `PCK.CRM.110.201.DSK`, `PCK.JRN.110.201.DSK`; other pack folders **(proposed)** `PCK.<MMM>` until registered.

**Library reuse:** `contents.object_types` and `contents.property_definitions` MUST reference **canonical library ids** (§9) where a match exists — not ad hoc display names. Today’s `type-pack.json` uses human names; `install_type_pack` slug-matches and reuses (`crates/installed-surfaces/src/type_pack.rs`); the unified library makes that explicit in manifests **(proposed `library_id` fields)**.

#### 1.5.1 Pack vs Community Template

| | **Pack** | **Community Template** |
|---|----------|------------------------|
| **Who authors** | First-party or **curated** publishers | **Anyone** who can upload to a hub / marketplace flow |
| **Review & curation** | Gate before `MKT.TPK`; types/properties must match content model | Community moderation; lighter bar than a full pack |
| **Scope** | **Signed unit**: any combination of Community Templates (all subtypes), **types**, **property definitions**, **seeded objects**, and **object templates** (§1.5); optional tool/connector pointers | **One** portable Community Template — surface/layout **content** only; **no** new types, properties, or seeded schema |
| **Dewey** | **`PCK.<MMM>`** | **`HUB.TPL.<MMM>`** **(proposed)** under layer **HUB** (public community spaces); discovery via **`MKT.THB`**; hub hosting context **`HUB.CUS`** |
| **Tier** | Usually **First-party** or **External** signed; community packs possible after review | **Community** (default product pairing — see §2 note) |
| **Distribution** | **`MKT.TPK`** (Packs tab) | Community **hubs** and hub browse (`MKT.THB`); not the Packs tab |
| **New types / properties / seeded records** | **Yes** — `object_types`, `property_definitions`, `seeded_objects`, `templates` in pack `contents` | **No** — may include **object-template** *content* but not `ObjectType` / property schema or seed rows |
| **Unit of portability** | **Signed Pack** — one `cid` + `signature` on `manifest.json`; installs atomically on **`MKT.TPK`** | **Single template manifest** — five lifecycle ops (§1.7.2); hub or side-load |
| **Bundling** | Container for **0..n** Community Templates **plus** optional schema | Standalone artifact; may also be **embedded** in a Pack |

#### 1.5.2 Packs bundle Community Templates

A **Pack** is the **signed, install-as-a-unit container**. A **Community Template** is an **individual portable content unit** (dashboard layout, view preset, object starter, etc.). The same JSON shape can appear in both places:

| Situation | Classification |
|-----------|----------------|
| User uploads one layout to a hub | **Community Template** |
| Curator ships schema + three dashboard layouts in one signed `manifest.json` | **Pack** (schema optional; templates **bundled**) |
| Pack contains **only** templates, no new types | Still **Pack** if it is a **signed** marketplace bundle on **`MKT.TPK`** — not a loose hub upload |

**Tier and signature when bundled**

| Field | Rule |
|-------|------|
| **Pack `signature` / `cid`** | Covers the **entire** archive — all **`contents`** kinds, asset blobs, and optional `tools[]` / `connectors[]` references (`pack-freelance-ops/manifest.json`). Host verifies **one** pack signature before install. |
| **Per-template `tier` metadata** | **Retained** inside each embedded `community_templates[]` entry for badges and provenance (e.g. `tier: "community"`). |
| **Effective trust** | Marketplace and vault trust follow the **Pack** (publisher key + signature). Template tier is **display and policy hint**; a Community-tier template inside a First-party pack does not bypass pack review — the **pack signature** is what gates `MKT.TPK` install. |
| **Standalone hub template** | No pack wrapper — trust from **hub publisher** + **(proposed)** template signature on the template manifest itself. |

*Tiers vs categories:* **Pack** and **Community Template** are not tiers themselves, but **Pack** today implies first-party or curated distribution on **`MKT.TPK`**, and **Community Template** implies **Community** tier. That is the **default marketplace pairing**, not a hard rule — a reviewed community **pack** can still land on `MKT.TPK` at Community tier; a Powerline-published surface layout could be first-party **content** without being a **Pack**.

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

### 1.7 Community Templates (content category)

**What it is**

**Community Templates** are **user-contributed template bundles for specific surfaces** — dashboards, editors, views, canvases, bento/widget layouts, and similar. Anyone with upload rights can publish them; any user can install them into a Space that already has the required types. They are **content, not code**: no `cargo` crate, no `plugin.toml`, no independent process or lifecycle.

- They **target surface kinds** from §3: **Canvas**, **Widget**, **Sidebar** (layout presets), and **(proposed)** phone layouts — wherever the host exposes “apply template”.
- They carry the **Community** ownership tier (§2.2) by default.

**What it is NOT**

- Not a **Pack** — packs inject **Space-level** schema (`types`, **properties**, templates, views). If the deliverable is a curated whole-Space bundle, classify **Pack** (§4, step 1b).
- Not a **Tool**, **Plugin**, or **App** — nothing executes at install beyond writing objects/layout JSON into the vault.
- Not **`HUB.CUS` alone** — that id is the **join/host hub** flow; template **artifacts** need their own module (below).

**Dewey map**

Registered **HUB** layer today covers public community spaces (`HUB.CUS.010.401.DSK` join/host). There is **no** registered module yet for downloadable surface templates. Until Powerline approves one:

| | |
|--|--|
| **(proposed)** module | **`HUB.TPL.<MMM>`** — community **surface template** families under layer **HUB** (same layer as hubs, distinct from **`PCK.*`**) |
| **Example id shape** | `HUB.TPL.DSH.110.201.DSK` **(proposed)** — dashboard canvas template publish slot |
| **Marketplace** | Browse/install alongside hubs: **`MKT.THB.210.201.DSK`** (existing tab intent) |

If `HUB.TPL` is rejected in favour of a separate mnemonic layer, use **`COM.<MMM>`** **(proposed)** only as an alternate — see [`docs/taxonomy/dewey-proposed.md`](../../taxonomy/dewey-proposed.md) (CNTRL-T-039).

**When to use**

- After §4 step **1a** (content, not functionality) and **not** a full Space schema bundle.

#### 1.7.1 Template subtypes (at least these)

Community Templates are not one blob format — contributors pick a **subtype** that matches the surface or structural element being templated. The list below is **at least these** six; hubs may add more (e.g. widget-only bento cards, sidebar inspector presets) under the same **`HUB.TPL.*` (proposed)** module with new `MMM` mnemonics.

**Pack overlap:** A **Pack** may bundle Community Templates **and** mint schema (`object_types`, `property_definitions`), seed **records** (`seeded_objects`), and ship **`system/template`** entries (`templates`). A standalone **Community Template** never includes those pack `contents` kinds — it only **fills or arranges** UI/content on types that already exist. Hub upload with new `ObjectType` / property definitions / seeded objects ⇒ **Pack**, not Community Template.

| Subtype | One line | Targets (surface / structure) | Maps to in Central (real codes) |
|---------|----------|-------------------------------|-----------------------------------|
| **Object templates** | Reusable starting bodies for **objects** (notes, records, entities) of an **existing** type | New-object flow, type default template, block-tree starter | `system/template` objects; editor `CVS.SCM.220.201.DSK` (template block-tree editor), `CVS.SCM.220.202.DSK` (apply template to new object); type defaults `SHL.RSB.330.101.DSK`–`330.202.DSK` (templates widget in edit-type sidebar `SHL.RSB.220.101.DSK`) |
| **Shell layout templates** | Preset for **where chrome sits** — channel/space rails, top bar, right sidebar visibility, panel mode — not object content | Zones 1–3 + Zone 5 frame; adaptive shell | `SHL.HST.010.001.DSK` (4-zone frame), `SHL.CHN.*`, `SHL.SPC.*`, `SHL.TOP.*`, `SHL.RSB.010.001.DSK`; mobile chrome `SHL.HST.020.001.MOB` |
| **Dashboard templates** | Saved **bento layout** and widget arrangement for a Space or global command center | Dashboard **canvas** surface (§3) | `CVS.DSH` — `CVS.DSH.010.001.DSK` (bento router), `CVS.DSH.210.101.DSK` / `CVS.DSH.220.101.DSK` (global vs Space overview), `CVS.DSH.110.202.DSK` (customize layout); community publish slot `HUB.TPL.DSH.110.201.DSK` **(proposed)** |
| **Editor templates** | Block layout, slash commands, and editor chrome presets for editing **one object** | Zone 4 **block editor** canvas | `CVS.BLK` — `CVS.BLK.010.001.DSK` (object editor container), block types under `CVS.BLK.140.*` / `CVS.BLK.210.*`; tool slash embeds e.g. `TOL.BIL.350.201.DSK` are **host Extension** surfaces, not template subtypes themselves |
| **View templates** | Saved **query view** definition: layout mode, filters, sorts, columns, grouping — applied to a type or set | Zone 4 **view** mount (not the block editor body) | `CVS.QRY` — `CVS.QRY.010.001.DSK` (view chrome), `CVS.QRY.120.203.DSK` (layout chooser), layout bodies `CVS.QRY.210.201.DSK` (table), `220.201.DSK` (kanban), `230.201.DSK` (timeline), `240.101.DSK` (gallery); new row defaults `CVS.QRY.010.202.DSK` |
| **Canvas templates** | Full Zone 4 **canvas mode** preset when the main body is not only a single object editor — dashboards, mounted tool timelines, or hybrid layouts | Zone 4 **canvas** (§3) | Parent modules `CVS.DSH`, `CVS.QRY`, `CVS.BLK`, and tool mounts `TOL.*.210.201.DSK` (e.g. `TOL.TIM.210.201.DSK`, `TOL.LDG.210.201.DSK` on shell **Extension** hosts); community bundle id family `HUB.TPL.CVS.110.201.DSK` **(proposed)** when the preset spans modules |

#### 1.7.2 Portability spec

Every **Community Template** — whether uploaded alone or listed under a Pack’s **`contents.community_templates`** — MUST support the same five lifecycle operations. **Packs** add signing and **atomic install of every `contents` kind** (types, properties, seeded objects, object templates, and embedded Community Templates) in one `install_type_pack` / **`MKT.TPK`** action (§1.5.2).

**Lifecycle operations (required)**

| Operation | One line | Central mapping |
|-----------|----------|-----------------|
| **Upload** | Contributor pushes a self-contained bundle to a hub or catalog index. | **(proposed)** hub publisher API behind **`MKT.THB.210.201.DSK`** (`apps/central-shell/ui/marketplace/hubs.slint`). |
| **Export** | Serialize the template from a Space into the portable manifest + asset files. | **(proposed)** template export job; *related today:* member Space export writes `manifest.json` to disk (`remove_space_member_with_export`, test `CVS.SHR.230.202.DSK`) — member scope, not `HUB.TPL`. |
| **Import** | Load a portable bundle from disk or sync into a vault **without** marketplace UI. | **(proposed)** side-load importer; *analog today:* `install_type_pack` reads in-repo `type-pack.json` in tests (`crates/installed-surfaces/tests/mkt_tpk_210_202.rs`). |
| **Download** | Fetch the bundle bytes (and thumbnails) by content address. | Pack manifests already declare **`cid`** (`packs/pack-freelance-ops/manifest.json`); sync stack: fetch blobs on demand over **`ENG.SYN` / iroh** ([`ARCHITECTURE.md`](../../ARCHITECTURE.md)). **(proposed)** same CID layout for standalone template bundles on hubs. |
| **Install** | Apply the template onto declared surface(s) in the active Space. | **Pack path:** `install_type_pack` + Extension Library **`MKT.TPK.210.201.DSK`** / **`MKT.TPK.210.202.DSK`**. **Community Template path:** **(proposed)** apply handler keyed by subtype (§1.7.1) under **`MKT.THB`**. |

**Packaging format requirements**

A template bundle MUST be **self-contained** (all render assets addressable from the manifest). Reuse pack naming where it fits (`pack_id`-style ids, `version`, `description`, `cid`, `author_pubkey`, `signature` on **pack** wrappers only).

| Required field | Meaning |
|----------------|---------|
| **`dewey`** | Primary Dewey id for the template family (e.g. `HUB.TPL.DSH.110.201.DSK` **(proposed)** or applying surface such as `CVS.DSH.220.101.DSK`). |
| **`tier`** | Ownership tier metadata (`community`, `external`, …) — same vocabulary as `plugin.toml` `tier`. |
| **`subtype`** | One of §1.7.1 (`object`, `shell_layout`, `dashboard`, `editor`, `view`, `canvas`). |
| **`surfaces`** | One or more of the six surface kinds (§3): `canvas`, `widget`, `sidebar`, `taskbar`, `wear_os`, `phone`. |
| **`assets`** | Content-addressed blobs (layouts, block trees, icons) referenced by **`cid`**; thumbnails optional. |
| **`compatibility`** | **(proposed)** `min_shell_version`, `required_types[]` (**canonical** `lib:type:*` ids from §9), optional `required_tools[]` — parallel to pack tool dependencies in `manifest.json`. |

**Manifest example (proposed)** — standalone Community Template; embedded copies omit top-level pack `signature` when nested under `community_templates[]`:

```json
{
  "template_id": "hub-dashboard-weekly-review",
  "name": "Weekly review bento",
  "version": "1.0.0",
  "description": "Space overview dashboard with capture and schedule widgets.",
  "dewey": "HUB.TPL.DSH.110.201.DSK",
  "tier": "community",
  "subtype": "dashboard",
  "surfaces": ["canvas", "widget"],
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

**Pack manifest (proposed `contents` listing)** — extend existing `packs/*/manifest.json`; top-level **`cid`**, **`author_pubkey`**, **`signature`** unchanged. Schema may live inline under `contents` or in a referenced `type-pack.json` blob (same **`cid`** archive):

```json
{
  "pack_id": "pack-example",
  "name": "Example starter kit",
  "version": "1.0.0",
  "description": "…",
  "cid": "f1e2…whole-pack-cid",
  "author_pubkey": "ed25519-…",
  "signature": "sig-…",
  "contents": {
    "community_templates": [
      {
        "template_id": "weekly-dashboard",
        "dewey": "HUB.TPL.DSH.110.201.DSK",
        "tier": "community",
        "subtype": "dashboard",
        "surfaces": ["canvas", "widget"],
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
  "tools": [],
  "connectors": []
}
```

> **Pending Powerline:** additional Pack contents — to be confirmed.

Today’s first-party manifests (`pack-freelance-ops/manifest.json`) use top-level **`views`**, **`templates`**, **`tools`**, and **`connectors`** without a `contents` wrapper — treat them as precursors mapping to **`contents.community_templates`** (subtype `view`), **`contents.templates`**, and sibling tool/connector arrays. `pack-media-library/type-pack.json` maps to **`contents.object_types`** + **`contents.property_definitions`**.

---

## 2. Ownership tiers (unchanged)

Tiers describe **provenance and distribution** into a vault — not Dewey `PPP`. They are **orthogonal** to extension **type** and to **Community Templates** (§1.7): e.g. a **Tool** can be Community-tier code; a **Pack** is usually First-party but may be Community after review; **Community Templates** are **always content at Community tier** by product default, not because tier constrains what you can build.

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

### 3.5 Surface × extension type × Community Template (6 × 6 + content)

**Tool column:** **No** on every row — Tools are invoked, not displayed. **Community Template** column: **Yes** or **Conditional** on surfaces users can template; hosts still render the layout.

| Surface | App | Plugin | Tool | Connector | Extension | Pack | **Community Template** |
|---------|-----|--------|------|-----------|-----------|------|------------------------|
| **Canvas** | **Conditional** — shell is Zone 4 host | **Yes** — `AGT.OBJ`, plugin panels | **No** | **No** | **Yes** — hosts `TOL.*.210.*`, `CVS.QRY` over Tools | **Yes** — injected views (`pack-freelance-ops`); rendered by host | **Yes** — dashboard / view / editor layouts (`CVS.DSH`, `CVS.QRY`, `CVS.BLK`) |
| **Widget** | **Conditional** — standalone App chrome | **Yes** — HQ / bento when plugin hosts | **No** | **No** | **Yes** — `TOL.*.310/350` widgets over Tools | **Conditional** — via referenced Tools + host | **Yes** — bento card layouts (`CVS.DSH.220.*`) |
| **Sidebar** | **No** | **Yes** — `SHL.RSB`, `SHL.SPC`, settings | **No** | **Conditional** — status via Plugin (`PLG.BNK.510.*`) | **Yes** — shortcuts, inspector | **No** | **Conditional** — inspector/layout presets where host allows |
| **Taskbar** | **Yes** — Tempo dock **App** `TOL.TIM.150` | **No** | **No** | **No** | **No** — in-shell pill is **widget**, not taskbar | **No** | **No** |
| **Wear OS** | **Yes** — Wear **App** **(proposed)** | **No** | **No** | **No** | **No** | **No** | **Conditional** **(proposed)** — glance layouts if Wear host supports apply |
| **Phone** | **Yes** — MOB **App** | **Conditional** | **No** | **No** | **Conditional** — shell-hosted MOB UI | **No** | **Conditional** **(proposed)** — MOB canvas/widget templates |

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
  start([New Central deliverable]) --> q0{Reusable content — not<br/>executable functionality?}
  q0 -->|Yes| q0b{Signed install-as-unit Pack<br/>contents: templates, types, seeds, …?}
  q0b -->|Yes| pack[Pack]
  q0b -->|No| tmpl[Community Template]
  q0 -->|No| q1{Own UI and lifecycle —<br/>boots independently?}
  q1 -->|Yes| app[App]
  q1 -->|No| q2{Extends a host through<br/>defined API plugin.toml / seams?}
  q2 -->|Yes| plug[Plugin]
  q2 -->|No| q3{Functional capability invoked<br/>by others — no direct UI?}
  q3 -->|Yes| tool[Tool]
  q3 -->|No| q4{Bridges external service<br/>auth + sync?}
  q4 -->|Yes| conn[Connector]
  q4 -->|No| q5{Installable template bundle<br/>for a Space — code path?}
  q5 -->|Yes| pack
  q5 -->|No| ext[Extension — catch-all]
  app --> next[Ownership tier §2<br/>then surfaces §3]
  plug --> next
  tool --> next
  conn --> next
  pack --> next
  tmpl --> next
  ext --> next
```

### 4.2 Numbered steps

1. **Reusable content (not code), no independent lifecycle?**  
   - **1a.** **Signed** bundle that installs **as one unit** on **`MKT.TPK`** — any **`contents`** mix (Community Templates, types, properties, seeded objects, object templates; §1.5)? → **Pack** (§1.5.2).  
   - **1b.** Single portable template unit (§1.7.2 five ops), typically hub upload? → **Community Template**; tier **Community** by default; Dewey **`HUB.TPL.*` (proposed)**. *Tie-break:* schema minting (`type-pack.json` types/properties) ⇒ **Pack**, not hub template.
2. **Own UI + lifecycle, boots independently?** → **App** (`central-shell`, `server-node`, `central-github-kanban`, Tempo taskbar/Wear **Apps**).
3. **Extends a host API, no own entry point?** → **Plugin** (`central-plugin-ai`, `central-plugin-finance`). *Tie-break:* if the artifact ships with **`plugin.toml`** on `MKT.TPL`, classify **Plugin** even when most code is connector sync (`central-plugin-finance`).
4. **Capability invoked by others, no user-facing UI?** → **Tool** (`extensions/tool-*`, `TOL.*`).
5. **External auth + sync, no product UI?** → **Connector** (`conn-anytype-mcp`; not the Finance **Plugin** crate as a whole).
6. **Installable template bundle delivered as code** (Rust/JSON injector, `install_type_pack`)? → **Pack** (if step 1 did not already classify content-only uploads).
7. **Otherwise → Extension** (catch-all — UI hosts, `hw-*`, Wasm glue).
8. Then **ownership tier** (§2) and **surface(s)** (§3.6), and **library reuse** (§9) for any new type/property names in packs or templates. **Tools** never own surfaces; hosts call Tools. **Community Templates** declare `surfaces` + `subtype` in the portable manifest (§1.7.2); `compatibility.required_types[]` uses canonical **`lib:type:*`** ids.

---

## 5. Type × ownership matrix (6 × 4 + Community Template)

|  | **Local** | **External** | **Community** | **First-party** |
|--|-----------|--------------|---------------|-----------------|
| **App** | Dev `cargo run -p central-shell`; `central-github-kanban` | — | — | `central-shell`, `server-node` |
| **Plugin** | `--features plugin-hello` | Signed Wasm `MKT.TPL` **(proposed)** | `tier = community` | `central-plugin-ai`, `central-plugin-finance` |
| **Tool** | Unpublished `tool-*` in workspace | Third-party `tool-*` in pack **(proposed)** | Community `TOL` crate | `tool-time-engine`, `tool-ledger-finance`, … |
| **Connector** | `conn-github-projects` lib | Third-party `conn-*` | Community sync | `conn-anytype-mcp` |
| **Pack** | `install_type_pack` in tests | External signed pack (`manifest.json` `cid`/`signature`) | Reviewed community pack on `MKT.TPK`; may embed templates | CRM/JRN, `pack-freelance-ops` |
| **Extension** | `hw-*`, dev UI glue | Hub Wasm **(proposed)** | Community Extension | Shell mounts over Tools |
| **Community Template** | Side-load import **(proposed)** | Signed standalone bundle **(proposed)** | **Default** — hub upload / `MKT.THB`; full portability §1.7.2 | — *(first-party layout **content** without a Pack wrapper)* |

---

## 6. Comparison table (six types + Community Template)

| | App | Plugin | Tool | Connector | Pack | Extension | **Community Template** |
|---|-----|--------|------|-----------|------|-----------|------------------------|
| User interacts directly | **Yes** | Via host UI | **No** | **No** | Via host after install | Via hosted surfaces | Via host after apply |
| Independent boot | **Yes** | **No** | **No** | **No** | **No** | **No** | **No** |
| Owns UI surfaces | **Yes** | Via host | **No** | **No** | **No** (hosts render) | **Yes** (typical host) | **No** (supplies layout **content**) |
| `plugin.toml` | No | **Yes** | No | Rare | No | No | No |
| Dewey home | `SHL.*`, `ENG.SRV` | `PLG.*`, `AGT.*` | **`TOL.*`** | `PLG.*` ingest | **`PCK.*`** | `CVS.*`, `SHL.*`, … | **`HUB.TPL.*` (proposed)** |
| Portable lifecycle (§1.7.2) | — | — | — | — | Via pack `cid` / `MKT.TPK` | — | **Upload / export / import / download / install** (hub path **proposed**) |
| Example | `central-shell` | `central-plugin-ai` | `tool-time-engine` | `conn-anytype-mcp` | `pack-freelance-ops` | Shell timeline UI over Tempo | Community dashboard layout on `CVS.DSH` |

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
| `extensions/conn-anytype-mcp` | Connector | MCP bridge, no product UI | First-party | `PLG.ATP` |
| *(not in monorepo yet)* | **Community Template** | Surface layout/content; hub upload | Community | `HUB.TPL.*` **(proposed)** |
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
| Packs | `MKT.TPK` | Signed bundles (`cid` + `signature`); **`contents`** kinds §1.5 (Community Templates, types, properties, seeded objects, object templates) |
| Community Hubs | `MKT.THB` | Join/host (`HUB.CUS`); standalone template **upload / download / install** **(proposed)** |

Tools/connectors with no `MKT` entry stay **local tier** until wired into a pack manifest or plugin card. **Standalone** Community Templates use **`MKT.THB`** + portability ops; **curated multi-template** sets ship as **Packs** on **`MKT.TPK`**.

---

## 9. Unified Object Type and Property Library

### 9.1 Purpose

The **Unified Object Type and Property Library** is the exhaustive catalogue of object types and properties Central (and the ecosystem) can name — as complete as we can make it over time. It is the **single source** developers, users, pack authors, and Community Template publishers **pull from** when defining schema or declaring dependencies.

It extends the content-model tables ([`docs/content-model/types.md`](../../content-model/types.md), [`properties.md`](../../content-model/properties.md)) and the runtime enums in [`crates/db-core/src/types.rs`](../../../crates/db-core/src/types.rs) (`ObjectType`, `PropertyFormat`), but is meant to grow **beyond** what ships in any one Space.

**Follow-up:** Populating the full library is **out of scope** for CNTRL-T-039; this section defines the model and seed examples only.

### 9.2 Not in the base install

The **full** library does **not** ship with the base app install. Alpha Spaces still get the **seed library** via `install_central_seed_library` (`ENG.VLT.250.203.COR`, [`crates/db-core/src/catalog.rs`](../../../crates/db-core/src/catalog.rs)) — the built-in types listed in `types.md` — but that is a **subset**, not the unified catalogue.

| Delivery | Status | Consumption |
|----------|--------|-------------|
| **Human reference** | [`types.md`](../../content-model/types.md) / [`properties.md`](../../content-model/properties.md) today | Docs + PR review |
| **Browsable in-app catalogue** | **(proposed)** Extension Library or Types panel (`CVS.SCM`) “Library” tab | Pick types/properties when editing a Space; “did you mean” on create |
| **Machine-readable registry** | **(proposed)** `packs/unified-library/registry.json` (or dedicated repo) versioned beside packs | SDK, `install_type_pack`, pack linter, Community Template `compatibility` resolver |
| **Pack / template manifests** | **(proposed)** `library_id` on `contents.object_types` / `property_definitions` and `required_types[]` | Install-time alias + format checks (§9.4) |

### 9.3 Why it exists

Without a shared catalogue, **near-duplicate** types and properties appear when users, packs, or hubs use slightly different names for the same concept — e.g. **Person** vs **Contact** vs **Contacts**, or **Due date** vs `due_date` vs **deadline**. Those duplicates fragment views, packs, and templates. The library gives one **canonical** entry per concept and maps synonyms to it.

### 9.4 Reuse rule

| Actor | Rule |
|-------|------|
| **Users** | Before creating a custom type or property in the UI, **search the library** (proposed in-app browse). Prefer an existing canonical entry. |
| **Developers** | New built-ins go through `types.md` / `properties.md` and `ObjectType` only when the core app needs them (existing content-model rules). |
| **Pack authors** | `contents.object_types` / `property_definitions` MUST list **`library_id`** when the concept exists in the library; display `name` is optional UI text. |
| **Community Template authors** | `compatibility.required_types[]` MUST use **`lib:type:<key>`** canonical ids, not free-text labels. |

**Today’s partial behaviour:** `install_type_pack` already **reuses** types when `slug(name)` or case-insensitive singular name matches (`type_pack.rs`), and **skips** properties when the same key exists with a **different** `PropertyFormat` (`skipped_properties`). The unified library makes those rules explicit and alias-aware **(proposed)**.

### 9.5 Canonical registry and aliases **(proposed model)**

**Canonical id format** (stable wire key, not a Dewey ID):

- Types: `lib:type:<key>` where `<key>` is `snake_case` (same normalization as `type_pack::slug`: lowercase, non-alphanumerics → `_`).
- Properties: `lib:prop:<key>` with the same rules.

**Dewey relationship:** Registered definition codes stay on the content-model rows only — e.g. `ENG.VLT.310.222.COR` (**Person**), `ENG.VLT.320.222.COR` (**Due date**). A library entry **references** at most one such code when the row exists; do **not** invent new `ENG.VLT.*` codes in this guide. UI/feature Dewey (`CVS.SCM.*`, `PCK.*`) is unrelated to `lib:*` ids.

| Mechanism | Definition |
|-----------|------------|
| **Aliases / synonyms** | Extra strings on a library entry (`contacts`, `contact`, `human` → `lib:type:person`). |
| **Normalisation** | Compare after trim, lower-case, plural stripping **(proposed)**, separator fold (`due-date` → `due_date`). |
| **Near-match detection** | At **user create-type** and at **pack/template install** **(proposed)** UI: Levenshtein / token overlap against aliases; show **“Did you mean `lib:type:person`?”** |
| **On clash** | **(proposed)** resolver picks one of: **map** (install uses canonical id), **merge** (user confirms combining), **namespace** (keep separate only when publisher sets explicit `namespace:` prefix and library has no match — last resort). |
| **Format compatibility** | Same canonical property, different `PropertyFormat` → **block** install (today: `skipped_properties` in `TypePackInstall`); user must rename or fix the pack. |
| **New entries** | Propose row in `types.md` / `properties.md` + **(proposed)** `registry.json` PR; Powerline / content-model review (existing AGENTS rules). |
| **Versioning** | Registry `version` semver; entries may set `deprecated: true` and `replaced_by: "lib:type:…"`; packs declare `min_library_version` **(proposed)**. |

### 9.6 Seed examples (illustrative only)

Real types/properties from this repo — **not** the full library.

| Canonical id | Display name | Aliases (examples) | Dewey (registered) | In code / install today |
|--------------|--------------|-------------------|--------------------|-------------------------|
| `lib:type:note` | Note | `page`, `document` (informal) | `ENG.VLT.310.219.COR` | `ObjectType::Note`; seed library |
| `lib:type:task` | Task | `todo`, `action item` **(proposed)** | `ENG.VLT.310.234.COR` | `ObjectType::Task`; seed library |
| `lib:type:person` | Person | `contact`, `contacts`, `human` | `ENG.VLT.310.222.COR` | `ObjectType::Person`; CRM pack (`types.md` Anytype equiv. `contact`) |
| `lib:type:transaction` | Transaction | `txn`, `ledger entry` **(proposed)** | `ENG.VLT.310.237.COR` | `ObjectType::Transaction`; `pack-freelance-ops/type-pack.json` |
| `lib:prop:due_date` | Due date | `dueDate`, `deadline`, `due` **(proposed)** | `ENG.VLT.320.222.COR` | Task property; `PropertyFormat::Date` |
| `lib:prop:status` | Status | `stage`, `state` **(proposed)** | `ENG.VLT.320.270.COR` | Task **Select**; board columns |

**System types** (`system/template`, `system/type`, `system/property`, …) stay **locked** tier (`schema_tier.rs`, `types.md`); the library lists them for reference but packs cannot redefine them.

---

## 10. Related reading

- [`docs/developers/README.md`](../README.md) §7  
- [`crates/plugin-sdk/README.md`](../../../crates/plugin-sdk/README.md)  
- [`docs/rules/agent-mandate.md`](../../rules/agent-mandate.md)  
- [`docs/taxonomy/v4-modules.yaml`](../../taxonomy/v4-modules.yaml)  
- Content catalog (canonical definitions today): [`docs/content-model/types.md`](../../content-model/types.md), [`properties.md`](../../content-model/properties.md)  
- Pack install reuse/skips: [`crates/installed-surfaces/src/type_pack.rs`](../../../crates/installed-surfaces/src/type_pack.rs)