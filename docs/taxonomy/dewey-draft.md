> **Repo mirror — v4 READY TO LOCK (awaiting sign-off).** Canonical canvas:
> `/cursor/stores/bc-bc8f80a3-a1e8-4eab-8054-75e72e55ceef/docs/dewey-codes-draft.md`.
> Do not overwrite Features/Roadmap or add `@dewey` annotations until Joshua signs off.


# Central Dewey Codes — Collaborative Spec (v4: 3-Letter Marketplace, Dashboard & Agent Edition)

> **Status: v4 — READY TO LOCK (awaiting sign-off)**  
> Grammar: `<PPP>.<LLL>.<MMM>.<SSS>.<FFF>[-III]`  
> Do **not** write `docs/features.md`, restructure `docs/roadmap.md`, touch Figma, or add `@dewey` annotations to code until Joshua signs off.  
> Working canvas: this store file. Repo mirror: `docs/taxonomy/dewey-draft.md` on `cursor/central-dev-cloud`.  
> Machine-readable registries: `docs/taxonomy/v4-*.yaml`.

**Core upgrades in v4:**

1. **3-letter mnemonic codes (`PPP.LLL.MMM`):** human-readable namespace for Tools, Packs, Plugins, Community Hubs.
2. **Dual-tier dashboards (`CVS.DSH`):** Global Master Command Center (Zone 1) and Space Overview Dashboards (Zone 2), plus bento widget injection from installed Tools/Packs.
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

- **Reduced collisions vs 2-letter:** COM = Community, SCM = Schema/Content Model, SYN = Sync, SYS = System. Marketplace tabs use distinct codes (`MKT.THB` / `TPK` / `TTL` / `TPL`) so they never collide with layers `HUB` / `PCK` / `TOL` / `PLG`.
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
| SVR | Headless server / Docker | `apps/server-node` Docker container, NAS stack, Cloudflared relay. |
| MCP | MCP surface | Model Context Protocol server/tool surface exposed to external or internal agents. |
| BLD | CI / build toolchain | Cargo workspace pipelines, Dewey linters, automated build runners. |

### 3.3 System layers (`LLL`) and their modules (`MMM`)

| Layer | Name | Module / region codes |
|---|---|---|
| SHL | Shell Frame (persistent rails) | HST Window Host & M3 Tokens · CHN Zone 1 Channels Rail · SPC Zone 2 Space Sidebar · TOP Zone 3 Topbar · SET Settings & Vault Admin |
| CVS | Core Canvas (Zone 4 modes) | DSH Dashboard Canvas · BLK Block Editor Canvas · QRY Query Views Engine · SHR Shared Data UCAN Ledger · SCM Schema, Types & Templates |
| AGT | Pepper AI & Agent Spaces | CMD Global Pepper HQ · OBJ Space-Scoped Agent Object View · DRW Co-Pilot Drawer · RTR Dual Model Router · ARB CRDT Conflict Arbiter |
| MKT | Marketplace Storefront UI | STR Storefront Frame · **THB** Tab 1 Hubs · **TPK** Tab 2 Packs · **TTL** Tab 3 Tools · **TPL** Tab 4 Plugins |
| TOL | Installed Tools (in-shell) | LDG Ledger-Finance · BIL Billbot · TIM Time-Engine · VOT Community-Engine Voting · CAL Finance & Tax Calculators |
| PCK | Installed Packs (templates) | CRM Sovereign CRM · JRN Second-Brain Journal · *(third-party pack `MMM` codes registered when published)* |
| PLG | Installed Plugins (bridges) | BNK Banking-Sync · GML Gmail · GCL Google Calendar · NFC Solana-NFC · MED Media-Automation · ATP Anytype MCP |
| HUB | Public Community Spaces | CUS Custom User-Hosted Hub · *(third-party hub `MMM` codes registered when published)* |
| ENG | Headless Rust Engines & Ops | VLT Vault Core · SYN P2P Sync & UCAN · CAS Media · VEC Vector Store · XRT Wasm/IPC Host · SRV Server/NAS Node · QAH Smoke QA · OPS DevOps & Docs |

### 3.4 Faceted `SSS` and `FFF` matrices

#### Core UI `SSS` matrix (layers SHL, CVS, AGT, MKT)

