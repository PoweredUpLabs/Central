> **DRAFT v4 (repo mirror).** Canonical working canvas also at
> `/cursor/stores/bc-bc8f80a3-a1e8-4eab-8054-75e72e55ceef/docs/dewey-codes-draft.md`.
> Not law until Joshua closes Review notes. Do not overwrite Features/Roadmap or add `@dewey` annotations yet.


# Central Dewey Codes — Collaborative Spec (v4: 3-Letter Marketplace, Dashboard & Agent Edition)

> **Status: DRAFT v4 — 3-Letter 5-Part Hierarchy (`<PPP>.<LLL>.<MMM>.<SSS>.<FFF>`)**  
> **Not law until Joshua closes the Review notes at the end.**  
> Do **not** write `docs/features.md`, restructure `docs/roadmap.md`, touch Figma, or add `@dewey` annotations to code until approved.  
> Working canvas: this store file. Repo mirror: `docs/taxonomy/dewey-draft.md` on `cursor/central-dev-cloud`.  
> Machine-readable registries: `docs/taxonomy/v4-*.yaml`.

**Core upgrades in v4:**

1. **3-letter mnemonic codes (`PPP.LLL.MMM`):** eliminates 2-letter collisions; human-readable namespace for Tools, Packs, Plugins, Community Hubs.
2. **Dual-tier dashboards (`CVS.DSH`):** Global Master Command Center Dashboard (Zone 1) and Space Overview Dashboards (top of each Zone 2), plus bento widget injection from installed Tools/Packs.
3. **Tri-surface AI agents (`AGT`):** Global Pepper HQ (Zone 1), Space-scoped Agent objects (Zone 2), slide-over Co-Pilot Drawer (Zone 3 toggle).

Statuses in §4 were **audited against the live repo** (2026-10-24). Evidence paths are one-liners. Legend: ✅ implemented · 🧪 partial/scaffold · 📋 planned.

---

## 1. Architectural recommendation: where the AI agent and dashboards live

Central separates global identity from isolated UCAN-scoped Spaces, so both the Dashboard and the AI Agent (Pepper) use a two-tier architecture across Zone 1 (Channel Rail) and Zone 2 (Space Sidebar), rendering their interactive interfaces inside Zone 4 (Main Canvas) or a slide-over split drawer.

```text
┌───────────────────┬──────────────────────┬───────────────────────────────────────────┐
│ ZONE 1: CHANNELS  │ ZONE 2: SPACE RAIL   │ ZONE 3: TOPBAR               [🤖 Co-Pilot]│
│ (Global Macro)    │ (Active Space Scope) ├───────────────────────────────────────────┤
│                   │                      │ ZONE 4: MAIN WORKSPACE CANVAS             │
│ [🏠 Command Dsh]  │ [📊 Space Dashboard] │                                           │
│ [🤖 Pepper HQ]    │                      │  Renders whichever mode is selected:      │
│ ───────────────── │ ▾ SPACE AGENTS       │  • Global Command Center Dashboard        │
│ ▾ MY SPACES       │   🤖 Space Agent A   │  • Space Overview Dashboard (Bento Grid)  │
│  🔒 Personal      │   🤖 Space Agent B   │  • Pepper AI HQ / Space Agent Chat        │
│  💼 Work Space    │                      │  • Block Editor (Object Page)             │
│                   │ ▾ OBJECT TYPES       │  • Query Views (Table / Kanban / Timeline)│
│ ▾ COMMUNITY HUBS  │   ✅ Tasks (12)      │                                           │
│  🌐 Joined Hub    │   📄 Notes (48)      │                                           │
│  🏛️ Custom Hub    │   🧾 Invoices (4)    │                                           │
└───────────────────┴──────────────────────┴───────────────────────────────────────────┘
```

### A. Dashboards: both rails (macro vs scoped)