| SSS | Universal component role |
|---|---|
| 000–099 | Region frame & router |
| 100–199 | Headers, pins & toolbars |
| 200–299 | Primary canvas / lists / grids |
| 300–399 | Cards, widgets, rows & leaf items |
| 400–499 | Modals, popovers & pickers |
| 500–599 | **Reserved:** accessibility / i18n chrome, focus traps, ARIA-equivalent labels |
| 600–699 | **Reserved:** UI performance instrumentation (FPS, query latency badges) |
| 700–799 | **Reserved:** telemetry / diagnostics panels (non-user-facing debug) |
| 800–899 | Preferences & layout memory |
| 900–999 | Empty, loading & error states |

#### Installed module `SSS` shell-mount matrix (layers TOL, PCK, PLG, HUB)

| SSS | Where it mounts in the Central shell |
|---|---|
| 000–099 | Manifest & lifecycle |
| 100–199 | Schema & object injections (CVS.SCM mount) |
| 200–299 | Zone 4 full canvas views (CVS.QRY mount) |
| 300–349 | Dashboard bento widgets (CVS.DSH mount) |
| 350–399 | Rail, topbar & editor slash widgets (SHL / CVS.BLK mount) |
| 400–499 | Modals, setup wizards & hardware flows |
| 500–599 | Pepper AI & scoped agent hooks (AGT mount) |
| 600–699 | Background sync, webhook & relay rules (ENG mount) |
| 700–799 | **Reserved:** deprecation / migration shims |
| 800–999 | **Reserved:** future mount points |

#### Universal `FFF` matrix (implementation grain)

| FFF | Implementation layer |
|---|---|
| 001–099 | Wireframe & visuals |
| 100–199 | Read & query binding |
| 200–299 | Write & CRUD callbacks |
| 300–399 | Micro-interactions (keys, DnD, focus) |
| 400–499 | Privacy & UCAN sync |
| 500–599 | Agent / MCP hooks |
| 600–699 | **Reserved:** deprecation / remove / migrate |
| 700–799 | **Reserved:** performance / caching |
| 800–899 | **Reserved:** i18n / a11y |
| 900–999 | **Reserved:** telemetry / analytics opt-in |

### 3.5 Lifecycle (Features ↔ Roadmap)

| Transition | Meaning |
|---|---|
| 📋 → 🧪 | Scaffold lands (UI shell or trait) but not production-complete |
| 🧪 → ✅ | Behavior wired end-to-end with tests or live vault proof |
| ✅ → 🗄 | Deprecated; ID **never reused** |
| 📋 → 🚫 | Explicit wontfix |

- **`docs/features.md`** (later, after sign-off): ✅ / 🧪 / 🗄 rows  
- **`docs/roadmap.md`** (later, after sign-off): 📋 rows only  
- **`N-####`:** per-repo `/NF` counter. Optional UI tag `@N-####` (N3) maps 1:1 to that reservation → one v4 Dewey ID (or a small explicit set on the `/NF` row).  
- **Batch stamps** `vYY.MM.DDbX` stay orthogonal; never embed in the Dewey ID.

---

## 4. Master code tree (statuses audited)

**IDE jump rule (later, after sign-off):** annotate Slint/Rust with `// @dewey DSK.<LLL>.<MMM>.<SSS>` — **not applied in this PR.**

### Layer 1: SHL — Shell Frame & Persistent Rails (Zones 1–3)

**DSK.SHL.HST — Window Host, M3 Tokens & Adaptive Shell**

- `DSK.SHL.HST.010.001` Base 4-zone Slint window frame & splitter geometry (✅) — `apps/central-shell/ui/shell.slint` Zones 1–4
- `DSK.SHL.HST.010.002` Material 3 surface & color tokens (`design-tokens.slint`) (✅) — `apps/central-shell/ui/design-tokens.slint`
- `DSK.SHL.HST.010.003` Typography & icon font loader (📋) — N1; no in-app font loader yet
- `MOB.SHL.HST.020.001` Screen_09 adaptive mobile bottom navigation bar (📋)
- `WIN.SHL.HST.030.001` Windows 11 native `.exe` build without WebView2 (✅) — `.github/workflows/win11-shell.yml`

**DSK.SHL.CHN — Zone 1: Channels Rail**