- **Global Master Command Center Dashboard → top of Channel Rail (SHL.CHN).** Pinned permanently at the top of Zone 1 above the Spaces list. Renders a cross-workspace morning briefing in Zone 4: aggregated high-priority tasks, pending CRDT property collisions, local vs cloud AI status, and a global timeline across personal and work spaces.
- **Scoped Space Overview Dashboard → top of Space Sidebar (SHL.SPC).** First item in Zone 2 for the selected Space. Renders a customizable Bento-grid dashboard in Zone 4 scoped strictly to that Space's objects and installed tools (e.g. a finance Space shows unpaid-invoice and timer widgets from installed Tools).

### B. AI agent: three access points

Agents are both a global orchestrator ("Jarvis" / Pepper) and first-class database objects (`system/agent`) with UCAN-scoped memory.

1. **Global Pepper HQ Space → pinned on Channel Rail (SHL.CHN)**, directly below Master Command Center. Dedicated AI command environment: multi-agent workflows, procedural memory notes, local GGUF model downloads, MCP server permissions.
2. **Space-scoped Agent objects → Space Sidebar (SHL.SPC)**, a Space Agents section right above Object Types. Custom agents created or installed via Packs. Clicking one opens chat in Zone 4 with RAG vector memory and tool permissions cryptographically restricted to that single Space.
3. **Contextual Co-Pilot Drawer → Topbar toggle (SHL.TOP).** `[🤖 Ask Pepper]` button or Cmd+J slides open a narrow right-hand Co-Pilot Drawer (AGT.DRW) preloaded with the active object's context.

---

## 2. Why 3-letter codes (`<PPP>.<LLL>.<MMM>.<SSS>.<FFF>`)

- **Reduced collisions vs 2-letter:** COM = Community, SCM = Schema/Content Model, SYN = Sync, SYS = System (see Review notes on MKT module reuse).
- **Marketplace growth:** 26³ = 17,576 three-letter combos; every Tool, Pack, Plugin, Hub gets a clean mnemonic when published (e.g. BIL Billbot, LDG Ledger, TIM Time-Engine).
- **Strict grep (with optional incident):**  
  `\b[A-Z]{3}\.[A-Z]{3}\.[A-Z]{3}\.\d{3}\.\d{3}(?:-\d{3})?\b`

**Third-party registration:** Third-party Hubs and Packs get their `MMM` codes registered in the taxonomy when they are published. First-party product code stays Central-only; the vault does not seed third-party hubs or packs.

---

## 3. Spec v4 grammar

### 3.1 The 5-part grammar

```text
<PPP>.<LLL>.<MMM>.<SSS>.<FFF>[-III]
```

| Pos | Segment | Format | Role & rule |
|---|---|---|---|
| 1 | PPP | 3 letters | Platform target. Defaults to DSK (Desktop umbrella) for 95% of shared Slint UI and Rust core logic. |
| 2 | LLL | 3 letters | System layer: one of 9 layers (SHL, CVS, AGT, MKT, TOL, PCK, PLG, HUB, ENG). |
| 3 | MMM | 3 letters | Region or module ID: UI zone, canvas mode, installed Tool/Pack/Plugin/Hub, or Rust crate. |
| 4 | SSS | 3 digits | Component / shell mount point: faceted hundreds digit for component role (core UI) or shell mount point (installed modules). |
| 5 | FFF | 3 digits | Implementation layer: 0xx wireframe, 1xx read/query, 2xx write/CRUD, 3xx micro-UX/keys, 4xx privacy/UCAN, 5xx agent/MCP hook. |
| — | `-III` | optional | Incident suffix (`-001`, …). |

### 3.2 Platform codes (`PPP`) — 95% DSK default rule