- `DSK.SHL.CHN.010.001` Channels rail surface, subtle right border & collapse toggle (✅) — `shell.slint` ZONE 1
- `DSK.SHL.CHN.110.201` Global Pin 1: Master Command Center Dashboard button (📋)
- `DSK.SHL.CHN.120.201` Global Pin 2: Pepper HQ Agent Space button (📋)
- `DSK.SHL.CHN.210.101` Local Spaces list bound to `VecModel<UiSpace>` (✅) — `main.rs` bind spaces
- `DSK.SHL.CHN.210.201` `select_space(space_id)` switching active vault partition (✅) — `UiIntent::SwitchSpace`
- `DSK.SHL.CHN.220.101` Joined Public Community Hubs list (generic third-party) (📋)
- `DSK.SHL.CHN.410.201` + New Space creation modal & UCAN root initialization (✅) — `UiIntent::CreateSpace`

**DSK.SHL.SPC — Zone 2: Space Sidebar**

- `DSK.SHL.SPC.010.001` Space sidebar container & active Space title header (✅)
- `DSK.SHL.SPC.110.201` Space Pin 1: Space Overview Dashboard button (📋)
- `DSK.SHL.SPC.210.101` Space Agents section listing `system/agent` objects (📋)
- `DSK.SHL.SPC.210.201` Click Space Agent → open Agent Chat (`DSK.AGT.OBJ`) (📋)
- `DSK.SHL.SPC.210.202` + New Agent button in Space Agents section (📋)
- `DSK.SHL.SPC.220.101` Object Types / Sets tree with live SQLite counts (✅)
- `DSK.SHL.SPC.220.201` Click Object Type → route Zone 4 to Query View (✅)
- `DSK.SHL.SPC.220.202` + New Type popover / custom type creation (✅) — `UiIntent::CreateCustomType`
- `DSK.SHL.SPC.230.101` Pinned Favorites list (📋)
- `DSK.SHL.SPC.230.102` Saved Views nav links (📋)
- `DSK.SHL.SPC.230.103` Installed Tool shortcut links (📋)
- `DSK.SHL.SPC.240.201` Trash / Bin soft-delete list (📋)
- `DSK.SHL.SPC.240.202` Restore from Bin (📋)
- `DSK.SHL.SPC.240.203` Permanent purge from Bin (📋)

**DSK.SHL.TOP — Zone 3: Topbar**

- `DSK.SHL.TOP.010.001` Sticky horizontal topbar layout (✅)
- `DSK.SHL.TOP.110.101` Breadcrumb trail display (🧪) — `breadcrumb_trail` property
- `DSK.SHL.TOP.110.102` Back / forward navigation stack (📋)
- `DSK.SHL.TOP.120.101` Global command & i8 semantic vector search bar (📋)
- `DSK.SHL.TOP.130.201` Primary + New Object button (✅) — `UiIntent::CreateObject`
- `DSK.SHL.TOP.140.101` Iroh P2P sync status pill (🧪) — chrome present; not full live peer health
- `DSK.SHL.TOP.140.401` Share Object UCAN context trigger (🧪) — share button; placeholder target space
- `DSK.SHL.TOP.150.201` [🤖 Ask Pepper] Co-Pilot Drawer toggle (Cmd+J) (📋)

**DSK.SHL.SET — Settings & Vault Admin**

- `DSK.SHL.SET.210.201` Appearance / M3 accent theme preferences (📋)
- `DSK.SHL.SET.210.202` Rail collapse preferences (📋)
- `DSK.SHL.SET.220.101` Ed25519 identity / profile display (🧪) — `profile_username` in settings modal; not a full key inspector
- `DSK.SHL.SET.220.201` Reset / Wipe Local Vault button (✅) — `UiIntent::ResetVault` / `VaultManager::reset_vault`

### Layer 2: CVS — Core Workspace Canvas (Zone 4 modes)

**DSK.CVS.DSH — Dashboard Canvas Engine**

- `DSK.CVS.DSH.010.001` Responsive bento-grid dashboard canvas & widget slot router (📋)
- `DSK.CVS.DSH.110.201` + Add Widget toolbar (📋)
- `DSK.CVS.DSH.110.202` Customize Dashboard Layout (📋)
- `DSK.CVS.DSH.210.101` Global Master Command Center view (📋)
- `DSK.CVS.DSH.220.101` Space Overview Dashboard view (📋)
- `DSK.CVS.DSH.310.101` Built-in widget: QuickCaptureCard (📋)
- `DSK.CVS.DSH.310.102` Built-in widget: TodayScheduleCard (📋)
- `DSK.CVS.DSH.310.103` Built-in widget: PinnedObjectsCard (📋)
- `DSK.CVS.DSH.310.104` Built-in widget: StorageHealthCard (📋)

**DSK.CVS.BLK — Block Editor Canvas**