| Code | Target platform | When to use |
|---|---|---|
| DSK | Desktop umbrella (default) | 95% of features. Shared Slint UI, views, editors, Rust crates across Windows, macOS, Linux. |
| WIN | Windows 11 native | Only Windows-specific `.exe` packaging, Win32 DPI scaling, OS file-association hooks. |
| MAC | macOS native | Only macOS Metal window chrome, `.dmg`/notarization, Apple Keychain hooks. |
| LNX | Linux native | Only Linux Wayland/X11, AppImage, Flatpak packaging hooks. |
| MOB | Mobile umbrella | Shared mobile responsive layouts (Screen_09 adaptive bottom nav bar, touch gestures). |
| AND | Android native | Android NDK (cargo-apk), NTAG424 hardware NFC reader intents. |
| IOS | iOS native | iOS (cargo-apple), CoreNFC, Apple mobile packaging. |
| WEB | WebAssembly | Browser `<canvas>` Wasm target (`wasm32-unknown-unknown`) and NGINX static hosting. |
| SVR | Headless server / Docker | `apps/server-node` Docker container, NAS stack, Cloudflared relay. **(proposed rename from `NOD` — Review notes)** |
| MCP | MCP surface | Model Context Protocol server/tool surface exposed to external or internal agents. |
| BLD | CI / build toolchain | Cargo workspace pipelines, Dewey linters, automated build runners. |

> Draft still shows legacy `NOD.` rows in the tree below until Joshua confirms `SVR`; registries use `SVR` with a note.

### 3.3 System layers (`LLL`) and their modules (`MMM`)

| Layer | Name | Module / region codes |
|---|---|---|
| SHL | Shell Frame (persistent rails) | HST Window Host & M3 Tokens · CHN Zone 1 Channels Rail · SPC Zone 2 Space Sidebar · TOP Zone 3 Topbar · SET Settings & Vault Admin |
| CVS | Core Canvas (Zone 4 modes) | DSH Dashboard Canvas (global & space bento grids) · BLK Block Editor Canvas · QRY Query Views Engine · SHR Shared Data UCAN Ledger · SCM Schema, Types & Templates |
| AGT | Pepper AI & Agent Spaces | CMD Global Pepper HQ Space · OBJ Space-Scoped Agent Object View · DRW Slide-Over Co-Pilot Drawer · RTR Dual Model Router & Memory · ARB CRDT Conflict Arbiter |
| MKT | Marketplace Storefront UI | STR Storefront Frame & Search · THB Tab 1 Community Hubs · TPK Tab 2 Packs · TTL Tab 3 Tools · TPL Tab 4 Plugins **(proposed distinct tab codes — Review notes; v4 source reused HUB/PCK/TOL/PLG)** |
| TOL | Installed Tools (in-shell) | LDG Ledger-Finance · BIL Billbot Invoicing · TIM Time-Engine · VOT Community-Engine Voting · CAL Finance & Tax Calculators |
| PCK | Installed Packs (templates) | CRM Sovereign CRM Pack · JRN Second-Brain Journal Pack · *(third-party pack `MMM` codes registered when published)* |
| PLG | Installed Plugins (bridges) | BNK Banking-Sync (Plaid/Teller/SimpleFIN) · GML Gmail · GCL Google Calendar · NFC Solana-NFC Hardware · MED Media-Automation (DaVinci/OBS) |
| HUB | Public Community Spaces | CUS Custom User-Hosted Hub · *(third-party hub `MMM` codes registered when published)* |
| ENG | Headless Rust Engines & Ops | VLT Vault Core (db-core) · SYN P2P Sync & UCAN (db-sync) · CAS CAS Media (storage-cas) · VEC Vector Store (memory-vector) · XRT Wasm/IPC Host (ext-runtime) · SRV Server/NAS Node (server-node) · QAH Smoke QA · OPS DevOps & Docs |

### 3.4 Faceted `SSS` and `FFF` matrices

#### Core UI `SSS` matrix (layers SHL, CVS, AGT, MKT)

| SSS | Universal component role |
|---|---|
| 000–099 | Region frame & router: outer container, splitters, resize handles, mode router |
| 100–199 | Headers, pins & toolbars: top pinned items (dashboard/agent pins), filter/sort bars, search bars |
| 200–299 | Primary canvas / lists / grids: scrollable trees, bento widget grids, boards, tables, block canvas |
| 300–399 | Cards, widgets, rows & leaf items: bento cards, kanban cards, table cells, block rows |
| 400–499 | Modals, popovers & pickers: dialogs, context menus, radial clock picker, property pickers |
| **500–599** | **Reserved (proposed):** accessibility / i18n chrome, focus traps, ARIA-equivalent labels |
| **600–699** | **Reserved (proposed):** performance instrumentation hooks in UI (FPS, query latency badges) |
| **700–799** | **Reserved (proposed):** telemetry / diagnostics panels (non-user-facing debug) |
| 800–899 | Preferences & layout memory: saved widget positions, column widths, collapse states |
| 900–999 | Empty, loading & error states: zero-data onboarding, permission banners |