- `DSK.CVS.BLK.010.001` Zone 4 Object Editor scroll container (✅)
- `DSK.CVS.BLK.110.201` Editable object title (✅) — `update_object_title`
- `DSK.CVS.BLK.110.202` Object icon picker (📋)
- `DSK.CVS.BLK.110.203` Clickable Type badge mutation (✅) — `change_object_type`
- `DSK.CVS.BLK.120.101` Dynamic properties & relations header (✅)
- `DSK.CVS.BLK.120.201` Inline property value editing (✅) — `update_object_property`
- `DSK.CVS.BLK.120.202` + Add Property schema popover (✅) — `add_property_to_object`
- `DSK.CVS.BLK.120.401` Per-property privacy lock toggle (✅) — `toggle_property_visibility`
- `DSK.CVS.BLK.210.301` Enter key → split / insert block (✅) — `split_or_insert_block` / `editor-block::split_or_insert_after`
- `DSK.CVS.BLK.210.302` Backspace at offset 0 → merge into previous block (🧪) — `MergeEditorBlock` + `editor-block::merge` exist; **not wired in `central-shell`**
- `DSK.CVS.BLK.210.303` `/slash` command kind conversion (`/h1`, `/todo`, `/code`, `/embed`) (✅) — `update_block_text_or_slash`
- `DSK.CVS.BLK.210.304` Block reorder up / down (✅) — `reorder_block` in shell
- `DSK.CVS.BLK.210.305` Delete empty / selected block (✅) — `delete_block`

**DSK.CVS.QRY — Core Query Views**

- `DSK.CVS.QRY.010.001` View tab switcher chrome (Table | Kanban | Timeline | Gallery) (✅)
- `DSK.CVS.QRY.010.201` + New View button (📋)
- `DSK.CVS.QRY.110.201` Status filter bar (✅) — `set_view_filter` / `status_filter`
- `DSK.CVS.QRY.110.202` Sort ascending / descending toggle (✅) — `sort_descending`
- `DSK.CVS.QRY.110.203` Group-by control (📋)
- `DSK.CVS.QRY.210.201` TableView spreadsheet grid (✅)
- `DSK.CVS.QRY.210.202` Table inline cell / title editing (✅)
- `DSK.CVS.QRY.220.201` KanbanView status columns (✅)
- `DSK.CVS.QRY.220.202` Kanban card move → status callback (✅) — `MoveCardStatus`
- `DSK.CVS.QRY.230.201` TimelineView 24-hour schedule grid (✅)
- `DSK.CVS.QRY.240.101` GalleryView visual card grid UI (🧪) — gallery tab in `shell.slint`
- `DSK.CVS.QRY.240.201` **Prerequisite:** add `ViewLayoutMode::Gallery` to `db-core` + indexer/migration (📋) — **strict gate before Gallery → ✅**; no code in this PR
- `DSK.CVS.QRY.240.102` Gallery CAS thumbnail binding (<20KB) (📋) — depends on `.240.201`
- `DSK.CVS.QRY.420.001` RadialClockPicker analog dial (🧪) — hour/duration quick controls only; not full analog component

**DSK.CVS.SHR — Shared Data Audit Dashboard**

- `DSK.CVS.SHR.210.101` Outbound shared objects table (🧪) — shared_data tab
- `DSK.CVS.SHR.210.102` Inbound shared objects table (📋)
- `DSK.CVS.SHR.210.103` Group grants by Space (generic labels) (🧪)
- `DSK.CVS.SHR.210.401` 1-click Revoke Share (✅) — `UiIntent::RevokeShareGrant`

**DSK.CVS.SCM — Schema, Types & Templates Manager**

- `DSK.CVS.SCM.210.201` Custom ObjectType creation (🧪) — `CreateCustomType` modal; not full inspector
- `DSK.CVS.SCM.210.202` Property schema designer / type inspector (📋)
- `DSK.CVS.SCM.220.201` Reusable Template (`system/template`) block-tree editor (📋)
- `DSK.CVS.SCM.220.202` Apply template to new object (📋)

### Layer 3: AGT — Pepper AI & Agent Spaces

**DSK.AGT.CMD — Global Pepper HQ**

- `DSK.AGT.CMD.210.201` Multi-agent command center UI (📋)
- `DSK.AGT.CMD.210.202` Background task monitor (📋)
- `DSK.AGT.CMD.210.203` Procedural memory browser (📋)
- `DSK.AGT.CMD.310.201` Local GGUF model downloader & manager (📋)

**DSK.AGT.OBJ — Space-Scoped Agent Object View**

- `DSK.AGT.OBJ.110.401` Agent header: system prompt editor (📋)
- `DSK.AGT.OBJ.110.402` Temperature & routing controls (📋)
- `DSK.AGT.OBJ.110.403` Scoped Space memory lock (📋)
- `DSK.AGT.OBJ.110.404` MCP tool grant checkboxes (📋)
- `DSK.AGT.OBJ.210.501` Persistent conversation thread UI (📋)
- `DSK.AGT.OBJ.210.502` Agent-to-agent query hooks (📋)

**DSK.AGT.DRW — Co-Pilot Drawer**

- `DSK.AGT.DRW.010.001` Collapsible right-hand split drawer chrome (📋)
- `DSK.AGT.DRW.210.501` Context-aware chat grounded on open ObjectDoc / View (📋)

**DSK.AGT.RTR — Dual Inference Router (`crates/agent-pepper`)**

- `DSK.AGT.RTR.210.201` Route between local GGUF and cloud API (🧪) — `DualInferenceRouter` + trait + Gemini URL validator + MockDualBackend; **no `llama-cpp-rs` / `rig-core` deps**

**DSK.AGT.ARB — CRDT Conflict Arbiter**

- `DSK.AGT.ARB.410.501` Interactive merge / pick-winner card for `MultiValueConflict` (📋)

### Layer 4: MKT — Marketplace Storefront UI

- `DSK.MKT.STR.010.001` Marketplace overlay frame (🧪) — `extension_library_open` toggle only
- `DSK.MKT.STR.110.101` Marketplace search field (📋)
- `DSK.MKT.THB.210.201` Tab 1: browse & join Community Hubs (📋)
- `DSK.MKT.TPK.210.201` Tab 2: preview & inject `.pack` templates (📋)
- `DSK.MKT.TTL.210.201` Tab 3: install / uninstall in-shell Tools (📋)
- `DSK.MKT.TPL.210.201` Tab 4: install Plugins / connectors (📋)

### Layer 5: TOL — Installed Tools

- `DSK.TOL.LDG.010.201` Ledger-Finance manifest & Space activation (📋)
- `DSK.TOL.LDG.110.201` Inject Transaction / BudgetAccount / Receipt schemas (📋)
- `DSK.TOL.LDG.210.201` Mount DoubleEntryLedger view (📋)
- `DSK.TOL.LDG.220.201` Mount ReceiptInspector view (📋)
- `DSK.TOL.LDG.310.101` NetWorth / Budget bento card (📋)
- `DSK.TOL.LDG.510.501` Register `categorize_transactions` MCP tool (📋)
- `DSK.TOL.BIL.110.201` Inject Invoice schemas (📋)
- `DSK.TOL.BIL.210.201` Mount InvoicePreview / billing board (📋)
- `DSK.TOL.BIL.310.101` Unpaid Invoices bento widget (📋)
- `DSK.TOL.BIL.350.201` `/invoice` slash-embed (📋)
- `DSK.TOL.BIL.510.501` Register `generate_invoice` MCP tool (📋)
- `DSK.TOL.TIM.110.201` Inject TimeBlock schema (📋)
- `DSK.TOL.TIM.210.201` Mount auto-scheduler into TimelineView (📋)
- `DSK.TOL.TIM.310.101` Active Billable Timer bento widget (📋)
- `DSK.TOL.TIM.350.201` Compact timer pill in Topbar (📋)
- `DSK.TOL.VOT.110.201` Inject VotingTopic schemas (📋)
- `DSK.TOL.VOT.210.201` Mount TopicVoting / Roadmap Board (📋)
- `DSK.TOL.VOT.310.101` Top Active Polls bento card (📋)
- `DSK.TOL.CAL.310.201` Compound-interest / 1099 tax estimator widget (📋)

### Layer 6: PCK — Installed Packs

- `DSK.PCK.CRM.110.201` Sovereign CRM Pack schema + pipeline injection (📋)
- `DSK.PCK.JRN.110.201` Second-Brain Journal Pack templates (📋)

### Layer 7: PLG — Installed Plugins & Connectors