#### Installed module `SSS` shell-mount matrix (layers TOL, PCK, PLG, HUB)

| SSS | Where it mounts in the Central shell |
|---|---|
| 000–099 | Manifest & lifecycle: `.pack`/`.wasm` manifest, UCAN capability grants, enable/disable toggle in Space |
| 100–199 | Schema & object injections (CVS.SCM mount): custom ObjectTypes, property schemas, templates |
| 200–299 | Zone 4 full canvas views (CVS.QRY mount): DoubleEntryLedger, ReceiptInspector, InvoicePreview, TopicVotingBoard |
| 300–349 | Dashboard bento widgets (CVS.DSH mount): compact cards on Global Command or Space Overview dashboards |
| 350–399 | Rail, topbar & editor slash widgets (SHL/BLK mount): Space Sidebar shortcuts, topbar timers, `/slash` embeds |
| 400–499 | Modals, setup wizards & hardware flows: OAuth setup, 1099 export wizards, NTAG424 NFC tap popovers |
| 500–599 | Pepper AI & scoped agent hooks (AGT mount): Space Agent templates and MCP tools registered when active |
| 600–699 | Background sync, webhook & relay rules (ENG mount): ingestion jobs, P2P delta filters, hub ACLs |
| **700–799** | **Reserved (proposed):** deprecation / migration shims when a pack supersedes another |
| **800–999** | **Reserved** for future mount points |

#### Universal `FFF` matrix (implementation grain)

| FFF | Implementation layer |
|---|---|
| 001–099 | Wireframe & visuals: static `.slint` layout, M3 tokens, typography, icons |
| 100–199 | Read & query binding: ui-bridge VecModel binding, SQLite read projection, live display |
| 200–299 | Write & CRUD callbacks: create/update/delete Automerge CRDT + SQLite state |
| 300–399 | Micro-interactions: keyboard nav (Enter/Backspace), drag-and-drop, focus loops |
| 400–499 | Privacy & UCAN sync: private/public property locks, UCAN capability checks |
| 500–599 | Agent / MCP hooks: Pepper tool-calling, CRDT conflict-resolution hooks |
| **600–699** | **Reserved (proposed):** deprecation / remove / migrate |
| **700–799** | **Reserved (proposed):** performance / caching |
| **800–899** | **Reserved (proposed):** i18n / a11y |
| **900–999** | **Reserved (proposed):** telemetry / analytics opt-in |

### 3.5 Lifecycle (Features ↔ Roadmap)

| Transition | Meaning |
|---|---|
| 📋 → 🧪 | Scaffold lands (UI shell or trait) but not production-complete |
| 🧪 → ✅ | Behavior wired end-to-end with tests or live vault proof |
| ✅ → 🗄 | Deprecated; ID **never reused** |
| 📋 → 🚫 | Explicit wontfix (close Roadmap row; optional Features note) |

- **`docs/features.md`** (later): ✅ / 🧪 / 🗄 rows  
- **`docs/roadmap.md`** (later): 📋 rows only  
- **`N-####`:** per-repo `/NF` counter. Optional UI tag `@N-####` (N3) maps 1:1 to that reservation, which points at one v4 Dewey ID (or a small explicit set listed on the `/NF` row).  
- **Batch stamps** `vYY.MM.DDbX` stay orthogonal (versioning doc); never embed in the Dewey ID.

---

## 4. Master code tree (statuses audited)

**IDE jump rule (later, after approval):** annotate Slint/Rust with `// @dewey DSK.<LLL>.<MMM>.<SSS>` — **not applied in this PR.**

### Layer 1: SHL — Shell Frame & Persistent Rails (Zones 1–3)

**DSK.SHL.HST — Window Host, M3 Tokens & Adaptive Shell**

- `DSK.SHL.HST.010.001` Base 4-zone Slint window frame & splitter geometry (✅) — `apps/central-shell/ui/shell.slint` Zones 1–4
- `DSK.SHL.HST.010.002` Material 3 surface & color tokens (`design-tokens.slint`) (✅) — `apps/central-shell/ui/design-tokens.slint`
- `DSK.SHL.HST.010.003` Typography & icon font loader (📋) — N1; no in-app font loader yet
- `MOB.SHL.HST.020.001` Screen_09 adaptive mobile bottom navigation bar (📋)
- `WIN.SHL.HST.030.001` Windows 11 native `.exe` build without WebView2 (✅) — `.github/workflows/win11-shell.yml`

**DSK.SHL.CHN — Zone 1: Channels Rail (~200px global switcher)**

- `DSK.SHL.CHN.010.001` Channels rail surface, subtle right border & collapse toggle (✅) — `shell.slint` ZONE 1
- `DSK.SHL.CHN.110.201` Global Pin 1: Master Command Center Dashboard button (📋)
- `DSK.SHL.CHN.120.201` Global Pin 2: Pepper HQ Agent Space button (📋)
- `DSK.SHL.CHN.210.101` Local Private Spaces list bound to `VecModel<UiSpace>` (✅) — `main.rs` `bind_snapshot_to_slint` spaces; `shell.slint` space rows
- `DSK.SHL.CHN.210.201` `select_space(space_id)` callback switching active vault partition (✅) — `main.rs` `on_select_space` → `UiIntent::SwitchSpace`
- `DSK.SHL.CHN.220.101` Joined Public Community Hubs list (generic third-party hubs) (📋) — no hub join UI yet
- `DSK.SHL.CHN.410.201` + New Space creation modal & UCAN root initialization (✅) — `shell.slint` new_space_modal; `UiIntent::CreateSpace`

**DSK.SHL.SPC — Zone 2: Space Sidebar (context-scoped navigation)**

- `DSK.SHL.SPC.010.001` Space sidebar container & active Space title header (✅)
- `DSK.SHL.SPC.110.201` Space Pin 1: Space Overview Dashboard button (📋)
- `DSK.SHL.SPC.210.101` Space Agents section: `system/agent` objects scoped to this Space (📋)
- `DSK.SHL.SPC.210.201` Click Space Agent → open Agent Chat + New Agent button (📋)
- `DSK.SHL.SPC.220.101` Object Types / Sets tree with live SQLite counts (✅) — types tree + `object_count` in shell/ui-bridge
- `DSK.SHL.SPC.220.201` Click Object Type → Query View + New Type popover (✅) — `UiIntent::CreateCustomType`; `new_type_modal`
- `DSK.SHL.SPC.230.101` Pinned Favorites, Saved Views & Installed Tool links (📋)
- `DSK.SHL.SPC.240.201` Trash / Bin: soft-delete, restore & permanent purge (📋) — delete object exists; no bin restore UI

**DSK.SHL.TOP — Zone 3: Topbar**

- `DSK.SHL.TOP.010.001` Sticky horizontal topbar layout (✅)
- `DSK.SHL.TOP.110.101` Breadcrumb trail & back/forward stack (🧪) — `breadcrumb_trail` property shown; not a full nav stack
- `DSK.SHL.TOP.120.101` Global command & i8 semantic vector search bar (📋) — `memory-vector` exists; no topbar search UX
- `DSK.SHL.TOP.130.201` Primary + New Object button in active Space (✅) — topbar + sidebar; `UiIntent::CreateObject`
- `DSK.SHL.TOP.140.401` Iroh P2P sync status pill & Share Object UCAN trigger (🧪) — share button + sync pill chrome; not full live peer health
- `DSK.SHL.TOP.150.201` [🤖 Ask Pepper] Co-Pilot Drawer toggle (Cmd+J) (📋)

**DSK.SHL.SET — Settings & Sovereign Vault Admin**

- `DSK.SHL.SET.210.201` Appearance, M3 accent theme & rail collapse preferences (📋) — tokens exist; no settings picker UX
- `DSK.SHL.SET.220.201` Ed25519 identity display & Reset / Wipe Local Vault (✅) — settings modal + `UiIntent::ResetVault` / `VaultManager::reset_vault`