- `DSK.PLG.BNK.610.201` Banking-Sync encrypted setup & ingestion (📋)
- `DSK.PLG.GML.610.201` Gmail Wasm OAuth/IMAP ingestion (📋)
- `DSK.PLG.GCL.610.201` Google Calendar ↔ TimeBlock sync (📋)
- `AND.PLG.NFC.410.401` NTAG424 tag tap verification (🧪) — `hw-solana-nfc` + server verify; no mobile shell
- `DSK.PLG.MED.610.201` Media-Automation IPC (DaVinci/OBS) (📋)
- `DSK.PLG.ATP.610.201` Anytype MCP connector client (🧪) — `conn-anytype-mcp`; not Extension Library UX

### Layer 8: HUB — Public Community Spaces / Hubs

- `DSK.HUB.CUS.010.401` Custom User-Hosted Hub join/host flow (📋)

### Layer 9: ENG — Headless Rust Engines, QA & Ops

- `DSK.ENG.VLT.210.201` `crates/db-core` VaultManager, Automerge, compaction, SQLite WAL (✅)
- `DSK.ENG.SYN.210.401` `crates/db-sync` Ed25519, UCAN, Iroh QUIC P2P (✅)
- `DSK.ENG.CAS.210.201` `crates/storage-cas` BLAKE3, thumbnailer, lazy fetch (✅)
- `DSK.ENG.VEC.210.101` `crates/memory-vector` i8 quantized SIMD search (✅)
- `DSK.ENG.XRT.210.201` `crates/ext-runtime` Wasmtime + IPC supervisor (✅)
- `SVR.ENG.SRV.010.201` Headless Docker / NAS Server Node — Axum relay, CAS, intake, NTAG424 verify (🧪) — APIs + tests ✅; `Dockerfile` + `docker-compose.nas.yml` + cloudflared present
- `DSK.ENG.QAH.010.101` Slint UI smoke harness & `@N-####` runner (📋)
- `BLD.ENG.OPS.010.101` Dewey YAML validator & features↔roadmap sync gate (📋)

### Status counts (audited tree above)

Counted from explicit `` `PPP.LLL.MMM.SSS.FFF` `` rows with a status emoji in §4:

| Status | Count |
|---|---|
| ✅ | **36** |
| 🧪 | **14** |
| 📋 | **72** |
| **Total IDs** | **122** |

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

## 6. Files / registries

| Path | Role |
|---|---|
| Store `docs/dewey-codes-draft.md` | This working canvas |
| Repo `docs/taxonomy/dewey-draft.md` | Mirror (READY TO LOCK) |
| `docs/taxonomy/v4-platforms.yaml` | PPP (includes `SVR`) |
| `docs/taxonomy/v4-layers.yaml` | LLL |
| `docs/taxonomy/v4-modules.yaml` | MMM per layer (`MKT.THB/TPK/TTL/TPL`) |
| `docs/taxonomy/v4-sss-core.yaml` | Core UI SSS (reserved 500–799) |
| `docs/taxonomy/v4-sss-mount.yaml` | Installed-module SSS |
| `docs/taxonomy/v4-fff.yaml` | FFF matrix (reserved 600–999) |
| `docs/taxonomy/v4-remap-from-v2.yaml` | Old → v4 seeds |
| `docs/taxonomy/dewey.md` + 2-letter YAMLs | Superseded (kept for history) |

---

## 7. Decisions log (closed)

| # | Decision | Outcome |
|---|---|---|
| B | Branding | Non-existent hubs/packs removed; `HUB`/`PCK` generic; `HUB.CUS`, `PCK.CRM`/`JRN` stay; third-party `MMM` on publish |
| 1 | Platform `NOD` | Renamed to **`SVR`** everywhere |
| 2 | MKT tab codes | **`THB` / `TPK` / `TTL` / `TPL`** (distinct from layers) |
| 3 | Reserved ranges | SSS **500–799** and FFF **600–999** accepted as written |
| 4 | Bundled rows | Split now — one ID per feature with audited status |
| 5 | Gallery | Stays **🧪**; prerequisite `DSK.CVS.QRY.240.201` (`ViewLayoutMode::Gallery` + migration) is **📋**; no code yet |
| 6 | `AGT.RTR` | Stays **🧪** |
| 7 | Server title | **Headless Docker / NAS Server Node** (no Ugreen) |
| 8 | Grep regex | `\b[A-Z]{3}\.[A-Z]{3}\.[A-Z]{3}\.\d{3}\.\d{3}(?:-\d{3})?\b` |
| 9 | Features / Roadmap / `@dewey` / Figma | **Blocked until sign-off** |

**Awaiting:** Joshua’s final sign-off to lock v4 and authorize Features/Roadmap generation.