### Layer 2: CVS — Core Workspace Canvas (Zone 4 modes)

**DSK.CVS.DSH — Dashboard Canvas Engine**

- `DSK.CVS.DSH.010.001` Responsive bento-grid dashboard canvas & widget slot router (📋)
- `DSK.CVS.DSH.110.201` + Add Widget & Customize Dashboard Layout toolbar (📋)
- `DSK.CVS.DSH.210.101` Global Master Command Center view (📋)
- `DSK.CVS.DSH.220.101` Space Overview Dashboard view (📋)
- `DSK.CVS.DSH.310.101` Built-in core widgets (QuickCapture, TodaySchedule, …) (📋)

**DSK.CVS.BLK — Block Editor Canvas**

- `DSK.CVS.BLK.010.001` Zone 4 Object Editor scroll container (✅)
- `DSK.CVS.BLK.110.201` Editable object title, icon & clickable Type badge mutation (✅) — `update_object_title`, `change_object_type`
- `DSK.CVS.BLK.120.101` Dynamic properties & relations header (`VecModel<UiProperty>`) (✅)
- `DSK.CVS.BLK.120.201` Inline property value editing & + Add Property schema popover (✅) — `update_object_property`, `add_property_to_object`
- `DSK.CVS.BLK.120.401` Per-property privacy lock toggle (✅) — `toggle_property_visibility`
- `DSK.CVS.BLK.210.301` Polymorphic block editor: Enter split + `/slash` kind conversion (✅) — `editor-block::update_block_text_or_slash`, `split_or_insert_block`  
  *(Review: propose split into separate FFF rows for split / merge / slash / reorder)*

**DSK.CVS.QRY — Core Query Views**

- `DSK.CVS.QRY.010.001` View tab switcher (Table | Kanban | Timeline | Gallery) (✅) — `shell.slint` view tabs
- `DSK.CVS.QRY.110.201` Dynamic filter, sort & group bar (✅) — `set_view_filter` / `status_filter` / `sort_descending`
- `DSK.CVS.QRY.210.201` TableView grid & inline cell editing (✅)
- `DSK.CVS.QRY.220.201` KanbanView status columns & card move (✅) — `MoveCardStatus`
- `DSK.CVS.QRY.230.201` TimelineView 24-hour schedule grid (✅) — timeline tab + TimeBlock controls
- `DSK.CVS.QRY.240.101` GalleryView card grid with CAS thumbnails (🧪) — gallery tab UI in shell; **no `ViewLayoutMode::Gallery` in `db-core`**
- `DSK.CVS.QRY.420.001` RadialClockPicker interactive analog time selector (🧪) — hour/duration quick controls; not full analog dial component

**DSK.CVS.SHR — Shared Data Audit Dashboard**

- `DSK.CVS.SHR.210.101` Outbound & inbound shared objects table grouped by Space (🧪) — shared_data tab lists grants; grouping labels are generic Spaces
- `DSK.CVS.SHR.210.401` 1-click Revoke Share invalidating UCAN (✅) — `revoke_share_grant` / `UiIntent::RevokeShareGrant`

**DSK.CVS.SCM — Schema, Types & Templates Manager**

- `DSK.CVS.SCM.210.201` Custom ObjectType & property schema designer (🧪) — `CreateCustomType` modal exists; not full Anytype-style inspector
- `DSK.CVS.SCM.220.201` Reusable Template (`system/template`) block-tree editor (📋)

### Layer 3: AGT — Pepper AI & Agent Spaces

**DSK.AGT.CMD / OBJ / DRW / ARB** — all (📋) (no Pepper HQ UI, agent chat, drawer, or conflict arbiter UI yet)

**DSK.AGT.RTR — Dual Inference Router (`crates/agent-pepper`)**

- `DSK.AGT.RTR.210.201` Routing between local GGUF and cloud API (🧪) — `DualInferenceRouter` + `DualInferenceBackend` trait + Gemini URL validator + **MockDualBackend in tests**; **no `llama-cpp-rs` / `rig-core` deps in `Cargo.toml`**

### Layer 4: MKT — Marketplace Storefront UI

- `DSK.MKT.STR.010.001` Marketplace overlay frame & search (🧪) — `extension_library_open` toggle only; no 4-tab storefront body
- Tab install flows (`THB`/`TPK`/`TTL`/`TPL` or source HUB/PCK/TOL/PLG) (📋)

### Layer 5: TOL — Installed Tools

All TOL.* rows (📋) — crates exist under `extensions/` but are not mounted in the shell marketplace UI.

### Layer 6: PCK — Installed Packs (first-party + third-party slots)

- `DSK.PCK.CRM.110.201` Sovereign CRM Pack (📋)
- `DSK.PCK.JRN.110.201` Second-Brain & Journaling Pack (📋)
- *(Third-party packs: register `MMM` when published — no pre-seeded brand packs.)*

### Layer 7: PLG — Installed Plugins & Connectors

- `DSK.PLG.BNK.610.201` Banking-Sync (📋)
- `DSK.PLG.GML.610.201` Gmail (📋)
- `DSK.PLG.GCL.610.201` Google Calendar (📋)
- `AND.PLG.NFC.410.401` Solana-NFC Hardware NTAG424 (🧪) — `extensions/hw-solana-nfc` + server verify path; no mobile shell
- `DSK.PLG.MED.610.201` Media-Automation IPC (📋)
- `DSK.PLG.ATP.610.201` Anytype MCP connector (🧪) — `extensions/conn-anytype-mcp` active client; not Extension Library UX

### Layer 8: HUB — Public Community Spaces / Hubs

- `DSK.HUB.CUS.010.401` Custom User-Hosted Hub join/host flow (📋)
- *(Third-party hubs: register `MMM` when published.)*

### Layer 9: ENG — Headless Rust Engines, QA & Ops

- `DSK.ENG.VLT.210.201` `crates/db-core` VaultManager, Automerge, compaction, SQLite WAL (✅)
- `DSK.ENG.SYN.210.401` `crates/db-sync` Ed25519, UCAN, Iroh QUIC P2P (✅) — `IrohP2pNode` + integration test
- `DSK.ENG.CAS.210.201` `crates/storage-cas` BLAKE3, <20KB thumbnailer, lazy fetch (✅)
- `DSK.ENG.VEC.210.101` `crates/memory-vector` i8 quantized SIMD search (✅)
- `DSK.ENG.XRT.210.201` `crates/ext-runtime` Wasmtime + IPC supervisor (✅)
- `SVR.ENG.SRV.010.201` `apps/server-node` Axum relay, CAS, intake, NTAG424 verify (🧪) — APIs + tests ✅; Docker Compose + cloudflared exist; **no Ugreen-specific integration**
- `DSK.ENG.QAH.010.101` Slint UI smoke harness & `@N-####` runner (📋)
- `BLD.ENG.OPS.010.101` Dewey YAML validator & features↔roadmap sync gate (📋)

### Status counts (audited tree above)

Counted from explicit `` `PPP.LLL.MMM.SSS.FFF` `` rows with a status emoji in §4:

| Status | Count |
|---|---|
| ✅ | **30** |
| 🧪 | **11** |
| 📋 | **28** |
| **Total IDs** | **69** |

Additional TOL / MKT tab / AGT CMD·OBJ·DRW·ARB work is still planned as layer groups without every FFF row expanded yet — those expand when Features/Roadmap are generated. Counts may rise when bundled rows (e.g. `CVS.BLK.210.301`) are split.

---

## 5. Old 2-letter → v4 remap (existing seeds)

| Old seed | v4 ID | Notes |
|---|---|---|
| `CT.DT.UI.001.001` Win11 4-zone shell | `DSK.SHL.HST.010.001` / `WIN.SHL.HST.030.001` | Split host vs Win packaging |
| `CT.DT.VT.001.001` VaultManager bootstrap | `DSK.ENG.VLT.210.201` | |
| `CT.DT.AG.001.001` Pepper agent crate | `DSK.AGT.RTR.210.201` | Router trait only → 🧪 |
| `CT.DT.SY.001.001` Iroh / UCAN | `DSK.ENG.SYN.210.401` | |
| `CT.CX.DV.001.001` Docs / Dewey ingest | `BLD.ENG.OPS.010.101` | Ops/docs gate |

Full remap YAML: `docs/taxonomy/v4-remap-from-v2.yaml`.

---

## 6. Files / registries (this PR)

| Path | Role |
|---|---|
| Store `docs/dewey-codes-draft.md` | This working canvas |
| Repo `docs/taxonomy/dewey-draft.md` | DRAFT mirror |
| `docs/taxonomy/v4-platforms.yaml` | PPP |
| `docs/taxonomy/v4-layers.yaml` | LLL |
| `docs/taxonomy/v4-modules.yaml` | MMM per layer |
| `docs/taxonomy/v4-sss-core.yaml` | Core UI SSS |
| `docs/taxonomy/v4-sss-mount.yaml` | Installed-module SSS |
| `docs/taxonomy/v4-fff.yaml` | FFF matrix |
| `docs/taxonomy/v4-remap-from-v2.yaml` | Old → v4 seeds |
| `docs/taxonomy/dewey.md` + 2-letter YAMLs | **Superseded by v4 draft** (kept for history) |

---

## 7. Review notes (for Joshua — branding closed)

### Resolved

1. **Branding (closed).** Third-party hubs/packs that do not exist yet (`HUB.SUB`/`AXM`/`TSH`, `PCK.EVT`/`POL`/`FRL`) are **removed**. `HUB` and `PCK` remain generic slots; `HUB.CUS`, `PCK.CRM`, `PCK.JRN` stay. Examples in the diagram and `CHN.220` / SHR grouping are generic. Third-party `MMM` codes register when published. Vault will not seed them.

### Still open — please answer

2. **`NOD` → `SVR`?** `NOD` reads like Node.js under the pure-Rust guardrail, and `ENG.SRV` already names the server module. Prefer platform code **`SVR`** for `apps/server-node` / Docker / NAS. OK to rename all `NOD.*` → `SVR.*`?

3. **MKT tab module codes.** Source reused layer codes `HUB`/`PCK`/`TOL`/`PLG` as MKT modules (positional parse works; grepping `DSK.MKT.HUB` vs `DSK.HUB.CUS` is noisy). Prefer distinct tab codes **`THB` / `TPK` / `TTL` / `TPL`** (draft proposal) or keep the reuse and document the exception?

4. **Matrix gaps.** Draft reserves core SSS **500–799** (a11y / perf / telemetry) and FFF **600–999** (deprecate / perf / i18n / telemetry). Accept these reserved meanings, or leave them blank-reserved with no semantics yet?

5. **Bundled rows — split?** Propose splitting at least:  
   - `CVS.BLK.210.301` → separate FFF for Enter-split, Backspace-merge, `/slash` convert, reorder  
   - `SHL.SET.220.201` → identity inspector vs wipe button  
   - Any future hub ACL bundles similarly  
   Approve split-now in the draft, or wait until Features.md generation?

6. **Gallery (`QRY.240`).** Shell has a Gallery tab; `ViewLayoutMode` in `crates/db-core/src/types.rs` has no `Gallery` variant. Add the enum (+ migrations) as a Roadmap prerequisite for promoting Gallery to ✅?

7. **AGT.RTR status.** Downgraded to 🧪 (trait + mock + Gemini URL checks only). Keep 🧪 until real `llama-cpp-rs` / `rig-core` (or chosen) backends land?

8. **SRV / Docker.** Downgraded to 🧪 (Axum APIs solid; no Ugreen-specific code). Drop “Ugreen” from the row title unless/until that NAS path exists?

9. **Regex.** Use `\b[A-Z]{3}\.[A-Z]{3}\.[A-Z]{3}\.\d{3}\.\d{3}(?:-\d{3})?\b` so `-III` incidents match. OK?

10. **`@dewey` annotations / Features+Roadmap overwrite.** Confirm these stay blocked until you approve this draft (current instruction: yes).
