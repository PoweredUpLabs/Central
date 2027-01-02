> **Repo mirror — v4 LOCKED (codes + promotion rule).** Canonical canvas:
> `/cursor/stores/bc-bc8f80a3-a1e8-4eab-8054-75e72e55ceef/docs/dewey-codes-draft.md`.
> Grammar `<LLL>.<MMM>.<CCC>.<III>.<PPP>`; statuses 📋 until **passing Rust test + review**. See `docs/sprint-plan.md`.

**Version: 10.0.6**

### Workflow

1. **`dewey.md` is the canonical index.** It is versioned at **10.0.6** (paired with `dewey-proposed.md` **10.0.6**). Semver applies from here: **MAJOR** when an established code breaks, **MINOR** for additions, **PATCH** for fixes and clarifications.
2a. **Dewey changelog.** Every change to a code (added, renamed, moved, retired, dropped) is also listed in [`CHANGELOG.md`](CHANGELOG.md) in this folder, in the same commit. No Dewey change lands without a row there.
2. **`dewey-proposed.md` is the inbox for the next version.** It holds only changes that still need a decision, marked **(proposed)**, and is empty right after a version closes. Older decisions stay there as the record.
2b. **Where a code counts as documented.** User interface parts, module names and changed codes are listed here. Feature codes from the plan are listed in `docs/roadmap.md` or `docs/sprint-plan.md` and are not copied here. A code used in the app or in the Figma library must be in one of these three files (`dev_ops_010_101` checks the app code).
3. **Promotion:** **new codes** need no approval (Powerline, 2026-12-27): check for a clash, then add them here. Stop for Powerline only on a conflict you can't easily decide. Every **other** change (rename, move, retirement) still needs **Powerline’s explicit approval**. On any change here, bump `dewey.md` per semver, add a changelog entry in **both** files, remove or mark the entry promoted in the proposed file, and mirror the change in the Figma Team Library Dewey index ([`AGENTS.md`](../../AGENTS.md) §6 parity).
4. **Code-reuse rule (Joshua, 2026-12-12):** A product concept uses the **same three-letter `MMM` mnemonic** whether it appears as a **layer** or a **module** on another layer, always with the full qualified prefix (`PCK.*` vs `HUB.PCK`). Canonical examples: **`TMP`** = templates, **`PCK`** = packs, **`PLG`** = plugins (layer **`PLG`** incl. connector subtype), **`TOL`** = tools (layer **`TOL`**; hub **`HUB.TOL`**), **`LYT`** = layouts. **`TPL`** and **`TUL`** retired. New **(proposed)** codes MUST follow this; renames to **established** codes require semver **MAJOR** and Powerline approval. Marketplace tabs are not modules: they are `CCC` values under **`EXT.MKT`** (8.0.0).
4b. **Plain names (Powerline, 2026-12-29):** write the plain name beside every layer, module and code, in this file, the other taxonomy files and the Figma Dewey index and tags, for example `EXT.MGR` (Extensions: manager). Code identifiers never change to carry names.
5. **Strict Marketplace tab scoping (Joshua, 2026-12-12):** Each adopted **`EXT.MKT`** tab lists **one extension kind only** — no mixed-type chips, filters, or install rows. **Hubs** (`EXT.MKT.211`) = hubs only · **Packs** (`.212`) = packs only · **Templates** (`.217`) = templates only *(deferred)* · **Plugins** (`.213`) = plugins only (connector-subtype **`PLG.*`** stays) · **Tools** (`.214`) = tools only. **`EXT.MKT.010` / `.110`** = storefront chrome/search *(frame, not a type tab)*. Remaining cross-type UI → `dewey-proposed.md` § Strict tab scoping audit.

### Semantic versioning (this document)

- **MAJOR**: an established code breaks, meaning an existing code's meaning or address changes so that existing references break.
- **MINOR**: codes are added without breaking anything (new codes, types or layers).
- **PATCH**: fixes and clarifications.

From here on, version bumps on this document follow the rules above. (`v4-*.yaml` `schemaVersion: 4` names the Dewey **grammar** generation, not this file’s semver.)

# Central Dewey index — Collaborative Spec (v4: 3-Letter Extensions, Dashboard & Agent Edition)

> **Status: v4 — LOCKED codes; statuses reset**  
> Grammar: `<LLL>.<MMM>.<CCC>.<III>.<PPP>[-NNN]` is **locked** (platform trailing; `COR` for shared core). Segment labels **CCC** (component) and **III** (implementation); numeric codes in IDs are unchanged.  
> All feature statuses are **📋** until a **passing Rust test + review** promotes them to Features.  
> Do **not** write `@dewey` annotations until the sprint that introduces them.  
> Working canvas: this store file. Repo mirror: `docs/taxonomy/dewey.md`.  
> Roadmap: `docs/roadmap.md` · Features: `docs/features.md` · Sprint plan: `docs/sprint-plan.md`.

**Core upgrades in v4:**

1. **3-letter mnemonic codes (`PPP.LLL.MMM`):** human-readable namespace for Tools, Packs, Plugins, Community Hubs.
2. **Dual-tier dashboards (`SHL.BNT`):** Home (Zone 1) and Space Overview Dashboards (Zone 2), plus bento injection from installed Tools/Packs.
3. **Tri-surface AI agents (`AGT`):** Agents Central (Zone 1), Space-scoped Agent objects (Zone 2), slide-over Co-Pilot Drawer (Zone 3 toggle).

Statuses in §4 were **audited against the live repo** (2026-10-24). Evidence paths are one-liners. Legend: ✅ implemented · 🧪 partial/scaffold · 📋 planned.

---

## 1. Architectural recommendation: where the AI agent and dashboards live

Central separates global identity from isolated UCAN-scoped Spaces, so both the Dashboard and the AI Agent (Central agent) use a two-tier architecture across Zone 1 (Channel Rail) and Zone 2 (Space Sidebar), rendering their interactive interfaces inside Zone 4 (Main Canvas) or a slide-over split drawer.

```text
┌───────────────────┬──────────────────────┬───────────────────────────────────────────┐
│ ZONE 1: CHANNELS  │ ZONE 2: BENTOS      │ ZONE 3: TOPBAR               [🤖 Co-Pilot]│
│ (Global Macro)    │ (Active Space Scope) ├───────────────────────────────────────────┤
│                   │                      │ ZONE 4: MAIN WORKSPACE CANVAS             │
│ [🏠 Command]      │ [📊 Space Dashboard] │                                           │
│ [🤖 Agents Central]    │                      │  Renders whichever mode is selected:      │
│ ───────────────── │ ▾ SPACE AGENTS       │  • Home Dashboard                         │
│ ▾ MY SPACES       │   🤖 Space Agent A   │  • Space Overview Dashboard (Bento Grid)  │
│  🔒 Personal      │   🤖 Space Agent B   │  • Agents Central / Space Agent Chat        │
│  💼 Work Space    │                      │  • Block Editor (Object Page)             │
│                   │ ▾ OBJECT TYPES       │  • Query Views (Table / Kanban / Timeline)│
│ ▾ COMMUNITY HUBS  │   ✅ Tasks (12)      │                                           │
│  🌐 Joined Hub    │   📄 Notes (48)      │                                           │
│  🏛️ Custom Hub    │   🧾 Invoices (4)    │                                           │
└───────────────────┴──────────────────────┴───────────────────────────────────────────┘
```

### A. Dashboards: both rails (macro vs scoped)

- **Home Dashboard → top of Dock (SHL.DOK).** Pinned permanently at the top of Zone 1 above the Spaces list. Renders a cross-workspace morning briefing in Zone 4: aggregated high-priority tasks, pending CRDT property collisions, local vs cloud AI status, and a global timeline across personal and work spaces.
- **Scoped Space Overview Dashboard → top of left side rail (SHL.RAL).** First item in Zone 2 for the selected Space. Renders a customizable Bento-grid dashboard in Zone 4 scoped strictly to that Space's objects and installed tools (e.g. a finance Space shows unpaid-invoice and timer bentos from installed Tools).

### B. AI agent: three access points

Agents are both a global orchestrator ("Jarvis" / Central agent) and first-class database objects (`system/agent`) with UCAN-scoped memory.

1. **Agents Central Space → pinned on Dock (SHL.DOK)**, directly below Home. Dedicated AI command environment: multi-agent workflows, procedural memory notes, local GGUF model downloads, MCP server permissions.
2. **Space-scoped Agent objects → left side rail (SHL.RAL)**, a Space Agents section right above Object Types. Custom agents created or installed via Packs. Clicking one opens chat in Zone 4 with RAG vector memory and tool permissions cryptographically restricted to that single Space.
3. **Contextual Co-Pilot Drawer → Topbar toggle (SHL.TOP).** `[🤖 Ask Central Agent]` button or Cmd+J slides open a narrow right-hand Agents Central chat panel (AGT.CMD.010.001) preloaded with the active object's context.

---

## 2. Why 3-letter codes (`<LLL>.<MMM>.<CCC>.<III>.<PPP>`)

- **Code-reuse (Joshua, 2026-12-12):** **`MMM`** is stable per concept across layer and module, e.g. **`PCK`** on layer **`PCK`** and hub module **`HUB.PCK`**; **`PLG`** plugins on layer **`PLG`**; **`TMP`** templates on **`HUB.TMP`**. Marketplace tabs are `CCC` values under **`EXT.MKT`** (8.0.0). Retired **`MKT.THB`** / **`MKT.TPK`** / **`MKT.TPL`** → `v4-remap-from-v2.yaml`. **`MKT.TTL`** retired (#213).
- **Extensions growth:** 26³ = 17,576 three-letter combos; every Tool, Pack, Plugin, Hub gets a clean mnemonic when published (e.g. BIL Billbot, LDG Ledger, TIM Time-Engine).
- **Strict grep (with optional incident):**  
  `\b[A-Z]{3}\.(?:[A-Z]{3}|X\d{4})\.\d{3}\.\d{3}\.[A-Z]{3}(?:-\d{3})?\b`

**Third-party registration:** Third-party Hubs and Packs get their `MMM` codes registered in the taxonomy when they are published. First-party product code stays Central-only; the vault does not seed third-party hubs or packs.

---

## 3. Spec v4 grammar

### 3.1 The 5-part grammar

```text
<LLL>.<MMM>.<CCC>.<III>.<PPP>[-NNN]
```

| Pos | Segment | Format | Role & rule |
|---|---|---|---|
| 1 | LLL | 3 letters | System layer: one of 11 layers: SHL (Shell), CVS (Canvas), AGT (Agent), EXT (Extensions), TOL (Tools), PCK (Packs), PLG (Plugins), HUB (Community Hub), APP (Applications), ENG (Engines), DEV (Dev Tooling). |
| 2 | MMM | 3 letters (first-party) or `X` + 4 digits (third-party, registry-assigned) | Region or module ID: UI zone, canvas mode, installed Tool/Pack/Plugin/Hub, or Rust crate. |
| 3 | CCC | 3 digits | Component / shell mount point: faceted hundreds digit for component role (core UI) or shell mount point (installed modules). |
| 4 | III | 3 digits | Implementation layer: 0xx wireframe, 1xx read/query, 2xx write/CRUD, 3xx micro-UX/keys, 4xx privacy/UCAN, 5xx agent/MCP hook. |
| 5 | PPP | 3 letters | Platform target (**trailing**). Desktop shell/screens use `DSK`; shared Rust core uses `COR`; see §3.2. |
| — | `-NNN` | optional | Incident suffix (`-001`, …); label only (does not change the implementation **III** segment). |

### 3.2 Platform codes (`PPP`) — trailing segment

Platform is the **last** segment of a feature ID. It is not the product namespace prefix.

| Code | Target platform | When to use |
|---|---|---|
| COR | Shared Rust core | Headless crates used by Desktop, Mobile, Web, and Docker (`ENG.VLT` / `SYN` / `CAS` / `EXH`, plus `AGT.RTR` and `AGT.VEC`). Not shell screens. |
| DSK | Desktop shell & screens | Desktop Slint shell, zones, canvas screens, and desktop-only UI chrome. **Not** shared backend crates. |
| WIN | Windows 11 native | Only Windows-specific `.exe` packaging, Win32 DPI scaling, OS file-association hooks. |
| MAC | macOS native | Only macOS Metal window chrome, `.dmg`/notarization, Apple Keychain hooks. |
| LNX | Linux native | Only Linux Wayland/X11, AppImage, Flatpak packaging hooks. |
| MOB | Mobile umbrella | Shared mobile responsive layouts (Screen_09 adaptive bottom nav bar, touch gestures). |
| AND | Android native | Android NDK (cargo-apk), NTAG424 hardware NFC reader intents. |
| IOS | iOS native | iOS (cargo-apple), CoreNFC, Apple mobile packaging. |
| WEB | WebAssembly | Browser `<canvas>` Wasm target (`wasm32-unknown-unknown`) and NGINX static hosting. |
| SVR | Headless server / Docker | `apps/server-node` Docker container, NAS stack, Cloudflared relay (`ENG.SRV`). |
| MCP | MCP surface | Model Context Protocol server/tool surface exposed to external or internal agents. |
| BLD | CI / build toolchain | Cargo workspace pipelines, Dewey linters, smoke QA harness (`DEV.TST`, `DEV.OPS`). |

**Assignment overrides (locked):**

| Layer + module | Platform |
|---|---|
| `ENG` (Engines) + `VLT` (Vault Core) / `SYN` (P2P Sync) / `CAS` (Media) / `EXH` (Extension Host) | `COR` |
| `AGT` (Agent) + `RTR` (Model Router) / `VEC` (Vector Store) | `COR` |
| `ENG` (Engines) + `SRV` (Headless Server) | `SVR` |
| `DEV` (Dev Tooling) + `TST` (Smoke Tests) / `OPS` (DevOps & Docs) | `BLD` |
| All other modules | Keep the surface platform (`DSK`, `MOB`, `WIN`, …) as the trailing `PPP` |

**Former "95% DSK" rule:** retired for shared crates. `DSK` means desktop shell and screens only; shared engines and the inference router use `COR`.

### 3.3 System layers (`LLL`) and their modules (`MMM`)

Current modules only; §9.2 describes each one and §9.3 lists the retired names.

| Layer | Name | Module / region codes |
|---|---|---|
| SHL | Shell Frame (rails, bars and windows) | ENT Vault Entry · TUT Tutorial · DOK Dock · RAL Side rails · TTL Title Bar · TOP Top Bar · BNT Bento · SET Settings & Vault Admin · STM Start Menu · CFL Conflict Card · SHR Share · NTF Notifications |
| CVS | Core Canvas | BLK Block Editor · COE Co-editing · QRY Query Views Engine · SCM Schema, Types & Templates · TBL Table View · KAN Kanban View · CAL Calendar View · GRD Grid View · GPH Graph View |
| AGT | Agent & Agent Spaces | CMD Agents Central · PRF Agent Profile · RTR Model Router & Memory · BYK Bring-Your-Own Keys · VCE Voice Providers · VEC Vector Store · RUN Agent Run · SKL Skills |
| EXT | Extensions: the extension hub (what is installed) and the marketplace (getting new things) | MKT Marketplace · MGR Extension hub (manager) |
| TOL | Installed Tools (in-shell) | CLK Clock · TMR Timer · CLC Finance & Tax Calculators · POL Polls |
| PCK | Installed Packs | CRM Sovereign CRM Pack · JRN Second-Brain Journal Pack |
| PLG | Installed Plugins & Connectors *(connectors are a plugin subtype)* | BNK Bank Connect · INV Invoicing · PAY Payroll · TAX Tax · GML Gmail · GCL Google Calendar · NFC Solana-NFC Hardware · MED Media-Automation · ATP Anytype MCP · GIT GitHub · CHT Chat · BRD Boards · TPO Tempo |
| HUB | Community Hub: hosted hubs and community contributions | CUS Custom User-Hosted Hub · HST Hub Host · TMP Community Templates · COM Community Types & Properties · SWS Shared Workspaces · PCK Community Packs · LYT Layouts & Dashboards · TOL Community Tools |
| APP | Applications | LDG Ledger |
| ENG | Headless Rust Engines | VLT Vault Core · SYN P2P Sync & UCAN · PRS Presence · MBR Members & Roles · SWM Swarm · RDV Rendezvous · RET Retention & Expiry · CAS CAS Media · EXH Extension Host · SRH Vault Search · SRV Headless Server Node · PRM Permissions & Sharing Data |
| DEV | Dev Tooling (not shipped) | OPS DevOps & Docs · TST Smoke Tests |

### 3.4 Faceted `CCC` and `III` matrices

#### Core UI `CCC` matrix (formerly SSS) (layers SHL Shell, CVS Canvas, AGT Agent, EXT Extensions)

| CCC | Universal component role |
|---|---|
| 000–099 | Region frame & router |
| 100–199 | Headers, pins & toolbars |
| 200–299 | Primary canvas / lists / grids |
| 300–399 | Cards, bentos, rows & leaf items |
| 400–499 | Modals, popovers & pickers |
| 500–599 | **Reserved:** accessibility / i18n chrome, focus traps, ARIA-equivalent labels |
| 600–699 | **Reserved:** UI performance instrumentation (FPS, query latency badges) |
| 700–799 | **Reserved:** telemetry / diagnostics panels (non-user-facing debug) |
| 800–899 | Preferences & layout memory |
| 900–999 | Empty, loading & error states |

#### Installed module `CCC` shell-mount matrix (formerly SSS) (layers TOL Tools, PCK Packs, PLG Plugins, HUB Community Hub, APP Applications)

| CCC | Where it mounts in the Central shell |
|---|---|
| 000–099 | Manifest & lifecycle |
| 100–199 | Schema & object injections (CVS.SCM mount) |
| 200–299 | Zone 4 full canvas views (CVS.QRY mount) |
| 300–349 | Dashboard bentos (SHL.BNT mount) |
| 350–399 | Rail, topbar & editor slash bentos (SHL / CVS.BLK mount) |
| 400–499 | Modals, setup wizards & hardware flows |
| 500–599 | Central agent & scoped agent hooks (AGT mount) |
| 600–699 | Background sync, webhook & relay rules (ENG mount) |
| 700–799 | **Reserved:** deprecation / migration shims |
| 800–999 | **Reserved:** future mount points |

#### Universal `III` matrix (formerly FFF) (implementation grain)

| III | Implementation layer |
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
- **No per-ID version.** Dewey IDs are immutable addresses. Team Library GUI components ↔ Slint UI kit use their own semver (`docs/versioning/versioning.md`, current **`0.1.0`**).
- **Optional** `kit_components: [slug, …]` on a feature row — stable UI kit slugs this feature uses (for major-kit recheck). Do **not** backfill all rows now.

---

## 4. Master code tree (statuses reset — nothing built until tested)

> **Module letters pre-date 2.0.0.** Renamed, moved or retired modules are cross-walked in §9.3; the legend of every current module is §9.2.

**Rule:** Every ID starts as 📋. Promote to ✅ only after a **passing Rust test + review** (see `docs/features.md` / `docs/roadmap.md` / `docs/sprint-plan.md`). Prior audit notes are **unverified** until re-proven.

**IDE jump rule (later sprint):** annotate Slint/Rust with `// @dewey ENG.VLT.220.101.COR` (full trailing-platform ID) — **not started yet.**

### Layer 1: SHL — Shell Frame & Persistent Rails (Zones 1–3 and 5)

**SHL.ENT — Vault Entry (was SHL.HST: Window Host, Design Tokens & Adaptive Shell)**

- `SHL.ENT.010.001.DSK` Base 4-zone Slint window frame & splitter geometry (📋) — prior evidence (unverified, was ✅): `apps/central-shell/ui/shell.slint` Zones 1–4
- `SHL.ENT.010.002.DSK` Central surface & color tokens (`design-tokens.slint`) (📋) — prior evidence (unverified, was ✅): `apps/central-shell/ui/design-tokens.slint`
- `SHL.ENT.010.003.DSK` Typography & icon font loader (📋) — prior evidence (unverified, was 📋): N1; no in-app font loader yet
- `SHL.ENT.020.001.DSK` Desktop shell elastic resize contract (min 360×480) marker (📋) — `shell.slint` `resize-contract-marker`; tests: `shl_ent_020_001_*`
- `SHL.ENT.020.001.MOB` Screen_09 adaptive mobile bottom navigation bar (📋)
- `SHL.ENT.120.101.DSK` Plugin top bar, status, channel-pin, and space-section slots (📋) — `plugin-slots.slint`, `plugin_ui.rs`
- `SHL.ENT.030.001.WIN` Windows 11 native `.exe` build without WebView2 (📋) — built locally via `scripts/release.sh windows`
- `SHL.ENT.030.002.WIN` Windows app folders: vault (`%APPDATA%\Central`), config, state, cache (`%LOCALAPPDATA%\Central\{config,state,cache}`) and crash reports (📋)

**SHL.DOK — Zone 1: Dock (was SHL.CHN: Channel Sidebar)** (one sidebar for spaces and channels; 200px full, 64px slim icon rail, or hidden)

- `SHL.DOK.010.001.DSK` Channel sidebar surface, subtle right border & top-left toggle (200 → 64 → 0px) (📋) — prior evidence (unverified, was ✅): `shell.slint` ZONE 1
- `SHL.DOK.110.201.DSK` Global Pin 1: Home Dashboard button (📋)
- `SHL.DOK.120.201.DSK` Global Pin 2: Agents Central button (📋)
- `SHL.DOK.130.201.DSK` Open settings (gear) in the channel sidebar (📋) — `shell.slint`; approved 2026-12-03; removed from the app 2026-12-28 with the wide channel list (the Dock is slim only)
- `SHL.DOK.140.201.DSK` Start menu button (apps grid) at the foot of the slim Dock (📋) — `shell-dock.slint`; added 2026-12-27
- `SHL.DOK.210.101.DSK` Local Spaces list bound to `VecModel<UiSpace>` (📋) — prior evidence (unverified, was ✅): `main.rs` bind spaces
- `SHL.DOK.210.201.DSK` `select_space(space_id)` switching active vault partition (📋) — prior evidence (unverified, was ✅): `UiIntent::SwitchSpace`
- `SHL.DOK.220.101.DSK` Joined Public Community Hubs list (generic third-party) (📋); removed from the app 2026-12-28 with the wide channel list (the Dock is slim only)
- `SHL.DOK.410.201.DSK` New space window (`new-space-dialog`): name, Private to this vault, Cancel, Create space; opens from New space in the account menu (`SHL.STM.410.005`), and initializes the UCAN root (📋) — prior evidence (unverified, was ✅): `UiIntent::CreateSpace`

**SHL.RAL — Side rails (left and right)**

Full list with names and old codes: §9.4.

- `SHL.RAL.020.001.DSK` Left side rail container, active Space title header & top-left show/hide toggle (200 ↔ 0px) (📋) — prior evidence (unverified, was ✅): (no path noted)
- `SHL.RAL.210.009.DSK` Space Pin 1: Space Overview Dashboard button (📋)
- `SHL.RAL.210.001.DSK` Space Agents section listing `system/agent` objects (📋)
- `SHL.RAL.210.203.DSK` Click Space Agent → open Agent Chat (`AGT.PRF`) (📋)
- `SHL.RAL.210.204.DSK` + New Agent button in Space Agents section (📋)
- `SHL.RAL.210.002.DSK` Object Types / Sets tree with live SQLite counts (📋) — prior evidence (unverified, was ✅): (no path noted)
- `SHL.RAL.210.205.DSK` Click Object Type → route Zone 4 to Query View (component `left-side-rail`, row) (📋) — prior evidence (unverified, was ✅): (no path noted)
- `SHL.RAL.430.002.DSK` + New Type popover / custom type creation (component `new-type-dialog`) (📋) — prior evidence (unverified, was ✅): `UiIntent::CreateCustomType`
- `SHL.RAL.210.206.DSK` New object of the type selected in Object Types (`+ New ‹type›`) (📋) — `space-sidebar.slint`; approved 2026-12-03
- `SHL.RAL.210.003.DSK` Favorites list (📋)
- `SHL.RAL.210.004.DSK` Saved Views nav links (📋)
- `SHL.RAL.210.005.DSK` Installed Tool shortcut links (📋)
- `SHL.RAL.210.207.DSK` Shared data sidebar link: opens Settings › Privacy & sharing filtered to the Space (`SHL.SHR`) (📋) — `space-sidebar.slint`; approved 2026-12-03. (`230.104` is per-member favorites on the later roadmap.)
- `SHL.RAL.240.001.DSK` Trash / Bin soft-delete list (📋)
- `SHL.RAL.240.202.DSK` Restore from Bin (📋)
- `SHL.RAL.240.203.DSK` Permanent purge from Bin (📋)
- `SHL.RAL.210.006.DSK` Recently opened stays on this device; recently edited can include the whole space or only the current member (component `left-side-rail`, row) (📋) — `space-sidebar.slint`; test is still a name stub; approved 2026-12-11 (CNTRL-T-025)
- `SHL.RAL.410.101.DSK` Space switcher popover opened from the left side rail header (component `space-switcher-popover`) (📋) — `space-sidebar.slint`; approved 2026-12-11 (CNTRL-T-022)
- `SHL.RAL.420.101.DSK` New object menu row "⋯" trigger (📋) — `sidebar/create-menu.slint` (#196)
- `SHL.RAL.420.201.DSK` Set as default action in the New object menu row menu (📋) — `sidebar/create-menu.slint` (#196)
- `SHL.RAL.420.202.DSK` Open type action in the New object menu row menu (opens type page via `SHL.RAL.210.205`) (📋) — `sidebar/create-menu.slint` (#196)

**SHL.TTL — Title Bar**

- `SHL.TTL.115.101.DSK` Object tab strip and its tabs above the object page (components `object-tab-strip`, `object-tab`) (📋) — `staging-layouts.slint`; approved 2026-12-11 (CNTRL-T-021)

**SHL.TOP — Zone 3: Topbar**

- `SHL.TOP.010.001.DSK` Sticky horizontal topbar layout (📋) — prior evidence (unverified, was ✅): (no path noted)
- `SHL.TOP.020.001.DSK` Status bar strip along the bottom of the canvas (📋) — approved 2026-12-04; bar removed from the app 2026-12-28 (Powerline)
- `SHL.TOP.110.101.DSK` Breadcrumb trail display (📋) — prior evidence (unverified, was 🧪): `breadcrumb_trail` property; removed from the top bar 2026-12-28 (Powerline)
- `SHL.TOP.110.102.DSK` Back / forward navigation stack (📋)
- `SHL.TOP.120.101.DSK` Global command & i8 semantic vector search bar (📋); removed from the top bar 2026-12-28 (Powerline)
- `SHL.TOP.120.301.DSK` Search palette opened with Ctrl+P or Ctrl+K, never the Super key (Figma: Ctrl+K palette) (📋) — `topbar/search-palette.slint`; approved 2026-12-11 (CNTRL-T-025)
- `SHL.TOP.120.401.DSK` Search window "Create note" row: makes a note named after the query (📋)
- `SHL.TOP.120.501.DSK` Top bar title: the open object's icon and title, or the page name ("Home" with a home icon), centred over the canvas; a click opens global search (Ctrl+F) (📋)
- `SHL.TOP.130.201.DSK` Primary + New Object button (📋) — prior evidence (unverified, was ✅): `UiIntent::CreateObject`; removed from the top bar 2026-12-28 (Powerline)
- `SHL.TOP.140.101.DSK` Iroh P2P sync status pill (📋) — prior evidence (unverified, was 🧪): chrome present; not full live peer health; removed from the top bar 2026-12-28 (Powerline)
- `SHL.TOP.140.104.DSK` Notification bell, right of the sync globe in the same cluster; a click opens or closes the Notification Inbox (component `notification-bell`) (📋) — approved 2026-12-26
- `SHL.TOP.140.401.DSK` Share Object UCAN context trigger (📋) — prior evidence (unverified, was 🧪): share button; placeholder target space
- `SHL.TOP.140.402.DSK` Vault privacy ("Private vault") in the status bar (component `shell-status-bar`, item) (📋) — approved 2026-12-04; bar removed from the app 2026-12-28 (Powerline)
- `SHL.TOP.150.101.DSK` Agent activity ("Central agent idle") in the status bar (component `shell-status-bar`, item) (📋) — approved 2026-12-04; bar removed from the app 2026-12-28 (Powerline)
- `SHL.TOP.150.201.DSK` [🤖 Ask Central Agent] Co-Pilot Drawer toggle (Cmd+J) (📋)
- `SHL.TOP.180.101.DSK` Object stats in the status bar (word and open-task counts) (component `shell-status-bar`, item) (📋) — approved 2026-12-04; bar removed from the app 2026-12-28 (Powerline)

**SHL.NTF — Notifications**

- `SHL.NTF.010.001.DSK` Notification Inbox panel: in the Left side rail, or a popover when the rail is collapsed (component `notification-inbox`) (📋) — approved 2026-12-26
- `SHL.NTF.310.001.DSK` Notification row; a click opens the notification in the main canvas (component `notification-row`) (📋) — approved 2026-12-26

**SHL.RAL — Right side rail (was SHL.CRL)**

Right-sidebar parts don't live on the canvas, so they use `SHL.RAL` (was `SHL.CRL`), not `CVS` (Powerline, 2026-12-11). Codes approved 2026-12-11 (epic #122, spec #198).

- `SHL.RAL.040.001.DSK` Zone 5 right sidebar frame beside the object page: 320px, one panel at a time, chosen by mode (`properties`, `edit-type`, `history`) (📋) — `ui/rsb/right-sidebar.slint`; #200
- `SHL.RAL.270.001.DSK` Properties panel, the right side rail's default: title, Edit button (value `edit-type`), and one list of the type's Header then Properties panel rows, edited in place; app-set values (Created by, dates) read-only; a long name wraps its value below (📋) — `ui/rail/right-side-rail.slint`; #201
- `SHL.RAL.270.401.DSK` Shared with row: computed System property chips; value `Only you` or a summary; opens the popover (📋) — `ui/rsb/shared-with.slint`; #218, tests: `shl_ral_270_401_*`
- `SHL.RAL.440.401.DSK` Who can see this popover: one row per grantee with via, private rule and a switch; Person rows offer Move to a private Space (📋) — `ui/rsb/shared-with.slint`; #218, tests: `shl_ral_440_401_*`
- `SHL.RAL.270.002.DSK` "Local" caret row: properties on this object only, not on its type; closed when the rail opens; values `collapsed`/`expanded`, `add` (the plus under the open list, "Add local property"); tooltip "Only on this object, not on its type" — `ui/rail/right-side-rail.slint`; #202
- `SHL.RAL.270.003.DSK` "Hidden" caret row: the type's Hidden properties; closed when the rail opens; values `collapsed`/`expanded` — `ui/rail/right-side-rail.slint`; #377
- `SHL.RAL.250.208.DSK` Delete type action in the edit-type sidebar (User types only; disabled for the Space default type) (📋) — `ui/schema/type-edit-sidebar.slint`; #194
- `SHL.RAL.310.202.DSK` Type icon picker button beside Name and Plural in the edit-type sidebar (User types only) (📋) — `ui/schema/type-edit-sidebar.slint`; #194
- ~~`CVS.BLK.130.101.DSK`~~ Properties sidebar — **retired** 2026-12-11, replaced by `SHL.RAL.270.001.DSK` (#201); not reused
- ~~`SHL.RAL.040.301.DSK`~~ canvas Properties button — **retired** 2026-12-28, the action is the top bar right side rail toggle `SHL.ENT.011.203.DSK` (Ctrl+Shift+R); not reused
- `SHL.RAL.250.001.DSK` Editing type sidebar: Cancel and Save at the top, then type name and plural, Layout, Templates and Properties; opens from Edit type in the properties sidebar (in the frame's `edit-type` mode) and from the Types panel's Edit (value `edit:<type id>`), beside the layout preview `CVS.SCM.210.120.DSK`; its value is `type:<id>;panels:names,layout,templates,properties` (📋) — `ui/rsb/edit-type-sidebar.slint`, `ui/cvs-scm.slint`; #203
- `SHL.RAL.250.207.DSK` Cancel and Save the editing type sidebar's draft (values `cancel`, `save`; the × is `close` and cancels) (📋) — `ui/rsb/edit-type-sidebar.slint`; #203
- `SHL.RAL.310.201.DSK` Type name and plural name fields (description `name`, `plural`, `icon`); a System type's name is read-only, its plural is not (📋) — `ui/rsb/edit-type-sidebar.slint`; #203
- ~~`CVS.SCM.410.101.DSK`~~ Type-settings sidebar — **retired** 2026-12-11, replaced by `SHL.RAL.250.001.DSK` (#203); not reused
- `SHL.RAL.320.001.DSK` Layout panel frame in the editing type sidebar; its value sums up all five settings (📋) — `ui/rsb/layout-panel.slint`; #204, CNTRL-F-040
- `SHL.RAL.320.206.DSK` Layout choices (Basic, Profile, Task; Bookmark, Set and others) (📋) — `ui/rsb/layout-panel.slint`; #204
- `SHL.RAL.320.202.DSK` Header position (Left, Center, Right) (📋) — `ui/rsb/layout-panel.slint`, `ui/cvs-blk.slint`; #204
- `SHL.RAL.320.203.DSK` Properties view (Line, List) (📋) — `ui/rsb/layout-panel.slint`, `ui/cvs-blk.slint`; #204
- `SHL.RAL.320.204.DSK` Full width, a type setting (📋); note text width is now set by `CVS.BLK.430.104.DSK`, not a 728px column — `ui/rsb/layout-panel.slint`, `ui/cvs-blk.slint`; #204
- `SHL.RAL.320.205.DSK` Description switch: the type shows Description under the title (📋) — `ui/rsb/layout-panel.slint`, `ui/cvs-blk.slint`; #198
- `SHL.RAL.330.101.DSK` Templates panel cards: the type's templates in title order, each with its icon, name and the start of its body; the default card is outlined; a click opens the template in Zone 4 and keeps the sidebar and its draft (list value `cards:<ids>;default:<id>`, card value `<template id>`) (📋) — `ui/rsb/templates-panel.slint`; #205
- `SHL.RAL.330.201.DSK` Plus adds a "New ‹type›" template and opens it; it is the default only when the type had none (value `add`) (📋) — `ui/rsb/templates-panel.slint`; #205
- `SHL.RAL.330.202.DSK` Set the default template (value `<template id>`); waits for Save, can be changed but not cleared (📋) — `ui/rsb/templates-panel.slint`; #205
- ~~`CVS.SCM.410.202.DSK`~~ Default template and view in type settings — **retired** 2026-12-11, replaced by `SHL.RAL.330.202.DSK` (#205); default view gets its own code when designed; not reused
- `SHL.RAL.340.001.DSK` Properties panel frame in the editing type sidebar (value `sections:header,panel,hidden` or `,found`) (📋) — `ui/rsb/properties-panel.slint`; #206
- `SHL.RAL.340.101.DSK` Header section property list (value `header:<keys>`) (📋) — `ui/rsb/properties-panel.slint`; #206
- `SHL.RAL.340.102.DSK` Properties panel section list (value `panel:<keys>`) (📋) — `ui/rsb/properties-panel.slint`; #206
- `SHL.RAL.340.103.DSK` Hidden section list (value `hidden:<keys>`) (📋) — `ui/rsb/properties-panel.slint`; #206
- `SHL.RAL.340.104.DSK` Found in objects section (value `found:<keys>`; hidden when empty) (📋) — `ui/rsb/properties-panel.slint`; #206
- `SHL.RAL.340.201.DSK` Add, found-add, or remove a property on the type (values `add:`, `found:<key>`, `remove:<key>`) (📋) — `ui/rsb/properties-panel.slint`; #206
- `SHL.RAL.340.301.DSK` Drag or menu-move a property between sections (value `drag:<property id>`) (📋) — `ui/rsb/properties-panel.slint`; #206
- ~~`CVS.SCM.410.201.DSK`~~ In type settings, assign each property to featured, sidebar, files, or hidden — **retired** 2026-12-11, replaced by `SHL.RAL.340.*` (#206); not reused

**SHL.CFL — Conflict Card (was AGT.ARB)**

- `SHL.CFL.410.501.DSK` Pick a winner for a `MultiValueConflict`, in the top slot of the left side rail (component `conflict-card`, Figma `1376:472`) (📋)

**SHL.SET — Settings & Vault Admin**

- `SHL.SET.210.201.DSK` Appearance / accent theme preferences (📋)
- `SHL.SET.210.202.DSK` Rail collapse preferences (📋); the channels rail switch was removed 2026-12-28, the side rail switch stays
- `SHL.SET.220.101.DSK` Ed25519 identity / profile display (📋) — prior evidence (unverified, was 🧪): `profile_username` in settings modal; not a full key inspector
- `SHL.SET.220.201.DSK` Reset / Wipe Local Vault button (📋) — prior evidence (unverified, was ✅): `UiIntent::ResetVault` / `VaultManager::reset_vault`
- `SHL.SET.270.101.DSK` Running build version in the status bar; a click opens Settings › Updates (component `shell-status-bar`, item) (📋) — approved 2026-12-04; bar removed from the app 2026-12-28 (Powerline)

*Vault and settings frames (added 2026-12-03 with the Figma Dev / Staging pass; frame and modal codes only, features above and in `docs/roadmap.md`). Active builds today: **`--- Screens` → `1 ∙ Vault Entry`** (`154:45767`); older Production draws live in **`References`** (`154:27755`, under **`--- Powerline's World`**, archive only):*

- `SHL.SET.010.001.DSK` Vault · Welcome: create a vault or open an existing one (📋) — features: `SHL.ONB.010.201`, `SHL.ONB.010.202`
- `SHL.SET.010.002.DSK` Vault entry · Create a new space: Just me, Team, Friends and family, or Community (📋) — #554
- `SHL.SET.010.003.DSK` Vault entry · Team size (📋) — #555
- `SHL.SET.010.004.DSK` Vault entry · Team roles (📋) — #556
- `SHL.SET.010.005.DSK` Vault entry · Team permissions (📋) — #557
- `SHL.SET.010.006.DSK` Vault entry · Choose a template (📋) — #558
- `SHL.SET.010.007.DSK` Vault entry · Name your group (📋) — #560
- `SHL.SET.010.008.DSK` Vault entry · Invite members (📋) — #561
- `SHL.SET.010.009.DSK` Vault entry · Community type (📋) — #562
- `SHL.SET.010.010.DSK` Vault entry · Community invite settings (📋) — #563
- `SHL.SET.010.011.DSK` Vault entry · Basic setup, Just me (📋) — #564
- `SHL.SET.010.012.DSK` Vault entry · Setup done (📋) — #559
- `SHL.SET.020.001.DSK` Vault · Your vault key: shown once, copy or save to notes (📋) — feature: `SHL.ONB.010.201`
- `SHL.SET.020.002.DSK` Vault entry · Save your key (📋) — #567
- `SHL.SET.030.001.DSK` Vault entry · Name your vault (built-in vault folder; #1209) (📋) — #478
- ~~`SHL.SET.030.002.DSK`~~ Vault entry · Choose location *(retired — #1209; vault location is fixed to the app data folder)*
- `SHL.SET.040.001.DSK` Vault · Setting up your vault: progress while the vault is made, then the ready screen shows (📋) — feature: `SHL.ONB.010.201`
- `SHL.SET.040.002.DSK` Vault · Vault is ready: the vault is made; Open vault goes on to login security (📋) — feature: `SHL.ONB.010.201`
- `SHL.SET.050.001.DSK` Vault · Open your vault with its key, on a new device, new install or full reinstall (📋) — feature: `SHL.ONB.010.202`
- `SHL.SET.050.002.DSK` Vault entry · Verifying your key (📋) — #571
- `SHL.SET.050.003.DSK` Vault entry · Open vault (📋) — #572
- `SHL.SET.050.004.DSK` Vault entry · Recover your key (📋) — #573
- `SHL.SET.060.001.DSK` Vault · Unlock with PIN, only when the app lock is a PIN (📋) — features: `SHL.SET.250.202`, `SHL.SET.250.303`
- `SHL.SET.060.002.DSK` Vault · Unlock with password, only when the app lock is a password (📋) — features: `SHL.SET.250.202`, `SHL.SET.250.305`
- `SHL.SET.060.003.DSK` Vault entry · Add login security, set a PIN or password (📋) — #574, #575
- `SHL.SET.070.001.DSK` Settings window · Security (📋) — features: `SHL.SET.250.202`, `250.301`, `250.303`, `250.304`, `250.305`, `250.203`
- `SHL.SET.250.203.DSK` Sign out row, on the Settings window and the vault screens (📋) — #496, #577
- `SHL.SET.070.002.DSK` Settings window · Identity (📋) — features: `SHL.SET.220.101`, `220.201`–`220.204`
- `SHL.SET.070.003.DSK` Settings window · Appearance (📋) — features: `SHL.SET.210.201`, `210.202`, `210.205`, `210.301`, `500.801`
- `SHL.SET.070.004.DSK` Settings window · Editor (📋) — features: `SHL.SET.210.203`, `210.204`
- `SHL.SET.070.005.DSK` Settings window · Language & region (📋) — features: `SHL.SET.800.801`, `210.206`
- `SHL.SET.070.006.DSK` Settings window · Vault & storage (📋) — features: `SHL.SET.240.102`, `240.202`, `240.203`
- `SHL.SET.070.007.DSK` Settings window · Devices (📋) — features: `SHL.SET.240.101`, `240.201`, `250.201`, `250.302`
- `SHL.SET.070.008.DSK` Settings window · API keys (📋) — features: `SHL.SET.230.201`, `230.202`, `230.301`
- `SHL.SET.070.009.DSK` Settings window · Shortcuts & help (📋) — features: `SHL.SET.800.301`, `260.101`
- `SHL.SET.070.010.DSK` Settings window · Updates (📋) — feature: `SHL.SET.270.201`
- `SHL.SET.070.012.DSK` Settings window · Privacy & sharing, the only sharing page (Simple, Table, Shared with you, Activity) (📋) — #218, features: `SHL.SHR.*`
- `SHL.SET.070.016.DSK` Types & Properties page: the Space's Object types and Properties (was `SHL.SET.080.001`) (📋)
- ~~`SHL.SET.080.001.DSK`~~ Space settings window — **retired** 2026-12-28: the old Space settings is archived in Figma and the Types & Properties page is `SHL.SET.070.016.DSK`; not reused
- `SHL.SET.080.002.DSK` Space settings page · Notifications (📋)
- `SHL.SET.080.003.DSK` Space settings page · Remote storage (📋)
- `SHL.SET.080.004.DSK` Space settings page · Bin (📋)
- ~~`SHL.SET.080.005.DSK`~~ Space settings page · Removal history (retired 2026-12-28; the Bin page has a History tab, `SHL.SET.080.004.DSK`)
- `SHL.SET.080.006.DSK` Space settings page · General (📋)
- `SHL.SET.080.007.DSK` Space settings page · Properties (📋)
- `SHL.SET.080.201.DSK` Space settings · Name (📋) — #498
- `SHL.SET.080.202.DSK` Space settings · Icon (📋) — #498
- `SHL.SET.080.203.DSK` Space settings · Description (📋) — #498
- `SHL.SET.080.301.DSK` Space settings · Notification kinds (📋) — #498
- `SHL.SET.080.302.DSK` Space settings · Mute this Space (📋) — #498
- `SHL.SET.080.401.DSK` Space settings · Storage used (📋) — #498
- `SHL.SET.080.402.DSK` Space settings · Sync through (📋) — #498
- `SHL.SET.080.501.DSK` Space settings · Removal history row (📋) — #498
- `SHL.SET.410.001.DSK` Lock Central dialog · PIN (component `lock-central-dialog`) (📋) — feature: `SHL.SET.250.202`
- `SHL.SET.410.002.DSK` Lock Central dialog · Password (component `lock-central-dialog`) (📋) — features: `SHL.SET.250.202`, `SHL.SET.250.305`
- `SHL.SET.410.005.DSK` Lost your key dialog (📋) — #570

Vault key rules (Powerline, 2026-12-03): the key is entered once per device, on a new device, a new build or a full reinstall, never after an update. It is kept offline (notes, a text file or a password manager) and can't be recovered if lost. An optional PIN or password lock, off by default, guards day-to-day opening. The key is 12 words (Powerline, 2026-12-03), the BIP-39 length the backend already uses.

**SHL.BNT — Bento and dashboards** (was `CVS.DSH`, §9.5)

- `SHL.BNT.010.002.DSK` Responsive bento-grid dashboard canvas & bento slot router (📋)
- `SHL.BNT.110.203.DSK` + Add Bento toolbar (📋)
- `SHL.BNT.110.202.DSK` Customize Dashboard Layout (📋)
- `SHL.BNT.240.101.DSK` Home view (📋)
- `SHL.BNT.240.102.DSK` Space Overview Dashboard view (📋)
- `SHL.BNT.310.101.DSK` Built-in Bento: QuickCaptureCard (component `bento-slot-card`) (📋)
- `SHL.BNT.310.102.DSK` Built-in Bento: TodayScheduleCard (component `bento-slot-card`) (📋)
- `SHL.BNT.310.103.DSK` Built-in Bento: PinnedObjectsCard (component `bento-slot-card`) (📋)
- `SHL.BNT.310.104.DSK` Built-in Bento: StorageHealthCard (component `bento-slot-card`) (📋)
- `SHL.BNT.310.105.DSK` Built-in Bento: file backup, counting files that are stored, sending or storage-limited (component `bento-slot-card`) (📋) — `shl-bnt.slint`; approved 2026-12-11 (CNTRL-T-025)

### Layer 2: CVS — Core Workspace Canvas (Zone 4 modes)

**CVS.BLK — Block Editor Canvas**

- `CVS.BLK.010.001.DSK` Zone 4 Object Editor scroll container (📋) — prior evidence (unverified, was ✅): (no path noted)
- `CVS.BLK.010.002.DSK` Editor tools surface frame and the button that opens it (📋) — approved 2026-12-03; reserved (Sprint 21 surface removed on staging)
- `CVS.BLK.110.201.DSK` Editable object title (📋) — prior evidence (unverified, was ✅): `update_object_title`
- `CVS.BLK.110.202.DSK` Object icon picker (📋)
- `CVS.BLK.110.203.DSK` Clickable Type badge mutation (📋) — prior evidence (unverified, was ✅): `change_object_type`
- `CVS.BLK.110.205.DSK` Description slot under the title, one per object (component `object-header`) (📋) — `cvs-blk.slint`; approved 2026-12-11 (CNTRL-T-025)
- `CVS.BLK.110.401.DSK` Object-level Private / Shared visibility toggle (📋) — `rail/right-side-rail.slint`; approved 2026-12-03
- `CVS.BLK.120.101.DSK` Dynamic properties header (📋) — prior evidence (unverified, was ✅): (no path noted)
- `CVS.BLK.120.102.DSK` Featured properties row under the title (📋) — `sprint-15-object-chrome.slint`; approved 2026-12-03
- `CVS.BLK.120.201.DSK` Inline property value editing (📋) — prior evidence (unverified, was ✅): `update_object_property`
- `CVS.BLK.120.202.DSK` + Add Property schema popover (📋) — prior evidence (unverified, was ✅): `add_property_to_object`
- `CVS.BLK.120.401.DSK` Per-property privacy lock toggle (📋) — prior evidence (unverified, was ✅): `toggle_property_visibility`
- `CVS.BLK.140.002.DSK` Task Done checkbox before the title; a done task's title is struck through (component `object-header`) (📋)
- `CVS.BLK.140.006.DSK` A done task is struck through and muted wherever its title shows: query table, board, timeline, gallery, list and month calendar; a set's grid, list, gallery, board and calendar day; sidebar Recent and Favorites; dashboard Pinned and Today; links; Ctrl+K search (📋)
- `CVS.BLK.140.005.DSK` Date property calendar: month grid, Today, Tomorrow and Clear; saves a real date shown as "Dec 10, 2026" (📋)
- `CVS.BLK.140.201.DSK` Time field in the date calendar: hour and minute, shown only when the property includes time (📋)
- `CVS.BLK.180.201.DSK` Slash menu: filter and insert a block kind (Figma: slash menu, Sprint 45) (📋) — `editor/slash-menu.slint`; Sprint 45, documented 2026-12-11 (CNTRL-T-023)
- `CVS.BLK.180.202.DSK` Markdown shortcuts while typing (`#`, `-`, `>`, `[]`) (Figma: markdown shortcuts, Sprint 45) (📋) — Sprint 45, documented 2026-12-11 (CNTRL-T-023)
- `CVS.BLK.440.101.DSK` Find in the open object: Ctrl+F opens a small bar with the search field, an "n of N" count and previous and next arrows; every match is highlighted; Esc closes it (draft, Powerline 2026-12-28) — Figma `find-in-object`
- `CVS.BLK.180.203.DSK` Block action menu and the drag handle on every block that opens it (component `block-action-menu`) (📋) — `editor/block-menu.slint`; Sprint 45, documented 2026-12-11 (CNTRL-T-023)
- `CVS.BLK.180.204.DSK` Marks toolbar on a text selection (Figma: marks toolbar, Sprint 45) (📋) — `editor/marks-toolbar.slint`; Sprint 45, documented 2026-12-11 (CNTRL-T-023)
- `CVS.BLK.180.301.DSK` Keys across nested lists (Enter, Tab, Shift+Tab, Backspace) (Figma: nested list keys, Sprint 45) (📋) — `cvs-blk.slint`; Sprint 45, documented 2026-12-11 (CNTRL-T-023)
- `CVS.BLK.210.201.DSK` To-do block checkbox marks the block done or not done (📋) — `blocks.slint`; approved 2026-12-03
- `CVS.BLK.210.301.DSK` Enter key → split / insert block (📋) — prior evidence (unverified, was ✅): `split_or_insert_block` / `editor-block::split_or_insert_after`
- `CVS.BLK.210.302.DSK` Backspace at offset 0 → merge into previous block (📋) — prior evidence (unverified, was 🧪): `MergeEditorBlock` + `editor-block::merge` exist; **not wired in `central-shell`**
- `CVS.BLK.210.303.DSK` `/slash` command kind conversion (`/h1`, `/todo`, `/code`, `/embed`) (📋) — prior evidence (unverified, was ✅): `update_block_text_or_slash`
- `CVS.BLK.210.304.DSK` Block reorder up / down (📋) — prior evidence (unverified, was ✅): `reorder_block` in shell
- `CVS.BLK.210.305.DSK` Delete empty / selected block (📋) — prior evidence (unverified, was ✅): `delete_block`

**CVS.QRY — Core Query Views**

- `CVS.QRY.010.001.DSK` View tab switcher chrome (Table | Kanban | Timeline | Gallery) (📋) — prior evidence (unverified, was ✅): (no path noted)
- `CVS.QRY.010.201.DSK` + New View button (📋)
- `CVS.QRY.010.202.DSK` A row created inside a view uses that view's default type and template (component `view-toolbar`) (📋) — `views/grid-columns.slint`; approved 2026-12-11 (CNTRL-T-025)
- `CVS.QRY.110.201.DSK` Status filter bar (📋) — prior evidence (unverified, was ✅): `set_view_filter` / `status_filter`
- `CVS.QRY.110.202.DSK` Sort ascending / descending toggle (📋) — prior evidence (unverified, was ✅): `sort_descending`
- `CVS.QRY.110.203.DSK` Group-by control (📋)
- `CVS.QRY.110.204.DSK` Filter builder: and/or groups, comparisons, text match, empty checks and relative dates (yesterday, today, this week, a number of days ago) (component `view-toolbar`) (📋) — `cvs-qry.slint` `ViewsFilterOverlay`; approved 2026-12-11 (CNTRL-T-025)
- `CVS.QRY.120.201.DSK` Sort menu: current sorts as rows (click flips the direction), a new sort by property and direction; several sorts order the grid (component `view-toolbar`) (📋) — `views/sort-editor.slint`; Sprint 43; approved 2026-12-11 (CNTRL-T-025)
- `CVS.QRY.120.202.DSK` View tabs: select, rename, duplicate, delete and reorder a view (component `view-toolbar`) (📋) — `views/view-tabs.slint`; Sprint 43; approved 2026-12-11 (CNTRL-T-025)
- `CVS.QRY.120.203.DSK` View layout chooser: Grid, List, Gallery, Kanban, Calendar, Graph (component `view-toolbar`) (📋) — `views/view-tabs.slint`; Sprint 43; approved 2026-12-11 (CNTRL-T-025)
- `CVS.QRY.210.101.DSK` All Objects page — vault-wide object browser in the main canvas, with unlinked objects called out (component `all-objects-page`, Figma `993:20861`; Screens & Workflows frame `1234:8733`) (📋) — promoted from unpromoted `SHL.SPC.260.101.DSK` / `SHL.ARL.260.101` (MINOR add, PATCH remap; document stays 3.0.x); #449, CNTRL-F-138; Powerline 2026-12-26
- `CVS.QRY.210.201.DSK` TableView spreadsheet grid (📋) — prior evidence (unverified, was ✅): (no path noted)
- `CVS.QRY.210.202.DSK` Table inline cell / title editing (📋) — prior evidence (unverified, was ✅): (no path noted)
- `CVS.QRY.220.201.DSK` KanbanView status columns (📋) — prior evidence (unverified, was ✅): (no path noted)
- `CVS.QRY.220.202.DSK` Kanban card move → status callback (📋) — prior evidence (unverified, was ✅): `MoveCardStatus`
- `CVS.QRY.220.205.DSK` A set's board shows one card per object in each column (📋)
- `CVS.QRY.230.201.DSK` TimelineView 24-hour schedule grid (📋) — prior evidence (unverified, was ✅): (no path noted)
- `CVS.QRY.240.101.DSK` GalleryView visual card grid UI (📋) — prior evidence (unverified, was 🧪): gallery tab in `shell.slint`
- `CVS.QRY.240.201.DSK` **Prerequisite:** add `ViewLayout::Gallery` to `db-core` + indexer/migration (📋) — prior evidence (unverified, was 📋): **strict gate before Gallery → ✅**; no code in this PR
- `CVS.QRY.240.102.DSK` Gallery CAS thumbnail binding (<20KB) (📋) — prior evidence (unverified, was 📋): depends on `.240.201`
- `CVS.QRY.420.001.DSK` RadialClockPicker analog dial (📋) — prior evidence (unverified, was 🧪): hour/duration quick controls only; not full analog component

**SHL.SHR — Privacy & sharing (Settings page and share dialog, #218; replaces the Shared Data canvas; was `CVS.SHR`)**

- `SHL.SHR.110.101.DSK` Chip row: a count per kind of grantee (People, Spaces, AI, Connectors, Plugins, Public); a chip filters the page (📋) — tests: `shl_shr_110_101_*`
- `SHL.SHR.110.102.DSK` Grantee cards: one card per kind, one row per grantee with tier, reach, private-properties rule and an on/off switch (📋) — tests: `shl_shr_110_102_*`
- `SHL.SHR.250.101.DSK` Grantee detail: every Space, type and object it can reach (📋) — tests: `shl_shr_250_101_*`
- `SHL.SHR.250.401.DSK` Grantee detail switches: private properties, one switch per grant, Turn off everything (📋) — tests: `shl_shr_250_401_*`
- `SHL.SHR.210.101.DSK` Table view: one row per object and grantee, search, On/Off/All, sort, 100 per page (📋) — tests: `shl_shr_210_101_*`
- `SHL.SHR.210.102.DSK` Shared with you: objects other Spaces shared in (📋) — tests: `shl_shr_210_102_*`
- `SHL.SHR.210.103.DSK` Table Group by Space (📋) — tests: `shl_shr_210_103_*`
- `SHL.SHR.210.401.DSK` Per-row switch: one object off at once, Undo toast for 5 seconds (📋) — tests: `shl_shr_210_401_*`
- `SHL.SHR.270.101.DSK` Activity: the access audit trail, newest first (📋) — tests: `shl_shr_270_101_*`
- `SHL.SHR.410.101.DSK` Share modal, opened by the top bar Share button: people and Spaces with access, publish to web, copy link (📋 draft)
- `SHL.SHR.420.401.DSK` Confirm dialog before a big switch-off (📋) — tests: `shl_shr_420_401_*`
- `SHL.SHR.910.101.DSK` Empty state: "Only you can see your objects." (📋) — tests: `shl_shr_910_101_*`

**SHL.SET.420 — Plugin setup (was SHL.PNL: Plugin panels)**

- `SHL.SET.420.001.DSK` Plugin setup modal: centred frame that dims the app behind it, step header and body; value `<plugin-id>/<panel-id>;step:<n>` (📋) — `ui/plugin-setup-modal.slint`, `src/plugin_setup.rs`; approved 2026-12-11 (CNTRL-F-050, #263) — tests: `shl_set_420_001_*`
- `SHL.SET.420.201.DSK` Setup modal footer: Back, Next, Cancel, Done (values `back`, `next`, `cancel`, `done`) (📋) — approved 2026-12-11 (CNTRL-F-050, #263) — tests: `shl_set_420_201_*`

**CVS.SCM — Schema, Types & Templates Manager**

- `CVS.SCM.010.001.DSK` Schema & types panel frame and the Types button that opens it (component `left-side-rail`, row) (📋) — `cvs-scm.slint` / space sidebar; approved 2026-12-03
- `CVS.SCM.010.002.DSK` Templates and property library overlay frame and its close button (📋) — `sprint-16.slint`; approved 2026-12-03
- `CVS.SCM.210.201.DSK` Custom ObjectType creation (📋) — prior evidence (unverified, was 🧪): `CreateCustomType` modal; not full inspector
- `CVS.SCM.210.202.DSK` Property schema designer / type inspector (📋)
- `CVS.SCM.220.201.DSK` Reusable Template (`system/template`) block-tree editor (📋)
- `CVS.SCM.220.202.DSK` Apply template to new object (📋)
- `CVS.SCM.230.210.DSK` Delete property, in the property detail sidebar (User properties only) (📋) — `type-edit-sidebar.slint` (#195)

### Layer 3: AGT — Central agent & Agent Spaces

**AGT.CMD — Agents Central**

- `AGT.CMD.010.001.DSK` Agents Central chat panel beside the open object (was `AGT.DRW.010.001`) (📋)
- `AGT.CMD.210.501.DSK` Chat grounded on the open object or view (was `AGT.DRW.210.501`) (📋)
- `AGT.CMD.110.201.DSK` Stop all button in the Agents Central header: cancels every agent session and declines every waiting approval (📋) — #141; logic in `plugins/ai/src/agent/run.rs` (`SessionRegistry::stop_all`)
- `AGT.CMD.110.202.DSK` Front-desk agent picker in the Agents Central header (🧪) — `plugins/ai/ui/agt/cmd.slint`; tests: `agt_cmd_110_202_*` (#143)
- `AGT.CMD.210.201.DSK` Agents Central UI (🧪) — `plugins/ai/ui/agt/cmd.slint`; tests: `agt_cmd_210_201_*`
- `AGT.CMD.230.101.DSK` Agent task board in Agents Central (🧪) — tests: `agt_cmd_230_101_*` (#143)
- `AGT.CMD.210.202.DSK` Background task monitor (📋)
- `AGT.CMD.210.203.DSK` Procedural memory browser (📋)
- `AGT.CMD.210.204.DSK` Choose which device runs scheduled agent work (🧪) — `plugins/ai/ui/agt/prf.slint`; tests: `agt_cmd_210_204_*` (#145)
- `AGT.CMD.210.205.DSK` Open an agent run's effect trace and undo it (📋) — #141; logic in `plugins/ai/src/agent/run.rs` (`undo_run`)
- `AGT.CMD.210.208.DSK` Waiting on you: tool calls waiting for the owner's approval, in Agents Central (📋) — #141; logic in `plugins/ai/src/agent/run.rs` (`ApprovalQueue`)
- `AGT.CMD.220.201.DSK` Schedules and triggers list in Agents Central (🧪) — `plugins/ai/ui/agt/cmd.slint`; tests: `agt_cmd_220_201_*` (#145)
- `AGT.CMD.310.101.DSK` Agents card in Agents Central (🧪) — tests: `agt_cmd_310_101_*` (#143)
- `AGT.CMD.310.102.DSK` Waiting on you card in Agents Central (📋) — shares `AGT.CMD.210.208.DSK` surface (#143)
- `AGT.CMD.310.103.DSK` Usage per provider card (🧪) — `plugins/ai/src/agent/hub/usage.rs`; tests: `agt_cmd_310_103_*` (#143)
- `AGT.CMD.320.201.DSK` Front-desk chat at the top of Agents Central (🧪) — tests: `agt_cmd_320_201_*` (#143)
- `AGT.CMD.310.201.DSK` Local GGUF model downloader & manager (📋)

**AGT.PRF — Space-Scoped Agent Profile**

- `AGT.PRF.110.401.DSK` Agent header: system prompt editor (📋)
- `AGT.PRF.110.402.DSK` Temperature & routing controls (📋)
- `AGT.PRF.110.403.DSK` Scoped Space memory lock (📋)
- `AGT.PRF.110.404.DSK` Tool grants: allow, ask or never per MCP tool; an override may only tighten the default for the tool's effect class (📋) — #141; logic in `plugins/ai/src/agent/policy.rs`
- `AGT.PRF.210.501.DSK` Persistent conversation thread UI (📋)
- `AGT.PRF.210.502.DSK` Agent-to-agent query hooks (📋)
- `AGT.PRF.310.201.DSK` Approval card in the agent chat: Allow once or Decline, no "always allow" (📋) — #141

**AGT.RTR — Dual Inference Router (`plugins/ai/src/agent/central_agent.rs`)**

- `AGT.RTR.210.201.COR` Route between local GGUF and cloud API (📋) — prior evidence (unverified, was 🧪): `DualInferenceRouter` + trait + Gemini URL validator + MockDualBackend; **no `llama-cpp-rs` / `rig-core` deps**
- `AGT.RTR.210.202.COR` Agent provider layer — trait, presets, OpenAI-compatible / Anthropic / Gemini adapters (`extensions/ai-hub/src/agent/`) (🧪)
- `AGT.RTR.210.203.COR` Local model runtime plugins — `LocalRuntime`, `RuntimeRegistry`, llama.cpp reference (`extensions/ai-hub/src/agent/runtime/`) (🧪)
- `AGT.RTR.210.502.COR` ACP adapter: spawn a CLI agent, run a session, route its permission requests through the policy gate; unknown agent requests get method-not-found (🧪) — `plugins/ai/src/agent/acp.rs` (#142), tests: `agt_rtr_210_502_*`
- `AGT.RTR.210.503.COR` MCP client for outside servers (rmcp, stdio), tools named `<slug>_<tool>`, gated as Outside so they ask by default; per-agent grants filter the offer (🧪) — `plugins/ai/src/agent/mcp_client.rs` (#142), tests: `agt_rtr_210_503_*`; tool loop `agent/tool_loop.rs` (run_turn, OutsideExecutor) with gate and run record
- `AGT.RTR.210.504.COR` One-shot CLI fallback for CLIs with no ACP mode: template like `claude -p {prompt}`, stdout as one reply, 120 s timeout, no tools (🧪) — `plugins/ai/src/agent/oneshot.rs`; tests: `agt_rtr_210_504_*` (#142)

### Layer 4: EXT — Extensions (extension hub and marketplace)

**EXT** is the **Extensions** area (8.0.0, Powerline, 2026-12-29). It has two modules: **`EXT.MKT`**, the **marketplace** for getting new things, and **`EXT.MGR`**, the **extension hub** for what is installed on this device and its settings. The `TOL`, `PCK`, `PLG`, `APP` and `HUB` layers stay outside `EXT`, so their developers keep the whole code space of their own layer. `MGR` (manager) rather than `HUB`, because Hubs are a package type (`HUB` layer and the Hubs tab).

**`EXT.MKT` tabs.** A code has one module segment, so each marketplace tab is a `CCC` value: the kind band from §3.4 (`110` chips, `210` lists, `310` cards, `910` empty states) with the tab number as its last digit: **1** Hubs · **2** Packs · **3** Plugins · **4** Tools · **5** Apps · **6** Connectors · **7** Templates *(deferred)*. Example: Plugins list `EXT.MKT.213.201`, Plugins card `EXT.MKT.313.101`. The frame and search, which belong to no tab, keep `010.001` and `110.101`.

**Strict tab scoping:** each type tab is **single-kind**; see workflow rule §5 and audit in [`dewey-proposed.md`](dewey-proposed.md). **Skills** are **not** in the marketplace: **`AGT.SKL`** lives in Agents Central only. Runtime stays on source layers (`PLG`, `TOL`, `PCK`, `HUB`, …). Marketplace decisions → `dewey-proposed.md`.

**EXT.MKT — Marketplace: frame and search**

- `EXT.MKT.010.001.DSK` Marketplace overlay frame (📋) — prior evidence (unverified, was 🧪): `extension_library_open` toggle only
- `EXT.MKT.110.101.DSK` Marketplace search field (📋)

**EXT.MKT.211 — Marketplace: Hubs tab**

- `EXT.MKT.211.201.DSK` Tab 1: browse & join community hubs (**hubs only** per tab-scoping rule; non-hub publish rows are violations until removed) (📋)

**EXT.MKT.212 — Marketplace: Packs tab**

- `EXT.MKT.212.201.DSK` Tab 2: preview & inject signed packs (📋)
- `EXT.MKT.212.202.DSK` Quick-add type pack install/remove (🧪) — `apps/central-shell` Packs tab
- `EXT.MKT.212.203.DSK` Plugin install offers dependent type packs first (🧪) — `plugin.toml` `[requires] packs`; tests `ext_mkt_212_203_*`

**EXT.MKT.214 — Marketplace: Tools tab**

- `EXT.MKT.214.201.DSK` Tools tab selector + install / uninstall (`category = tools` listings) (🧪) — *`MKT.TTL` retired #213; the dedicated Tools tab was reinstated (Joshua 2026-12-12)*
- `EXT.MKT.214.101.DSK` Tool list in catalog order: tier, then name (🧪)
- `EXT.MKT.314.101.DSK` Tool card: tier badge, category (🧪)
- `EXT.MKT.914.101.DSK` Tools empty state and "Needs plugin SDK x" (🧪)

**MKT.TTL — Marketplace: old Tools tab** *(retired tab module — #213)*

- ~~`MKT.TTL.210.201.DSK`~~ Retired (#213): was folded into Plugins Tools chip; superseded by the Tools tab (now `EXT.MKT.214`, Joshua 2026-12-12). Remap: `mktTtlToTolReinstated20261212` in `v4-remap-from-v2.yaml`.

**EXT.MKT.213 — Marketplace: Plugins tab**

- `EXT.MKT.113.101.DSK` Plugins tab category chips (🧪) — **plugins only**; **Tools** chip removed (Joshua 2026-12-12 → Tools tab); **Community hubs** chip → audit
- `EXT.MKT.213.101.DSK` Plugin list in catalog order: tier, then name (🧪)
- `EXT.MKT.213.201.DSK` Install / uninstall a compiled-in plugin (🧪) — connector-subtype **`PLG.*`** cards on same tab (allowed)
- `EXT.MKT.313.101.DSK` Plugin card: tier badge, category, "Connects to" domains (🧪)
- `EXT.MKT.913.101.DSK` Plugins empty state and "Needs plugin SDK x" (🧪)

**EXT.MKT.217 — Marketplace: Templates tab** *(deferred — no adopted slot IDs yet)*

- Dedicated **templates** storefront tab when crowded (*formerly `MKT.HCT`, then `MKT.TMP`*). Until then, discovery via the Hubs and Packs tabs is **documentation convenience only**.

**EXT.MGR — Extension hub (manager)**

- The installed card and the empty state are listed with their Figma parts in §9: `.310.101` (installed card), `.910.101` (empty state). The marketplace's installed tab (`EXT.MGR.210.201`) is retired (9.0.0): the hub lists what is installed. Settings for installed extensions belong to this module too. The screen is list and details (Powerline picked layout 2 of three mockups, 2026-12-29): installed items by kind in the left side rail, the picked item's settings in the canvas. Codes in §8.17. The installed card (`.310.101`) is not used by this layout and keeps its code.

### Layer 5: TOL — Installed Tools

**APP.LDG — Ledger**

- `APP.LDG.010.201.DSK` Ledger-Finance manifest & Space activation (📋)
- `APP.LDG.110.201.DSK` Inject Transaction / BudgetAccount / Receipt schemas (📋)
- `APP.LDG.210.201.DSK` Mount DoubleEntryLedger view (📋)
- `APP.LDG.220.201.DSK` Mount ReceiptInspector view (📋)
- `APP.LDG.310.101.DSK` NetWorth / Budget bento card (📋)
- `APP.LDG.510.501.DSK` Register `categorize_transactions` MCP tool (📋)

**PLG.INV — Invoicing**

- `PLG.INV.110.201.DSK` Inject Invoice schemas (📋)
- `PLG.INV.210.201.DSK` Mount InvoicePreview / billing board (📋)
- `PLG.INV.310.101.DSK` Unpaid Invoices bento (📋)
- `PLG.INV.350.201.DSK` `/invoice` slash-embed (📋)
- `PLG.INV.510.501.DSK` Register `generate_invoice` MCP tool (📋)

**PLG.TPO — Tempo**

- `PLG.TPO.110.201.DSK` Inject TimeBlock schema (📋)
- `PLG.TPO.210.201.DSK` Mount auto-scheduler into TimelineView (📋)
- `PLG.TPO.310.101.DSK` Active Billable Timer bento (📋)
- `PLG.TPO.350.201.DSK` Compact timer pill in Topbar (component `shell-topbar`, timer pill) (📋); removed from the top bar 2026-12-28 (Powerline)

**TOL.POL — Polls**

- `TOL.POL.110.201.DSK` Inject VotingTopic schemas (📋)
- `TOL.POL.210.201.DSK` Mount TopicVoting / Roadmap Board (📋)
- `TOL.POL.310.101.DSK` Top Active Polls bento card (📋)

**TOL.CLC — Finance & Tax Calculators**

- `TOL.CLC.310.201.DSK` Compound-interest / 1099 tax estimator bento (📋)

### Layer 6: PCK — Installed Packs

**PCK.CRM — Sovereign CRM Pack**

- `PCK.CRM.110.201.DSK` Sovereign CRM Pack schema + pipeline injection (📋)

**PCK.JRN — Second-Brain Journal Pack**

- `PCK.JRN.110.201.DSK` Second-Brain Journal Pack templates (📋)

### Layer 7: PLG — Installed Plugins & Connectors

**Unified concept:** **`PLG`** is one layer for **plugins**; **connectors are a plugin subtype**, not a separate extension type or `MMM` family. Storefront: connector-subtype plugins **appear on the Plugins tab (`EXT.MKT.213`)** alongside other plugin listings (**no Connectors storefront filter** — decision §1 withdrawn Joshua 2026-12-12).

**Connector-subtype modules:** **`PLG.BNK`**, **`PLG.GML`**, **`PLG.GCL`**, **`PLG.NFC`**, **`PLG.MED`**, **`PLG.ATP`** and **`PLG.GIT`** (GitHub). **`PLG.CHT`** (Chat, which carries Central Talk voice) is a full plugin of its own, not a connector. Bring-your-own keys and voice providers are `AGT.BYK` and `AGT.VCE`. Other general plugins: e.g. **`plugins/hello`**.

**`AGT.RUN`** (Central AI) is **not** a connector-subtype plugin. It is **approved to migrate to `APP.AGT`** (Agents Central / Central agent app) — **Approved by Joshua (Powerline), 2026-12-12**. **Do not renumber** `AGT.RUN.*` codes in this PR; promotion to **`APP.AGT.*`** is a follow-up **MAJOR** migration (next major semver, e.g. **1.0.0**).

**PLG.BNK — Bank Connect** *(connector subtype)*

- `PLG.BNK.010.101.DSK` Bank sync provider registry and plugin.toml entries (📋)
- `PLG.BNK.410.001.DSK` Connect a bank picker, one card per option with cost and data path (📋)
- `PLG.BNK.410.201.DSK` SimpleFIN setup: paste setup token, claim, store access URL (📋)
- `PLG.BNK.410.301.DSK` Bank login handoff: open the provider's login in the browser and come back (📋) — approved 2026-12-11 (CNTRL-F-050, #263)
- `PLG.BNK.410.401.DSK` Map bank accounts: each bank account to an `Assets:` or `Liabilities:` budget account (📋) — approved 2026-12-11 (CNTRL-F-050, #263)
- `PLG.BNK.420.201.DSK` Plaid with your own keys: keys, Hosted Link, token exchange (📋)
- `PLG.BNK.510.101.DSK` Connected banks list: status, last sync, per-bank Sync and Disconnect (📋) — approved 2026-12-11 (CNTRL-F-050, #263)
- `PLG.BNK.510.201.DSK` Add bank: reopens the bank setup modal from the connected banks list (📋) — approved 2026-12-11 (CNTRL-F-050, #263)
- `PLG.BNK.610.101.DSK` Scheduled and manual sync within provider limits (📋)
- `PLG.BNK.610.201.DSK` Banking-Sync encrypted setup & ingestion (📋)
- `PLG.BNK.610.401.DSK` Bank secrets live in the OS secret store, never in objects or sync (📋)

**PLG.GML — Gmail** *(connector subtype)*

- `PLG.GML.610.201.DSK` Gmail Wasm OAuth/IMAP ingestion (📋)

**PLG.GCL — Google Calendar** *(connector subtype)*

- `PLG.GCL.610.201.DSK` Google Calendar ↔ TimeBlock sync (📋)

**PLG.NFC — Solana-NFC Hardware** *(connector subtype)*

- `PLG.NFC.410.401.AND` NTAG424 tag tap verification (📋) — prior evidence (unverified, was 🧪): `hw-solana-nfc` + server verify; no mobile shell

**PLG.MED — Media Automation** *(connector subtype)*

- `PLG.MED.610.201.DSK` Media-Automation IPC (DaVinci/OBS) (📋)

**PLG.ATP — Anytype MCP** *(connector subtype)*

- `PLG.ATP.610.201.DSK` Anytype MCP connector client (📋) — prior evidence (unverified, was 🧪): `conn-anytype-mcp`; not Extension Library UX

**AGT.RUN** — Agent run core, with the voice codes that live in the same crate

- `AGT.RUN.010.101.COR` AI plugin manifest and registration (`plugins/ai`, `plugin.toml`) (🧪)
- `AGT.RUN.510.401.COR` Agent policy gate: effect classes, defaults, per-tool overrides, Space scope; Agent runs with Undo, approvals and Stop all (🧪) — `plugins/ai/src/agent/policy.rs`, `run.rs`; Agent run type `ENG.VLT.310.242.COR`; tests: `agt_run_510_401_*` (#141)
- `AGT.RUN.510.501.COR` Rules added to every agent session after the agent's prompt, oldest first (🧪) — `plugins/ai/src/agent/rules.rs`; Rule type `ENG.VLT.310.243.COR`; tests: `agt_run_510_501_*` (#141)
- `AGT.RUN.510.502.COR` `delegate` tool and task dispatcher for Agent Hub delegation (🧪) — `plugins/ai/src/agent/hub/`; tests: `agt_run_510_502_*` (#143)
- `AGT.VCE.610.103.COR` OpenAI-compatible remote speech-to-text (`POST /v1/audio/transcriptions`) (🧪) — `plugins/ai/src/voice/core/stt_openai.rs`; tests: `agt_vce_610_103_*`
- `AGT.VCE.630.104.COR` OpenAI-compatible remote text-to-speech (`POST /v1/audio/speech`) (🧪) — `plugins/ai/src/voice/core/tts/openai.rs`; tests: `agt_vce_630_104_*`
- `PLG.CHT.110.101.DSK` Focused-conversation audio badge (was `AGT.DRW.110.101`) (🧪)
- `PLG.CHT.150.301.DSK` Voice control bar (was `AGT.DRW.150.301`) (🧪)
- `PLG.CHT.210.502.DSK` Voice turn loop UI (was `AGT.DRW.210.502`) (🧪)
- `PLG.CHT.650.101.COR` Central Talk voice turn loop (STT → agent → TTS, no mic) (🧪) — `plugins/ai/src/voice/app/turn_loop.rs`; tests: `plg_cht_650_101_*`
- `PLG.CHT.650.102.COR` Barge-in cancels in-flight reply (200 ms) (🧪) — tests: `plg_cht_650_102_*`
- `PLG.CHT.650.103.COR` Voice grantees read STT/TTS enablement from plugin host (🧪) — tests: `plg_cht_650_103_*`
- `PLG.CHT.650.104.COR` Live voice turn loop against mock STT/TTS HTTP (🧪) — tests: `plg_cht_650_104_*`
- `PLG.CHT.650.105.COR` Live turn blocked when host disables STT grantee (🧪) — tests: `plg_cht_650_105_*`
- `AGT.RUN.660.201.COR` Child-process supervisor: spawn, track, cancel, kill, kill all; process groups on Unix, Job Objects and `PATHEXT` on Windows (🧪) — `plugins/ai/src/agent/children.rs`; tests: `agt_run_660_201_*` (#142)

### Layer 8: HUB — Community hub & contributions

**HUB** covers all **community-contributed** artifacts and **hosted hub** products (not first-party `PCK` / `TOL` install rows). Scope: **(1)** hosted hubs **`HUB.CUS`**; **(2)** community surface templates **`HUB.TMP`**; **(3)** community-uploaded object types and properties **`HUB.COM`** *(formerly proposed as `HUB.CTM`, renamed by Joshua, 2026-12-12; `HUB.COM` is a HUB module, not the withdrawn COM layer)*; **(4)** shared community workspaces **`HUB.SWS`** *(formerly proposed as `HUB.WSP`, renamed by Joshua, 2026-12-12)*; **(5)** community-uploaded packs and bundled contents **`HUB.PCK`** *(formerly proposed as `HUB.UPK`, renamed per code-reuse rule, Joshua 2026-12-12)*; **(6)** community layout/dashboard **product** contributions (e.g. CRM or budgeting layout packs bundling templates, schema, and layout definition) **`HUB.LYT`**; **(7)** community-contributed tools (upload alongside other hub artifacts) **`HUB.TOL`** *(formerly proposed as `HUB.UTL`, renamed per code-reuse rule, Joshua 2026-12-12)*. **All contributions normalize into the Unified Object Type and Property Library** (`lib:*` ids — `docs/developers/sdk/extension-types.md` §9). **`PCK.*` / `EXT.MKT.212`** remain the **installed pack runtime** after publish; **`HUB.*`** owns **upload, publish, and library intake**. **`TOL.*`** remains **installed tool runtime**; **`HUB.TOL`** owns **community tool publish**. There is still **no `COM` layer** — community content lives under **`HUB`**. Every `HUB` module is adopted in §9.2.

**HUB.CUS — Custom User-Hosted Hub** *(the only `HUB` module with item codes today)*

- `HUB.CUS.010.401.DSK` Custom User-Hosted Hub join/host flow (📋)

### Layer 9: ENG — Headless Rust Engines, QA & Ops

**ENG.VLT — Vault Core**

- `ENG.VLT.210.201.COR` Vault bootstrap — `VaultManager`, Automerge, compaction, SQLite WAL (📋) — prior evidence (unverified, was ✅): (no path noted)
- `ENG.VLT.220.201.COR` Create and update an ObjectType in a Space (typed object DB write) (📋)
- `ENG.VLT.220.202.COR` Create an object of a type in a Space (typed object DB write) (📋)
- `ENG.VLT.220.203.COR` Set and change a typed property on an object (typed object DB write) (📋)
- `ENG.VLT.220.101.COR` Query objects by Space, type, and property filter from the SQLite projection — **only** query path for UI / HTTP / MCP; requires `QueryCapability` (owner full access, or verified UCAN scope; `None` → empty; no caller SQL) (📋) — tests: `eng_vlt_220_101_*` in `crates/db-core`
- `ENG.VLT.390.201.COR` Every write to an object is recorded as a change on that object's document; no write edits the SQLite row alone (📋) — recoded from `ENG.VLT.310.201.COR`, which was then the Agent type in `docs/types-and-properties/types.md`
- `ENG.VLT.390.202.COR` A change and its projection rows commit in one transaction (📋) — recoded from `ENG.VLT.320.201.COR`, which is the Added date property in `docs/types-and-properties/properties.md`
- `ENG.VLT.390.203.COR` An append-only log keeps each change with its hash, parents, author and signature, and an object's heads can be read without loading it (📋) — recoded from `ENG.VLT.310.202.COR`, which was then the Audio type in `docs/types-and-properties/types.md`
- `ENG.VLT.390.204.COR` Property values are stored in the document with their own type, not as JSON text (📋) — recoded from `ENG.VLT.310.203.COR`, which was then the Book type in `docs/types-and-properties/types.md`
- `ENG.VLT.390.205.COR` Two replicas that edit one object converge after exchanging changes; a clash on one property shows as a multi-value conflict (📋) — recoded from `ENG.VLT.310.204.COR`, which was then the Bookmark type in `docs/types-and-properties/types.md`
- `ENG.VLT.390.206.COR` Saving keeps history, so a replica holding older history still merges (📋) — recoded from `ENG.VLT.310.205.COR`, which was then the Collection type in `docs/types-and-properties/types.md`
- `ENG.VLT.390.207.COR` A malformed identity key file is an error, never a fallback key (📋) — recoded from `ENG.VLT.310.206.COR`, which was then the Organization type (was Company) in `docs/types-and-properties/types.md`
- `ENG.VLT.310.103.COR` Dashboard: catalog type seeded into every new vault (`docs/catalog/types.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.310.104.COR` Date: catalog type seeded into every new vault (`docs/catalog/types.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.310.251.COR` Audio: catalog default type seeded into every new vault (`docs/catalog/types.md`, Figma catalog 3.0.0) (🧪) — recoded from `310.101`
- `ENG.VLT.320.134.COR` participant: catalog property pointing at profiles (`docs/catalog/properties.md`) (🧪) — replaces the Participant type `ENG.VLT.310.108.COR`
- `ENG.VLT.310.252.COR` Video: catalog default type seeded into every new vault (`docs/catalog/types.md`, Figma catalog 3.0.0) (🧪) — recoded from `310.116`
- `ENG.VLT.320.103.COR` added date: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.105.COR` cover: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.107.COR` created in context: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.114.COR` is me: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.116.COR` last message date: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.122.COR` notification subscribers: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.124.COR` origin: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.127.COR` source: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.128.COR` source object: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.129.COR` unread mentions: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.130.COR` unread messages: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.205.COR` blockers: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.207.COR` collection of: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.209.COR` duration: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.211.COR` end date: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.212.COR` estimated hours: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.213.COR` list: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.218.COR` project: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.219.COR` role: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.223.COR` task: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.320.224.COR` URL: catalog property seeded into every new vault (`docs/catalog/properties.md`, Figma catalog 3.0.0) (🧪)
- `ENG.VLT.390.208.COR` Schema migrations are numbered, run once in order, and a vault from a newer build refuses to open with a clear message (📋) — recoded from `ENG.VLT.320.202.COR`, which is the Album property in `docs/types-and-properties/properties.md`
- `ENG.VLT.390.209.COR` The vault is copied to a dated backup before the first migration of a launch (📋) — recoded from `ENG.VLT.320.203.COR`, which is the Allowed types property in `docs/types-and-properties/properties.md`
- `ENG.VLT.390.210.COR` Only one process can open a vault directory at a time (📋) — recoded from `ENG.VLT.320.204.COR`, which is the Aperture property in `docs/types-and-properties/properties.md`
- `ENG.VLT.420.201.COR` Access ledger: one row per grant, rebuilt from share grants, members, API keys and publishing, with per-object exclusions (📋) — #218, tests: `eng_vlt_420_201_*`
- `ENG.VLT.420.101.COR` Permissions query over the ledger, owner only (📋) — #218, tests: `eng_vlt_420_101_*`
- `ENG.VLT.420.401.COR` Every non-owner read checks the object, not only its Space; API keys never see private properties (📋) — #218, tests: `eng_vlt_420_401_*`
- `ENG.VLT.420.402.COR` Switching a share off revokes its UCAN and sync refuses it (📋) — #218, tests: `eng_vlt_420_402_*`
- `ENG.VLT.420.403.COR` Append-only access audit trail (📋) — #218, tests: `eng_vlt_420_403_*`
- `ENG.VLT.320.289.COR` Shared with: computed System property read from the ledger, never stored (📋) — #218, tests: `eng_vlt_320_289_*`

**ENG.SYN — P2P Sync & UCAN**

- `ENG.SYN.210.401.COR` `crates/db-sync` Ed25519, UCAN, Iroh QUIC P2P (📋) — prior evidence (unverified, was ✅): (no path noted)

**ENG.CAS — CAS Media**

- `ENG.CAS.210.201.COR` `crates/storage-cas` BLAKE3, thumbnailer, lazy fetch (📋) — prior evidence (unverified, was ✅): (no path noted)

**AGT.VEC — Vector Store**

- `AGT.VEC.210.101.COR` `plugins/ai/src/memory` i8 quantized SIMD search (📋) — prior evidence (unverified, was ✅): (no path noted)

**ENG.EXH — Extension Host**

- `ENG.EXH.210.201.COR` `crates/ext-runtime` Wasmtime + IPC supervisor (📋) — prior evidence (unverified, was ✅): (no path noted)
- `ENG.EXH.010.101.COR` `crates/plugin-sdk` plugin manifest (`plugin.toml`) parse and validation (📋) — #213, tests: `eng_exh_010_101_*`
- `ENG.EXH.010.102.COR` `crates/plugin-sdk` trust tier and category, effective tier (📋) — #213, tests: `eng_exh_010_102_*`
- `ENG.EXH.010.201.COR` `crates/plugin-sdk` seams, `Host` trait and host registry with permission checks (📋) — #213, tests: `eng_exh_010_201_*`
- `ENG.EXH.010.401.COR` `crates/plugin-sdk` SDK version compatibility (📋) — #213, tests: `eng_exh_010_401_*`
- `ENG.EXH.010.402.COR` Plugin host reads through the plugin grantee in the access ledger (`query_for_plugin`) (📋) — #218, tests: `eng_exh_010_402_*`
- `ENG.EXH.510.501.COR` `crates/plugin-sdk` MCP tool registry and routing for plugins; each tool carries an `EffectClass` for the MCP policy gate (🧪) — #213/#298, tests: `eng_exh_510_501_*`

**ENG.SRV — Headless Server Node**

- `ENG.SRV.010.201.SVR` Headless Docker / NAS Server Node — Axum relay, CAS, intake, NTAG424 verify (📋) — prior evidence (unverified, was 🧪): APIs + tests ✅; `Dockerfile` + `docker-compose.nas.yml` + cloudflared present
- `ENG.SRV.040.206.SVR` `POST /v1/agent/ask` — phone/remote agent-ask relay (`apps/server-node/src/agent_ask.rs`; Iroh to desktop AI plugin, `AGENT_ASK_ALPN`) (📋) — CNTRL-F-019, #145, tests: `eng_srv_040_206_*`

**DEV.TST — Smoke Tests**

- `DEV.TST.010.101.BLD` Slint UI smoke harness & `@N-####` runner (📋)
- `DEV.TST.040.101.BLD` Voice STAGING manual checklist / QA doc (CNTRL-T-016) (📋)
- `DEV.TST.050.101.BLD` Release smoke test per OS: `docs/testing/release-smoke.md` plus automated `scripts/release.sh verify` (📋)

**DEV.OPS — DevOps & Docs**

- `DEV.OPS.010.101.BLD` Dewey YAML validator & features↔roadmap sync gate (📋)
- `DEV.OPS.090.101.BLD` Gate: non-owner surfaces read objects only through the access check; nothing edits the access audit trail (📋) — #218, tests: `dev_ops_090_101_*`
- `DEV.OPS.080.101.BLD` Plugin layout gate: `plugin.toml`, shell feature and registry line per `plugins/*` crate; core never depends on a plugin (📋)
- `DEV.OPS.100.101.BLD` `scripts/release.sh` builds the Windows release files locally (native on Windows, or cross-compiled from Linux) into the same draft as the Linux files (📋)
- `DEV.OPS.100.102.BLD` Windows installer: `packaging/windows/central.nsi` builds a per-user installer with a Start menu entry and an uninstaller that keeps the vault (📋)
- `DEV.OPS.100.201.BLD` `scripts/release.sh promote` turns a smoke-tested batch into the production draft (0.1.0), byte for byte (📋)

### Status counts

This file defines **839** live codes in 10.0.5 (§4 to §9.4, each code counted once). Codes in the "Old" columns of §9 are retired and never reused.


---

## 5. Old 2-letter → v4 remap (existing seeds)

| Old seed | v4 ID | Notes |
|---|---|---|
| `CT.DT.UI.001.001` Win11 4-zone shell | `SHL.ENT.010.001.DSK` / `SHL.ENT.030.001.WIN` | Split host vs Win packaging |
| `CT.DT.VT.001.001` VaultManager bootstrap | `ENG.VLT.210.201.COR` | |
| `CT.DT.AG.001.001` Pepper agent crate | `AGT.RTR.210.201.COR` | Router trait only → 🧪 |
| `CT.DT.SY.001.001` Iroh / UCAN | `ENG.SYN.210.401.COR` | |
| `CT.CX.DV.001.001` Docs / Dewey ingest | `DEV.OPS.010.101.BLD` | Ops/docs gate |

Full remap YAML: `docs/taxonomy/v4-remap-from-v2.yaml`.

---

## 6. Files / registries

| Path | Role |
|---|---|
| Store `docs/dewey-codes-draft.md` | This working canvas |
| Repo `docs/taxonomy/dewey.md` | Mirror (LOCKED) |
| `docs/taxonomy/v4-platforms.yaml` | Trailing PPP (includes `COR`, `SVR`, `BLD`) |
| `docs/taxonomy/v4-layers.yaml` | LLL |
| `docs/taxonomy/v4-modules.yaml` | MMM per layer (`EXT.MKT`, `EXT.MGR`; the `MKT` layer retired 8.0.0) |
| `docs/taxonomy/v4-sss-core.yaml` | Core UI **CCC** matrix (`segment: SSS` in YAML; reserved 500–799) |
| `docs/taxonomy/v4-sss-mount.yaml` | Installed-module **CCC** mount matrix (`segment: SSS`) |
| `docs/taxonomy/v4-fff.yaml` | **III** implementation matrix (`segment: FFF` in YAML; reserved 600–999) |
| `docs/taxonomy/v4-remap-from-v2.yaml` | Old 2-letter seeds + prior front-platform v4 → trailing PPP |
| `docs/taxonomy/dewey-v2-historical.md` + 2-letter YAMLs | Superseded (kept for history) |

---

## 7. Decisions log (closed)

| # | Decision | Outcome |
|---|---|---|
| B | Branding | Non-existent hubs/packs removed; `HUB`/`PCK` generic; `HUB.CUS`, `PCK.CRM`/`JRN` stay; third-party `MMM` on publish |
| 1 | Platform `NOD` | Renamed to **`SVR`** everywhere |
| 2 | Marketplace tab codes | Tabs reuse the layer order: Hubs, Packs, Plugins (`EXT.MKT.211`–`.213`); Templates (`.217`) *(deferred)*; THB/TPK/TPL retired; strict single-type tabs (Joshua 2026-12-12) |
| 3 | Reserved ranges | CCC (component) **500–799** and III (implementation) **600–999** accepted as written |
| 4 | Bundled rows | Split now — one ID per feature with audited status |
| 5 | Gallery | Stays **🧪**; prerequisite `CVS.QRY.240.201.DSK` (`ViewLayout::Gallery` + migration) is **📋**; no code yet |
| 6 | `AGT.RTR` | Stays **🧪** (platform **`COR`**) |
| 7 | Server title | **Headless Docker / NAS Server Node** (no Ugreen) |
| 8 | Grep regex | `\b[A-Z]{3}\.(?:[A-Z]{3}|X\d{4})\.\d{3}\.\d{3}\.[A-Z]{3}(?:-\d{3})?\b` |
| 9 | Features / Roadmap | Generated; promote only on **passing Rust test + review** |
| 10 | Grammar order | **`<LLL>.<MMM>.<CCC>.<III>.<PPP>[-NNN]`** — platform trailing. *2026-12-12: renamed SSS→CCC, FFF→III (CNTRL-T-037); codes unchanged.* |
| 11 | Platform `COR` | Shared Rust core for Desktop/Mobile/Web/Docker |
| 12 | Platform overrides | `ENG.{VLT,SYN,CAS,VEC,EXH}` + `AGT.RTR` → `COR`; `ENG.SRV` → `SVR`; `DEV.{TST,OPS}` → `BLD` |
| 13 | Former 95% `DSK` | `DSK` = desktop shell/screens only; not shared crates |

**Locked:** codes + promotion rule + trailing-platform grammar. Statuses reset to 📋. Sprint plan owns test-driven promotion.

---

## 8. Figma Dewey index mirror (CNTRL-T-032 / #306)

**Team Library publishing is BLOCKED until Powerline explicitly approves.** Drafts are still in progress; no Figma publish operations may be queued or attempted — **Approved by Joshua (Powerline), 2026-12-12.**

**Canonical UI inventory:** Figma team library `NBPi6LZ9HKe2En69WBqo7N` → **`DEV.OPS` · Dewey index** (`342:10`; was Getting started `93:10`). Repo rows below mirror **approved** index strings as of **2026-12-11** (Antigravity qualification + Joshua Figma implementation). Behavior/test IDs on `staging` (e.g. calendar drag `CVS.QRY.260.202`, timeline sort `CVS.QRY.280.201–202`) stay distinct from **UI** rows where the design split them.

**Terminology (Team Library audit 2026-12-26, CNTRL-T-067):** Product **Bento** (`SHL.BNT` in live Figma) replaces the retired **`SHL.WGT`** module for shell cards (`110.001` and `310.001` archived). Side rails module is **`SHL.RAL`** (4.0.0; was `SHL.ARL` and `SHL.CRL`). Codes from that audit are settled in §8.15 and §9.

### 8.1 Layout (index spec)

- **Headers:** main title (`93:11`) `Taxonomy`; metadata subheader `Dewey index tag` → `Dewey index · CNTRL-T-032 · v2 flat` (t356u).
- **Intro** (`93:12`): `Every library component by Dewey code (LLL.MMM.CCC.III.PPP — library rows usually .DSK), grouped by module. Each component also shows its code beside its title on its page. Add a row here whenever a component is added or recoded.`
- **Prefix legend** (`131:24`, transparent background, white text; paired rows use **22px** gap between code and word in Figma auto-layout) — Figma **synced 1:1** with table below:

  | Line | Text |
  | --- | --- |
  | Title | `• PREFIX LEGEND (reference) · sync 2026-12-12 · CNTRL-T-037 (#360)` |
  | Grammar | `Grammar:    LLL.MMM.CCC.III.PPP    layer · module · component · implementation · platform  —  LLL, MMM, PPP = three letters · CCC, III = three-digit numbers` |
  | LLL | `LLL  layer — SHL Shell · CVS Canvas · AGT Agent · EXT Extensions · TOL Tools · APP Applications · ENG Engineering (PCK · PLG · HUB in full grammar)` |
  | MMM | `MMM  module — 3-letter zone or canvas mode — ▪ group headers here · v4-modules.yaml` |
  | CCC | `CCC  component — 3 digits · 0xx frame/router · 1xx headers/toolbars · 2xx canvas/lists · 3xx cards/rows · 4xx modals/pickers` |
  | III | `III  implementation — 3 digits · 0xx wireframe · 1xx read/query · 2xx write/CRUD · 3xx micro-UX · 4xx privacy/UCAN · 5xx agent/MCP` |
  | PPP | `PPP  platform — DSK desktop shell · COR shared core · (see v4-platforms.yaml · dewey.md §3.2)` |
  | Read | `Read a code:    CCC  component — where in UI · III  implementation — wireframe→behavior · PPP  platform — trailing surface (usually .DSK)` |
  | Find | `Find it: Library page column → team library page · slug → Central — Screens & Workflows · repo dewey §4 + Slint/ui + Dewey tests` |

  Row table stays **three columns** (full code, kit slug, library page) — **no** separate implementation (**III**) column; that segment is visible only inside the monospace code string (`v4-fff.yaml`).

- **Tier tree (always expanded):** `tier · <LLL> (LLL)` → `group · <LLL>.<MMM>` with **prefix-strip** subheaders; section breaks and header bullets (t334u); no collapse UI (t330u).
- **Buckets drained:** Dec 11 proposed rows relocated into module groups; **Needs a code** drained (fills, merges, deferrals).

### 8.2 Approved / renamed Dec 11 (Figma canonical)

| Kit / description | Code |
|---|---|
| central-menu-button | `SHL.TTL.100.101.DSK` |
| central-menu | `SHL.TTL.410.101.DSK` |
| window-menu cluster | ~~`SHL.TTL.410.102.DSK`~~ (retired; use `SHL.TTL.410.107.DSK`) |
| shell-tab (pill) | `SHL.TTL.115.102.DSK` |
| shell-tab-bar (full width) | `SHL.TTL.115.103.DSK` (renamed off overloaded `115.101`) |
| Settings › Appearance › Tab bar | `SHL.SET.210.207.DSK` |
| view-layout-picker | `CVS.QRY.010.002.DSK` |
| schedule-view | `CVS.QRY.230.201.DSK` |
| Schedule all-day strip and Unscheduled tray (CNTRL-F-048, #230) | `CVS.QRY.230.102.DSK` |
| Schedule drag over empty time to create a block (CNTRL-F-048, #230) | `CVS.QRY.230.202.DSK` |
| Schedule drag to move and resize a block (CNTRL-F-048, #230) | `CVS.QRY.230.301.DSK` |
| Schedule Previous, Today, Next and now line (CNTRL-F-048, #230) | `CVS.QRY.230.302.DSK` |
| Schedule empty state (CNTRL-F-048, #230) | `CVS.QRY.230.901.DSK` |
| calendar-week-view (UI) | `CVS.QRY.260.204.DSK` |
| calendar month or week switch, Previous, Today, Next (approved for CNTRL-F-048, #230) | `CVS.QRY.260.302.DSK` |
| timeline-view Gantt (UI) | `CVS.QRY.280.203.DSK` |
| timeline-bar (UI) | `CVS.QRY.280.204.DSK` |
| Start and End property binding (CNTRL-F-048, #230) | `CVS.QRY.230.101.DSK` |
| Timeline No dates tray (CNTRL-F-048, #230) | `CVS.QRY.290.102.DSK` |
| Timeline scale and Today (CNTRL-F-048, #230) | `CVS.QRY.290.302.DSK` |
| Timeline empty state (CNTRL-F-048, #230) | `CVS.QRY.290.901.DSK` |
| Timeline drag to move and resize (CNTRL-F-048, #230) | `CVS.QRY.290.301.DSK` |
| Timeline: give an undated row dates (CNTRL-F-048, #230) | `CVS.QRY.290.202.DSK` |
| header-property-tip | `CVS.BLK.120.301.DSK` |
| object-description | `CVS.BLK.110.205.DSK` |
| object-page Title-first | `CVS.BLK.140.003.DSK` |
| text-block / heading-block | `CVS.BLK.210.102.DSK` / `CVS.BLK.210.103.DSK` |
| to-do / code / divider blocks | `CVS.BLK.210.201.DSK` / `.210.202` / `.210.203` (settled 2026-12-25; quote is part of `.210.306`) |
| left-side-rail | `SHL.RAL.020.001.DSK` (single merged row) |
| bento edit band | `SHL.RAL.350.207–404.DSK` |
| bento · Space links | `SHL.RAL.210.010.DSK` |
| New object (rail) + `420` create cluster | `SHL.RAL.120.202.DSK`, `SHL.RAL.420.101–204`, `420.301`, `420.401.DSK` |
| type page Templates button | `CVS.SCM.410.104.DSK` |
| tempo-bento / tempo-bar | `PLG.TPO.310.101.DSK`, `PLG.TPO.150.101.DSK` |

**Retired (index only):** `SHL.SPC.420.302.DSK` (type filter chips), `SHL.TOP.130.201.DSK` (top bar + New), `SHL.TOP.130.202.DSK` (quick-capture menu, 3.2.0, #517), `CVS.QRY.430.101.DSK` (collection chips menu, 3.2.0, #543), `SHL.TTL.410.102.DSK` (window menu) and `SHL.TTL.410.104.DSK` (Central submenu), both 2026-12-28, `SHL.STM.410.003.DSK` (start menu Help submenu) and `SHL.STM.410.002.DSK` (start menu Recent submenu), 2026-12-28.

### 8.3 Deferred design atoms (`SHL.ENT.011.xxx.DSK`)

Primitives without composite surface codes are reserved in Figma under **`group · SHL.ENT`** in the **`SHL.ENT.011.001–.099`** band: documented slots include `011.001` … `011.089.DSK` (028–073 added in 2.1.0, §8.5; 074–076 in 2.2.0, §8.6; 077–089 in 2.3.0, §8.7) (buttons, fields, menu atoms, branding marks, etc.). That band is **in use** per the [#306](https://github.com/PoweredUpLabs/Central/issues/306) closeout (2026-12-11). **`SHL.ENT.011.100–.199`** and **`.200–.299`** are reserved for named button sets on the Team Library **Buttons** page (§8.8). Whether atom primitives get permanent Dewey IDs versus composites only remains an open owner note.

### 8.4 Repo follow-up (not automatic)

When sprint/YAML catches up: wiki folder vs left side rail on `SHL.RAL.020.001`, Space home `110.202` vs bento links `110.203`, and behavior vs UI splits on calendar/timeline — see Project store `docs/dewey-index-design-antigrav-2026-12-11.md` §7.

### 8.5 Figma component codes assigned 2026-12-14 (2.1.0)

Powerline approved assigning codes to every Team Library component that had none (2026-12-14, voice: "assign the codes without my approval… post those codes in both locations"). Each code below is in its Figma component description, on a `dewey-tag` above the component, and on the Figma **Dewey index** page. Slots were checked against `docs/`, `apps/`, `crates/` and open branches; none is reused. Figma node ids are for the Central — Team Library file (`NBPi6LZ9HKe2En69WBqo7N`).

| Code | Figma component | Node |
|---|---|---|
| `CVS.BLK.180.205.DSK` | submenu block-action-menu › Object | `316:1705` |
| `CVS.BLK.180.206.DSK` | submenu block-action-menu › View | `316:1723` |
| `CVS.BLK.180.207.DSK` | submenu block-action-menu › Background | `316:1741` |
| `CVS.BLK.180.208.DSK` | submenu block-action-menu › Move to | `316:1759` |
| `CVS.BLK.210.001.DSK` | editor/state-empty | `269:105` |
| `CVS.BLK.210.002.DSK` | editor/state-hover | `269:110` |
| `CVS.BLK.210.003.DSK` | editor/insert-between | `269:114` |
| `CVS.BLK.210.104.DSK` | editor/bullet | `269:123` |
| `CVS.BLK.210.105.DSK` | editor/numbered | `269:127` |
| `CVS.BLK.230.001.DSK` | layout/full-width | `269:189` |
| `CVS.BLK.230.002.DSK` | layout/2-col | `269:196` |
| `CVS.BLK.230.003.DSK` | layout/3-col | `269:202` |
| `CVS.BLK.230.004.DSK` | layout/mixed | `269:210` |
| `CVS.BLK.420.101.DSK` | select-value-popover | `314:979` |
| `CVS.BLK.420.102.DSK` | multi-select-value-popover | `2644:592` |
| `CVS.BLK.420.103.DSK` | text-value-popover (short, long, markdown) | `2644:406` |
| `CVS.BLK.420.104.DSK` | value-field-popover (number, URL, email, phone) | `2644:591` |
| `CVS.BLK.420.105.DSK` | object-link-popover | `2644:634` |
| `CVS.BLK.430.101.DSK` | object-menu | `313:517` |
| `CVS.BLK.430.102.DSK` | submenu object-menu › Link to | `316:1001` |
| `CVS.BLK.430.103.DSK` | submenu object-menu › Export | `316:1019` |
| `CVS.BLK.430.104.DSK` | layout-width-slider: opened by "Set layout width" in the object menu (`CVS.BLK.430.101`); centered on the canvas, 60% (default) to 100%; clicking off it closes it and saves the width | `1387:316` |
| `CVS.BLK.430.105.DSK` | item-context-menu: right-click on a type, pinned, favorite or object row (draft) | `2406:1831` |
| `CVS.BLK.430.106.DSK` | Add to collection submenu of `CVS.BLK.430.105` (draft) | `2406:1885` |
| `CVS.BLK.440.101.DSK` | find-in-object: Ctrl+F find in page, with match count and previous and next arrows (draft) | `2506:42` |
| `CVS.GPH.410.101.DSK` | menu-graph-settings | `313:802` |
| `CVS.QRY.410.201.DSK` | menu-view-settings | `743:216` |
| `CVS.QRY.410.202.DSK` | submenu view-settings › Layout: the `layout-menu` part, shared with `CVS.QRY.010.002` | `743:161` |
| `CVS.QRY.410.203.DSK` | submenu view-settings › Properties | `316:1180` |
| `CVS.QRY.410.204.DSK` | submenu view-settings › Filter | `747:548` |
| `CVS.QRY.410.205.DSK` | submenu view-settings › Sort | `747:564` |
| `CVS.QRY.420.002.DSK` | time-picker-keyboard | `314:1185` |
| ~~`CVS.QRY.430.101.DSK`~~ | menu-collection-chips (retired 3.2.0, #543) | `250:2121` |
| `CVS.SCM.310.101.DSK` | type-picker-item | `16:52` |
| `CVS.SCM.420.101.DSK` | property-format-menu | `313:556` |
| `CVS.TBL.410.101.DSK` | menu-table-column | `313:686` |
| `SHL.RAL.420.205.DSK` | type-search (New object menu filter) | `313:1218` |
| `SHL.ENT.011.028.DSK` | toggle-button | `277:103` |
| `SHL.ENT.011.029.DSK` | split-button | `324:1459` |
| `SHL.ENT.011.030.DSK` | button-group | `277:104` |
| `SHL.ENT.011.031.DSK` | vault-key-field | `277:241` |
| `SHL.ENT.011.032.DSK` | radio-buttons | `243:247` |
| `SHL.ENT.011.033.DSK` | standard-slider | `243:268` |
| `SHL.ENT.011.034.DSK` | range-slider | `243:305` |
| `SHL.ENT.011.035.DSK` | centered-slider | `243:332` |
| `SHL.ENT.011.036.DSK` | chip | `243:425` |
| `SHL.ENT.011.037.DSK` | tab-bar | `106:421` |
| `SHL.ENT.011.038.DSK` | navigation-bar (vertical items) | `251:1419` |
| `SHL.ENT.011.039.DSK` | navigation-bar (horizontal items) | `251:1420` |
| `SHL.ENT.011.040.DSK` | navigation-rail (building block) | `251:1422` |
| `SHL.ENT.011.041.DSK` | navigation-rail (expanded) | `251:1421` |
| `SHL.ENT.011.042.DSK` | navigation-drawer | `251:1423` |
| `SHL.ENT.011.043.DSK` | stacked-card | `251:8808` |
| `SHL.ENT.011.044.DSK` | horizontal-card | `251:8809` |
| `SHL.ENT.011.045.DSK` | bento-slot-card (was `dashboard-slot-card`) | `235:6824` |
| `SHL.ENT.011.046.DSK` | carousel | `251:8810` |
| `SHL.ENT.011.047.DSK` | divider (full width) | `251:8811` |
| `SHL.ENT.011.048.DSK` | divider (middle inset) | `251:8812` |
| `SHL.ENT.011.049.DSK` | divider (vertical) | `251:8813` |
| `SHL.ENT.011.050.DSK` | menu/toggle-row | `312:161` |
| `SHL.ENT.011.051.DSK` | menu/check-row | `312:165` |
| `SHL.ENT.011.052.DSK` | menu/radio-row | `312:174` |
| `SHL.ENT.011.053.DSK` | menu/section-label | `312:186` |
| `SHL.ENT.011.054.DSK` | menu/divider | `312:188` |
| `SHL.ENT.011.055.DSK` | menu/padding | `312:190` |
| `SHL.ENT.011.056.DSK` | menu/search-pill | `312:201` |
| `SHL.ENT.011.057.DSK` | menu/select | `312:205` |
| `SHL.ENT.011.058.DSK` | menu/text-field | `312:209` |
| `SHL.ENT.011.059.DSK` | menu/tooltip | `312:211` |
| `SHL.ENT.011.060.DSK` | dialog/button | `312:221` |
| `SHL.ENT.011.061.DSK` | scrim | `312:222` |
| `SHL.ENT.011.062.DSK` | linear-progress | `256:635` |
| `SHL.ENT.011.063.DSK` | linear-progress (indeterminate) | `256:647` |
| `SHL.ENT.011.064.DSK` | circular-progress | `256:657` |
| `SHL.ENT.011.065.DSK` | circular-progress (indeterminate) | `256:665` |
| `SHL.ENT.011.066.DSK` | loading-indicator | `256:674` |
| `SHL.ENT.011.067.DSK` | basic dialog | `314:795` |
| `SHL.ENT.011.068.DSK` | list dialog | `314:816` |
| `SHL.ENT.011.069.DSK` | scrollable list dialog | `314:846` |
| `SHL.ENT.011.070.DSK` | bottom sheet | `314:906` |
| `SHL.ENT.011.071.DSK` | side sheet | `314:939` |
| `SHL.ENT.011.072.DSK` | snackbar (**retired**, archived in Figma) | archived |
| `SHL.ENT.011.073.DSK` | hover helper (**retired**, merged into Tooltip `011.059`) | archived |
| `SHL.STM.410.001.DSK` | start-menu | `864:23619` |
| ~~`SHL.STM.410.002.DSK`~~ | submenu start-menu › Recent (retired 2026-12-28; now a section of the start menu) | removed |
| ~~`SHL.STM.410.003.DSK`~~ | submenu start-menu › Help (retired 2026-12-28; Help is in the central menu) | removed |
| `SHL.STM.410.004.DSK` | Recent section in the start menu | `864:23619` |
| `SHL.STM.410.005.DSK` | Account menu: switch vault, new space and sign out (`menu/account`) | — |
| `SHL.STM.410.006.DSK` | Switch vault dialog, with PIN or password (`switch-vault-dialog`) | — |
| `SHL.TTL.010.001.DSK` | title-bar | `256:697` |
| window button: minimize | `SHL.TTL.140.201.DSK` | `2355:99302` |
| window button: maximize | `SHL.TTL.140.202.DSK` | `2355:99302` |
| window button: close | `SHL.TTL.140.203.DSK` | `2355:99302` |
| `SHL.TTL.410.103.DSK` | menu-recently-opened | `313:490` |
| ~~`SHL.TTL.410.104.DSK`~~ | submenu central-menu › Central (retired 2026-12-28) | removed |
| `SHL.TTL.410.105.DSK` | submenu central-menu › File | `316:725` |
| `SHL.TTL.410.106.DSK` | submenu central-menu › Edit | `316:753` |
| `SHL.TTL.410.107.DSK` | submenu central-menu › Window | `316:805` |
| `SHL.TTL.410.108.DSK` | submenu central-menu › Help | `316:858` |
| `SHL.TTL.410.109.DSK` | Show tab bar toggle in submenu central-menu › Window | `316:805` |
| `SHL.TTL.420.101.DSK` | about-modal (About Central, draft) | `2389:457` |
| `SHL.WGT.110.001.DSK` | widget/header (**retired**, archived `1088:1719`) | `320:651` |
| `SHL.WGT.310.001.DSK` | widget/container (**retired**, archived `1088:1724`) | `320:656` |
| `SHL.BNT.410.101.DSK` | menu-bento-appearance (was `SHL.WGT.410.101`) | `313:618` |

**Mapped to existing codes (no new slot):**

| Figma component | Existing code | Node |
|---|---|---|
| editor/toggle-list | `CVS.BLK.170.101.DSK` | `269:137` |
| editor/callout | `CVS.BLK.210.306.DSK` | `269:154` |
| editor/table | `CVS.BLK.230.201.DSK` | `269:162` |
| editor/divider-dots | `CVS.BLK.210.203.DSK` | `269:151` |

Notes:

- `SHL.ENT.011.028–073` extend the §8.3 atom band (028–030 were the open toggle-button, split-button and button-group proposals).
- Editor to-do is `CVS.BLK.210.201`, code is `210.202` and divider is `210.203` (Powerline, 2026-12-25). `CVS.BLK.210.107` is retired and not reused (5.0.0).
- The view settings menu uses `CVS.QRY.410.2xx` because `410.101` is the side peek (roadmap).
- `SHL.STM`, `CVS.TBL` and `CVS.GPH` are modules from the §9.2 legend; these are their first component slots. `SHL.WGT` is retired.

### 8.6 Figma component codes assigned 2026-12-14 (2.2.0)

Second pass of the same approval as §8.5 (Powerline, 2026-12-14): every Team Library component and titled row that still had no code. Each code is in its Figma component description and on a `dewey-tag` under its row title. Slots were checked against `docs/`, `apps/`, `crates/` and open branches; none is reused.

| Code | Figma component | Node |
|---|---|---|
| `SHL.RAL.110.001.DSK` | left-side-rail/workspace-header (draft) | `354:9061` |
| `SHL.RAL.210.007.DSK` | Left side rail Bento · Bin (was widget · Bin) | `110:909` |
| `SHL.RAL.240.001.DSK` | bin-page | `44:564` |
| `SHL.RAL.410.102.DSK` | left-side-rail/space-menu (draft) | `354:9089` |
| `SHL.ENT.011.074.DSK` | list-item (primitive, replaces menu/base-row) | `354:78` |
| `SHL.ENT.011.075.DSK` | app-pin (**retired**, archived in Figma) | archived |
| `SHL.ENT.011.076.DSK` | badge (remote component; tag only, on Row · Badges) | `244:661` |
| `SHL.RAL.130.002.DSK` | right-side-rail-section-header (was inspector-section-header) | `14:118` |
| `SHL.SET.070.013.DSK` | settings-window | `38:165` |
| `SHL.SET.070.014.DSK` | Types & Properties (**retired** 2026-12-27; the catalogs `CVS.SCM.210.203` and `CVS.SCM.230.101` replace it) | archived |
| `SHL.SET.070.015.DSK` | Settings window · Key bindings, actions from the ENG.KEY catalog | — |
| `CVS.BLK.150.102.DSK` | object-row | `14:153` |
| `CVS.QRY.260.205.DSK` | calendar-day | `35:472` |
| `CVS.QRY.260.206.DSK` | calendar-event | `35:454` |
| `CVS.QRY.270.105.DSK` | graph-node | `37:37` |
| `CVS.SCM.010.101.DSK` | type-header | `17:243` |
| `CVS.SCM.400.103.DSK` | template-card | `41:149` |
| `PLG.BNK.410.002.DSK` | bank-option-card | `150:90` |
| `PLG.BNK.410.402.DSK` | bank-account-select | `150:91` |
| `PLG.BNK.510.102.DSK` | connected-bank-row | `150:176` |

**Mapped to existing codes (no new slot):**

| Figma component | Existing code | Node |
|---|---|---|
| token/accent-user, -user-muted, -user-dark, -on-user | `SHL.ENT.010.002.DSK` | `320:844–859` |
| editor/to-do | `CVS.BLK.210.201.DSK` | `269:130` |
| editor/code | `CVS.BLK.210.202.DSK` | `269:143` |
| property-editor (**retired** 2026-12-27, now Property options `SHL.RAL.260.001`) | `CVS.SCM.110.201.DSK` | `40:416` |
| space-settings-window (**retired** 2026-12-28; Types & Properties page is `SHL.SET.070.016`) | `SHL.SET.080.001.DSK` | `98:958` |
| list-view | `CVS.QRY.250.101.DSK` | `32:216` |
| calendar-view | `CVS.QRY.260.201.DSK` | `35:473` |
| calendar-week-view | `CVS.QRY.260.204.DSK` | `101:616` |
| graph-view | `CVS.QRY.270.101.DSK` | `37:91` |
| graph-controls | `CVS.QRY.270.202.DSK` | `37:38` |
| timeline-view | `CVS.QRY.280.203.DSK` | `35:703` |
| timeline-bar | `CVS.QRY.280.204.DSK` | `35:697` |
| bank-setup-choose-body | `PLG.BNK.410.001.DSK` | `151:152` |
| bank-login-handoff-body | `PLG.BNK.410.301.DSK` | `151:164` |
| bank-account-map-body | `PLG.BNK.410.401.DSK` | `151:184` |
| connected-banks-body | `PLG.BNK.510.101.DSK` | `151:251` |

Notes:

- `SHL.ENT.011.074–076` extend the §8.3 atom band.
- Renumbered in 2.2.1 because the first numbers were already spoken for: workspace-header `110.201` → `110.204` (`110.201` is the Space Overview button, was `SHL.RAL.210.009`), Bin bento `230.104` → `230.106` (`230.104` is per-member favorites), graph-node `270.102` → `270.105` (`270.102` to `270.104` are the Space graph, Local graph and Link kinds of #229).
- `menu/base-row` is deprecated in Figma; its 197 instances now use `list-item` (`Kind=Default`), which also has `Kind=Type` and `Kind=App` variants.
- Rail nav rows (`nav-row`) still use their own component; swapping them to `list-item` is a follow-up.
- The old `header-bar _v0` row on the Top bar page has no code; it is a leftover draft.

### 8.7 Shared component codes approved 2026-12-25 (2.3.0)

Shared Slint components that had no code, and the New object menu itself. Approved by Powerline, 2026-12-25. Figma has not been updated for them; the changes are listed in [#551](https://github.com/PoweredUpLabs/Central/issues/551).

| Code | Component | Slint today | Note |
|---|---|---|---|
| `SHL.ENT.011.077.DSK` | avatar (**folded** into `SHL.ENT.011.001`, 5.0.0) | `Avatar` (`primitives.slint`) | Not reused |
| `SHL.ENT.011.078.DSK` | tag-pill | `TagPill` (`primitives.slint`) | Confirm in Figma that `011.001–027` does not already hold it |
| `SHL.ENT.011.079.DSK` | icon-tile (**folded** into `SHL.ENT.011.098`, 5.0.0) | `RowIcon` (`sidebar/rows.slint`), `KindIcon` (`settings-privacy.slint`) | Not reused |
| `SHL.ENT.011.080.DSK` | empty-note | `EmptyNote` (`sidebar/rows.slint`, `rail/right-side-rail.slint`), `Placeholder` (`space-settings.slint`) |  |
| `SHL.ENT.011.081.DSK` | key-cap | `SettingsKey` (`settings/kit.slint`) | A keyboard key |
| `SHL.ENT.011.082.DSK` | pin-cells | `PinCells` (`settings/lock-dialog.slint`) |  |
| `SHL.ENT.011.083.DSK` | color-swatch | `Swatch` (`settings/window.slint`) |  |
| `SHL.ENT.011.084.DSK` | settings-row (**folded** into `SHL.ENT.011.016`, 5.0.0) | `SettingsRow` (`settings/kit.slint`), `SettingRow` (`rsb/layout-panel.slint`) | Not reused |
| `SHL.ENT.011.085.DSK` | settings-card | `SettingsCard` (`settings/kit.slint`), `SectionCard`, `SurfaceCard` (`plugins/ai/ui`) |  |
| `SHL.ENT.011.086.DSK` | section-title | `SettingsSection`, `SettingsPageTitle`, `SectionTitle`, `GroupTitle`, `PageTitle` |  |
| `SHL.ENT.011.087.DSK` | menu-surface | `MenuCard` (`views/view-menu.slint`) | The container the `menu/*` rows sit in |
| `SHL.ENT.011.088.DSK` | inline-note | `VaultNote`, `LockNote`, `MenuNote` |  |
| `SHL.ENT.011.089.DSK` | text-link | `VaultLink` (`onboarding/vault-kit.slint`) |  |
| `SHL.RAL.420.001.DSK` | New object menu | `CreateMenu` (`sidebar/create-menu.slint`) | The menu itself; its parts have `420.101`, `420.201`, `420.202`, `420.205` |

### 8.8 Team Library Buttons page (`SHL.ENT.011`, Bundle 1 — 2.4.0 draft)

Exported from Central — Team Library **Buttons** (`159:10`, Buttons · 2.4.0 · 26.12.26b1). CNTRL-T-067 ([#768](https://github.com/PoweredUpLabs/Central/issues/768)). Document semver for this bundle lands with the tracker’s final pass; codes below are canonical in Figma and this index.

**Range layout (within `SHL.ENT.011`):**

| Range | Figma set | Purpose |
|---|---|---|
| `011.001–.099` | Primitives | Base atoms and primitive buttons (`button`, split button, button group, sliders, menus, etc.; see §8.3–§8.7) |
| `011.100–.199` | `button/action` | Action buttons (full 100-slot range) |
| `011.200–.299` | `button/top-bar` | Top bar buttons (full 100-slot range) |

**Renumber note:** early Figma drafts assigned top-bar buttons `011.130–.139`; those moved to **`011.200–.209`** so `button/action` owns **`.100–.199`** without overlap. Nothing in this repo indexed `.130–.139` before Bundle 1.

#### Primitive buttons (`011.001–.099`)

| Code | Figma component | Note |
|---|---|---|
| `SHL.ENT.011.001.DSK` | `avatar` | Team Library avatar; Slint `avatar.slint` (vault entry screens) |
| `SHL.ENT.011.005.DSK` | `button` | Unified master Button: Filled, Outline, Muted, Text, Text neutral × Default, Hovered, Toggled, Disabled; button text and icons use `text/white` `#FFFFFF`; full pill radius 999 |
| `SHL.ENT.011.029.DSK` | `split-button` | 16 variants (also §8.5) |
| `SHL.ENT.011.030.DSK` | `button-group` | 9 variants (also §8.5) |

#### Action buttons (`button/action`, `011.100–.199`)

| Code | Label | Note |
|---|---|---|
| `SHL.ENT.011.100.DSK` | New |  |
| `SHL.ENT.011.101.DSK` | Continue |  |
| `SHL.ENT.011.102.DSK` | Share |  |
| `SHL.ENT.011.103.DSK` | Right side rail toggle | Icon-only |
| `SHL.ENT.011.104.DSK` | Close | Icon-only |
| `SHL.ENT.011.105.DSK` | Back | Icon-only |
| `SHL.ENT.011.106.DSK` | More | Icon-only |
| `SHL.ENT.011.107.DSK` | Search | Icon-only |
| `SHL.ENT.011.108.DSK` | Filter | Icon-only |
| `SHL.ENT.011.109.DSK` | Edit |  |
| `SHL.ENT.011.110.DSK` | Sort |  |
| `SHL.ENT.011.111.DSK` | Group |  |
| `SHL.ENT.011.112.DSK` | Cancel | Outline |
| `SHL.ENT.011.113.DSK` | Restore |  |
| `SHL.ENT.011.114.DSK` | Delete | Outline |
| `SHL.ENT.011.115.DSK` | Install | Filled |
| `SHL.ENT.011.116.DSK` | Add property |  |
| `SHL.ENT.011.117.DSK` | Link object |  |
| `SHL.ENT.011.118.DSK` | Duplicate |  |
| `SHL.ENT.011.119.DSK` | Archive |  |
| `SHL.ENT.011.120.DSK` | Pin |  |
| `SHL.ENT.011.121.DSK` | Open in new tab |  |
| `SHL.ENT.011.122.DSK` | Copy link |  |
| `SHL.ENT.011.123.DSK` | Expand |  |
| `SHL.ENT.011.124.DSK` | Collapse |  |
| `SHL.ENT.011.125.DSK` | Done |  |
| `SHL.ENT.011.126.DSK` | Installed | Marketplace; `Style=Muted` |
| `SHL.ENT.011.127.DSK` | View | Marketplace; `Style=Outline` |
| `SHL.ENT.011.128.DSK` | Open | Marketplace; `Style=Outline` |
| `SHL.ENT.011.129.DSK` | Join | Marketplace; `Style=Filled` |
| `SHL.ENT.011.140.DSK` | Not now | Secondary; `Style=Outline` |

#### Icon button

| Code | Figma component | Note |
|---|---|---|
| `SHL.ENT.011.141.DSK` | `checkbox-label` | Checkbox with label row; Slint `checkbox-label.slint` (vault entry) |
| `SHL.ENT.011.142.DSK` | `icon-button` | Global settings in Start menu and toolbar icon actions (Search, Filter, Sort, Layout, etc.); 40×40, full radius 999, transparent at rest, `accent/bg-muted` hover; distinct from `011.209` vault entry settings |

#### Top bar buttons (`button/top-bar`, `011.200–.209`)

| Code | Label | Note |
|---|---|---|
| `SHL.ENT.011.200.DSK` | Back | Top bar |
| `SHL.ENT.011.201.DSK` | Dock toggle | Top bar |
| `SHL.ENT.011.202.DSK` | Left side rail toggle | Top bar |
| `SHL.ENT.011.203.DSK` | Right side rail toggle | Top bar |
| `SHL.ENT.011.204.DSK` | Public | Top bar |
| `SHL.ENT.011.205.DSK` | Favorite | Top bar |
| `SHL.ENT.011.206.DSK` | More | Top bar |
| `SHL.ENT.011.207.DSK` | Share | Top bar; labeled white text, no icon |
| `SHL.ENT.011.208.DSK` | Pin | Top bar |
| `SHL.ENT.011.209.DSK` | Vault preferences | Button on the vault entry top bar; opens `vault-preferences-modal` (`SHL.ENT.410.101`); distinct from `011.142` global settings |

### 8.9 Draft audit note (2026-12-26)

Team Library audit (#768): every code from that audit is settled and listed in §8.15 or §9 since 5.0.0.

### 8.10 All Objects page (`CVS.QRY.210.101`, 3.0.1)

Promoted on Powerline approval, 2026-12-26 (#449, CNTRL-F-138). Replaces roadmap slot `SHL.SPC.260.101.DSK` and unpromoted `SHL.ARL.260.101`.

| Code | Figma component | Node |
|---|---|---|
| `CVS.QRY.210.101.DSK` | all-objects-page | `993:20861` |

Screens & Workflows frame: `1234:8733`.

### 8.11 Notifications (3.1.0)

Approved by Powerline, 2026-12-26 (#780, #450).

| Code | Figma component | Node | Figma index row |
|---|---|---|---|
| `SHL.TOP.140.104.DSK` | notification-bell | `1207:153` | `1241:40314` |
| `SHL.NTF.010.001.DSK` | notification-inbox | `1221:584` | `1241:40319` |
| `SHL.NTF.310.001.DSK` | notification-row | `1221:510` | `1242:305` |

Screens & Workflows frames: `1322:7411` (inbox in the Left side rail), `1362:5016` (rail collapsed, popover).

### 8.12 Codes added 3.4.0

Approved or created under the new-code rule, 2026-12-27.

| Code | What it is | Issue |
|---|---|---|
| `CVS.SCM.210.110.DSK` | Types settings page (**retired** 2026-12-27; replaced by the Object type catalog `CVS.SCM.210.203`) | #674, #122 |
| `CVS.SCM.010.003.DSK` | Type page | #676 |
| `CVS.SCM.010.004.DSK` | Property page | #678 |
| `CVS.BLK.120.302.DSK` | Property chip | #646 |
| `CVS.QRY.010.009.DSK` | Views bar | #641 |
| `CVS.BLK.110.206.DSK` | Object icon | #655 |

---

### 8.13 Codes added 3.7.0

| Code | What | Figma node |
|---|---|---|
| `SHL.ENT.110.101.DSK` | Vault entry top bar | `1493:2667` |
| `SHL.ENT.410.101.DSK` | Vault preferences window, opened from the vault entry screens (`vault-preferences-modal`) | `1581:1042` |
| `CVS.TBL.410.102.DSK` | Table cells menu | `1493:1479` |
| `CVS.SCM.400.101.DSK` | Template picker | `313:1005` |
| `CVS.BLK.230.208.DSK` | Select several table cells to copy, clear or color them; move between cells with the keyboard | — |

### 8.14 Vault entry codes added 4.1.0 (CNTRL-T-053, #627)

| Code | Name |
|---|---|
| `SHL.SET.410.003.DSK` | Sign out dialog |
| `SHL.ENT.410.102.DSK` | Key saving warning (`key-saving-off-dialog`, Figma `688:2826`) |
| `SHL.ENT.410.104.DSK` | No secure key store warning (`no-key-store-dialog.slint`, Figma draft `4060:5012`; also a note on the save-your-key step) |

### 8.15 Codes added 5.0.0

Every code in the Figma library or the app code that no Dewey document listed, checked 2026-12-27 against all 397 live library codes and every code under `apps/`, `crates/`, `extensions/` and `plugins/`.

**Library parts**

| Code | What it is | Figma node |
|---|---|---|
| `SHL.TOP.110.103.DSK` | Top bar inside settings (`top-bar/in-settings`) | `1579:3950` |
| `SHL.ENT.110.102.DSK` | Vault entry heading (`vault-entry/heading`) | `1604:405` |
| `SHL.ENT.110.103.DSK` | Vault entry text (`vault-entry/text`) | `1604:415` |
| `SHL.ENT.410.103.DSK` | Network menu in vault preferences (`vault-preferences/network-menu`) | `1581:745` |
| `SHL.ENT.011.002.DSK` | brand/lockup | `9:754` |
| `SHL.ENT.011.003.DSK` | brand/mark | `9:749` |
| `SHL.ENT.011.004.DSK` | brand/wordmark | `9:752` |
| `SHL.ENT.011.006.DSK` | checkboxes | `640:95` |
| `SHL.ENT.011.013.DSK` | property-row | `6:21` |
| `SHL.ENT.011.014.DSK` | search-bar | `243:86` |
| `SHL.ENT.011.015.DSK` | section-header | `5:33` |
| `SHL.ENT.011.016.DSK` | settings-row | `38:155` |
| `SHL.ENT.011.017.DSK` | settings-section | `38:162` |
| `SHL.ENT.011.021.DSK` | switch | `670:20250` |
| `SHL.ENT.011.022.DSK` | tab | `106:350` |
| `SHL.ENT.011.024.DSK` | task-row | `641:197` |
| `SHL.ENT.011.025.DSK` | text-field | `243:70` |
| `SHL.ENT.011.026.DSK` | type-tile | `16:25` |
| `SHL.ENT.011.027.DSK` | bento/command-card | `235:6800` |
| `SHL.ENT.011.096.DSK` | Dewey code chip (`dewey-code`) | `5:128` |
| `SHL.ENT.011.098.DSK` | icon-tile | `949:18412` |
| `SHL.ENT.011.099.DSK` | scrollbar | `968:260` |
| `SHL.ENT.011.143.DSK` | file-dropzone | `725:496` |
| `SHL.ENT.011.144.DSK` | A to Z jump strip (`az-strip`) | `1616:633` |
| `SHL.ENT.011.145.DSK` | Review arrow, design file only (`.review-arrow`) | `1739:28` |
| `SHL.ENT.011.146.DSK` | One letter of the A to Z jump strip (`az-letter`) | — |
| `SHL.ENT.011.147.DSK` | `menu/select-list`: the open list of `menu/select` | `2558:2306` |
| `SHL.ENT.011.210.DSK` | Forward button in the top bar | `1534:2878` |
| `SHL.DOK.310.101.DSK` | App tile: Start menu, Home and Dock placements (`app`) | `389:261` |
| `SHL.BNT.010.101.DSK` | Bento card, all sizes (`bento-card`) | `1019:58` |
| `SHL.BNT.010.102.DSK` | Bento layout manager slot (`bento/grid-slot-64`) | `1040:34036` |
| `SHL.BNT.210.101.DSK` | Bento panel in a side rail (`side-rail/bento-panel`) | `1623:4233` |
| `SHL.BNT.410.001.DSK` | Bento layout manager overlay (`bento/layout-manager-overlay`) | `1040:34037` |
| `SHL.SHR.210.009.DSK` | Toolbar over shared data (`shared-data-toolbar`) | `993:1095` |
| `SHL.SET.410.004.DSK` | Vault key window (`vault-key-modal`) | `711:494` |
| `CVS.BLK.010.003.DSK` | One line of text, stand-in for the editor (`text-line`) | `1575:8082` |
| `CVS.QRY.010.003.DSK` | View menu (`view-menu`) | `392:4378` |
| `CVS.QRY.010.010.DSK` | Card properties editor (`card-preview-editor`) | `1116:5445` |
| `CVS.QRY.110.207.DSK` | Date presets in a filter (`menu-filter-date-presets`) | `313:731` |
| `CVS.QRY.210.206.DSK` | table-row | `599:774` |
| `CVS.QRY.280.203.DSK` | Timeline view part (`timeline-view`); the feature is `CVS.QRY.290.101` | `35:703` |
| `CVS.QRY.280.204.DSK` | Timeline bar part (`timeline-bar`) | `35:697` |
| `CVS.QRY.410.206.DSK` | New object menu in a view (`new-menu`) | `747:580` |
| `CVS.SCM.110.101.DSK` | Header of a property opened as an object (`.property-header`) | `1751:790` |
| `CVS.SCM.230.211.DSK` | Add an option to a property | `1751:35` |
| `CVS.SCM.230.212.DSK` | Include time, on a date property | `1769:18629` |
| `CVS.SCM.310.102.DSK` | Catalog row, shared by both catalogs (`catalog-row`) | `1789:1079` |
| `CVS.SCM.410.104.DSK` | Templates button in the type header | `278:15816` |
| `CVS.SCM.410.105.DSK` | Property format warning (`.property-format-warning`) | `1751:13` |
| `ENG.MBR.220.009.DSK` | Members toolbar (`members-toolbar`) | `994:1047` |
| `ENG.MBR.220.201.DSK` | Members grid page (Space settings › Members, `1228:65126`) | `1228:65126` |
| `AGT.CMD.110.203.DSK` | Agent page header | `1584:1418` |
| `AGT.CMD.310.104.DSK` | Waiting row | `1584:1504` |
| `AGT.CMD.310.105.DSK` | Agent row | `1584:1555` |
| `AGT.CMD.310.106.DSK` | Run step | `1584:1577` |
| `AGT.CMD.310.107.DSK` | Agent card | `1584:1578` |
| `AGT.CMD.310.202.DSK` | Model row | `1584:1668` |
| `AGT.PRF.110.406.DSK` | Chat header (`agent/chat-header`). `110.405` stays "credentials stay on the host" (roadmap) | `1584:1432` |
| `AGT.PRF.210.504.DSK` | Composer (`agent/composer`) | `1584:1457` |
| `AGT.PRF.210.505.DSK` | Message (`agent/message`). `210.503` stays "assistant creates objects" (roadmap) | `1584:1456` |
| `AGT.PRF.310.202.DSK` | Tool permission row (`agent/tool-grant-row`) | `1584:1628` |
| `EXT.MKT.215.201.DSK` | Marketplace tab: Apps | `936:21079` |
| `EXT.MKT.216.201.DSK` | Marketplace tab: Connectors | `936:21079` |
| `EXT.MGR.310.101.DSK` | Installed extension card | `42:52` |
| `EXT.MGR.910.101.DSK` | Empty marketplace (`marketplace-empty-state`) | `932:221` |
| `EXT.MKT.212.001.DSK` | Pack preview (`pack-preview`) | `940:1655` |
| `PLG.TPO.150.301.DSK` | Tempo: pin as header bar | `103:25` |
| `PLG.TPO.150.302.DSK` | Tempo: turn Tempo off | `103:28` |
| `PLG.TPO.310.301.DSK` | Tempo: pause | `103:37` |
| `PLG.TPO.310.302.DSK` | Tempo: skip | `103:41` |
| `PLG.TPO.310.303.DSK` | Tempo: more time | `103:45` |
| `PLG.TPO.310.304.DSK` | Tempo: up next | `103:49` |
| `PLG.TPO.310.305.DSK` | Tempo: nudge | `103:171` |
| `CVS.BLK.150.101.DSK` | Links and backlinks panel | `14:153` |
| `CVS.BLK.160.101.DSK` | Version history panel | `14:118` |
| `CVS.BLK.400.301.DSK` | Lock template | `41:231` |
| `CVS.QRY.220.301.DSK` | Kanban column menu | `278:15566` |
| `CVS.QRY.270.201.DSK` | Search the graph | `37:222` |
| `CVS.SCM.210.120.DSK` | Layout preview of a type (`type-layout-preview`, `type-template-preview`) | `98:567` |
| `CVS.SCM.210.203.DSK` | Object type catalog, on the Types page (`object-type-catalog`) | `1616:1006` |
| `CVS.SCM.220.205.DSK` | Template label (`template-card`) | `41:149` |
| `CVS.SCM.230.101.DSK` | Property catalog, on the Properties page (`property-catalog`) | `1616:667` |
| `CVS.SCM.230.201.DSK` | Property format | `1613:782` |
| `CVS.SCM.230.209.DSK` | Select options | `1613:784` |
| `CVS.SCM.250.201.DSK` | Optional type packs | Types page |
| `CVS.SCM.260.201.DSK` | Limit a property to one collection | `1613:809` |
| `CVS.QRY.290.101.DSK` | Timeline view, the feature behind `280.203` and `280.204` | `35:703` |

**Draft frames** (in the library file, not published)

| Code | What it is | Figma node |
|---|---|---|
| `CVS.QRY.230.003.DSK` | Schedule lane on the Tempo page | `651:3338` |
| `CVS.QRY.230.004.DSK` | Schedule lane on the Tempo page | `651:3348` |
| `CVS.QRY.230.005.DSK` | Schedule lane on the Tempo page | `651:3359` |
| `AGT.CMD.010.002.DSK` | Agent panel docked low in the right side rail | `464:6017` |
| `AGT.CMD.210.002.DSK` | Agent console | `464:6747` |
| `AGT.CMD.210.003.DSK` | Agent HQ dashboard | `464:6753` |
| `AGT.CMD.210.004.DSK` | Agents Central | `464:6759` |

**Codes already used in the app**

| Code | What it is |
|---|---|
| `ENG.MBR.220.201.COR` | Space members list, invite and leave, as access rights in the vault |
| `AGT.RUN.010.201.DSK` | Plugin settings hold no AI switch; the old settings file moves over on first start |
| `CVS.BLK.120.103.DSK` | The type's Header properties show after the type name |
| `CVS.BLK.120.301.DSK` | Tip on a header property |
| `CVS.QRY.130.101.DSK` | Filter chips and Clear all |
| `CVS.QRY.210.106.DSK` | More column summaries |
| `CVS.QRY.910.001.DSK` | Empty view creates a row |
| `CVS.SCM.110.202.DSK` | Delete type dialog |
| `CVS.SCM.110.203.DSK` | Removing a property from a type keeps its values |
| `CVS.SCM.210.204.DSK` | Layout settings are saved on the type |
| `CVS.SCM.230.102.DSK` | Property name field |
| `CVS.SCM.240.201.DSK` | Default type menu for a Space |
| `SHL.ENT.040.201.DSK` | Vault key field |
| `SHL.ENT.070.001.LNX` | Wayland is the preferred display backend |
| `SHL.ENT.070.002.LNX` | The app id stays the same |
| `SHL.ENT.070.003.LNX` | The layout holds from 360 × 480 |
| `SHL.ENT.070.004.LNX` | No second top-level window |
| `SHL.ENT.070.005.LNX` | A scale factor keeps the logical layout |
| `SHL.ENT.070.006.LNX` | No shortcuts on the Super key |
| `SHL.ENT.080.201.LNX` | System folders follow their overrides |
| `SHL.ENT.080.202.LNX` | An older vault moves over once |
| `SHL.ENT.080.203.LNX` | A second start passes its link to the first |
| `SHL.ENT.090.201.LNX` | File dialogs use the system portal |
| `SHL.ENT.090.202.LNX` | Clipboard round trip |
| `SHL.ENT.095.001.LNX` | The desktop entry matches the app id |
| `SHL.ENT.095.002.LNX` | App icons exist and are valid |
| `SHL.ENT.095.201.LNX` | `central:` links open the app |
| `SHL.ENT.095.202.LNX` | `central --version` works on a release build |
| `SHL.ENT.900.201.LNX` | A crash report holds no object content |
| `ENG.SYN.230.201.COR` | The recovery phrase has 12 words and a checksum |
| `ENG.SYN.230.202.COR` | The same phrase gives the same identity |
| `ENG.SYN.230.203.COR` | A device certificate verifies |
| `ENG.SYN.230.204.COR` | Space keys wrap and unwrap |
| `ENG.SYN.230.401.COR` | A changed or misplaced payload fails |
| `ENG.SYN.230.402.COR` | A routing key cannot open content |
| `ENG.NET.110.201.COR` | Central Network vault ID derives from the wrap key |
| `ENG.NET.110.202.COR` | Central Network username registers through the bridge |
| `ENG.SYN.240.101.COR` | Showing the phrase returns the original |
| `ENG.SYN.240.201.COR` | Secret store round trip |
| `ENG.SYN.240.202.COR` | The sealed file store needs a passphrase and is private to the user |
| `ENG.SYN.240.203.COR` | The PIN itself is not stored |
| `ENG.SYN.240.204.COR` | Debug output hides secrets |
| `ENG.SYN.240.205.COR` | The vault key stays in the system's key store for this person only, apart from the vault data |
| `ENG.VLT.320.284.COR` | Property: Up |
| `ENG.VLT.320.285.COR` | Property: Across |
| `ENG.VLT.320.286.COR` | Property: Library |
| `ENG.VLT.320.287.COR` | Property: Full width |
| `ENG.VLT.320.288.COR` | Property: Properties view |
| `ENG.VLT.320.290.COR` | Properties of an agent run, `290` to `299` |
| `ENG.VLT.321.201.COR` | Property: Rule text |
| `ENG.VLT.321.202.COR` | Property: Rule agent |
| `ENG.VLT.330.101.COR` | System properties have stable keys |
| `ENG.VLT.330.201.COR` | Type as an object |
| `ENG.VLT.330.202.COR` | Property as an object |
| `ENG.VLT.330.203.COR` | Select option as an object |
| `ENG.VLT.330.204.COR` | Object lists respect types and limits |
| `ENG.VLT.330.205.COR` | Property formats are checked |
| `ENG.VLT.330.206.COR` | Space member as an object |
| `ENG.VLT.330.207.COR` | The old side tables are gone |
| `ENG.VLT.340.101.COR` | A view filters, sorts, groups and sums |
| `ENG.VLT.340.102.COR` | Derived object links |
| `ENG.VLT.340.103.COR` | Dates as objects |
| `ENG.VLT.340.201.COR` | Views merge across devices |
| `ENG.VLT.340.202.COR` | Collection order merges |
| `ENG.VLT.340.203.COR` | Bin and favorites sync |
| `ENG.VLT.340.204.COR` | Files as objects |
| `ENG.VLT.340.205.COR` | Older view tests still pass |
| `ENG.VLT.350.101.COR` | Outline, headings, count and find |
| `ENG.VLT.350.201.COR` | Tree order, and no loops |
| `ENG.VLT.350.202.COR` | Two people typing in one block merges |
| `ENG.VLT.350.203.COR` | A text mark survives an insert before it |
| `ENG.VLT.350.204.COR` | Each edit is one change |
| `ENG.VLT.350.205.COR` | Undo and redo |
| `ENG.VLT.350.206.COR` | Container blocks hold children |
| `ENG.VLT.350.207.COR` | The old flat list migrates |
| `ENG.VLT.350.208.COR` | Markdown round trip |
| `DEV.TST.060.101.BLD` | Screenshot tests without a window |
| `DEV.TST.060.201.BLD` | Layout matches Figma within 1px |
| `DEV.TST.060.202.BLD` | Pixels match the approved pictures |
| `DEV.TST.060.203.BLD` | Figma likeness score, report only |
| `DEV.TST.060.301.BLD` | Script that exports the Figma pictures |
| `DEV.OPS.030.101.BLD` | Arch package info matches its build file |
| `DEV.OPS.030.201.BLD` | Arch source package installs the expected files |
| `DEV.OPS.030.202.BLD` | Arch binary package has a real checksum |
| `DEV.OPS.030.203.BLD` | Arch git package follows `staging` |
| `DEV.OPS.030.204.BLD` | Contents of the release archive |
| `DEV.OPS.060.101.BLD` | Developer guide sections and link check (#210) |
| `DEV.OPS.060.102.LNX` | Linux package folder |
| `DEV.OPS.060.103.MAC` | Mac package folder |
| `DEV.OPS.060.104.AND` | Android package folder |
| `DEV.OPS.060.105.IOS` | iPhone package folder |
| `DEV.OPS.060.106.SVR` | Server package folder |
| `DEV.OPS.060.107.WEB` | Web package folder |

**Approved from the inbox, not built yet**

| Code | What it is |
|---|---|
| `AGT.SKL.210.201.DSK` | Skill details and the switch that turns a skill on, in Agents Central |
| `PLG.TPO.410.101.AND` | Tempo on a Wear OS watch |
| `PLG.TPO.210.201.MOB` | Tempo on a phone |
| `DEV.OPS.070.101.BLD` | Central promo video |
| `PLG.GIT.610.201.DSK` | GitHub Projects connector |

### 8.16 Codes added 5.1.0

Library parts that had no code of their own. "Draft" parts wait for Powerline's review in Figma.

| Code | What it is | Figma node |
|---|---|---|
| `SHL.RAL.001.302.DSK` | Side rail at three, two or one column (`side-rail/icon-rail`, draft) | `1840:14668` |
| `SHL.RAL.360.003.DSK` | A rail list or editor as one button, for rails under four columns (`side-rail/icon-button`, draft) | `1840:14501` |
| `CVS.QRY.010.011.DSK` | View name button in the view toolbar (`view-name-button`) | `759:456` |
| `CVS.QRY.210.207.DSK` | Header row of the grid (`grid-header`) | `771:1753` |
| `CVS.QRY.220.206.DSK` | Kanban column (`kanban-column`) | `34:236` |
| `CVS.QRY.240.105.DSK` | Gallery card (`gallery-card`) | `34:136` |
| `CVS.SCM.010.102.DSK` | Type row in the types list (`type-list-row`) | `16:80` |
| `CVS.BLK.120.303.DSK` | Text button for a property in the object header (`header-prop-button`) | `884:420` |
| `CVS.BLK.210.004.DSK` | Block handle at the left edge of a block (`editor/block-handle`) | `883:418` |
| `PLG.TPO.210.202.DSK` | Title and total time of unscheduled tasks (`tempo/unscheduled-header`, draft) | `1883:33058` |
| `PLG.TPO.210.203.DSK` | Unscheduled tasks card (`tempo/unscheduled`, draft) | `1883:33067` |

### 8.17 Codes added 8.1.0

The extension hub screen (Extensions: extension hub), layout 2, picked by Powerline 2026-12-29. Figma screens are on the `--- Screens` page of Central — Screens & Workflows.

| Code | What it is | Figma node |
|---|---|---|
| `EXT.MGR.010.001.DSK` | Extension hub: screen for one installed item | screen, no library part |
| `EXT.MGR.110.101.DSK` | Extension hub: search installed | `2702:2966` |
| `EXT.MGR.120.201.DSK` | Extension hub: item header with Remove and on/off (`extension-header`) | `2702:2967` |
| `EXT.MGR.220.101.DSK` | Extension hub: installed list in the left side rail (`side-rail/extension-hub`) | `2702:2966` |
| `EXT.MGR.410.101.DSK` | Extension hub: remove extension dialog (`remove-extension-dialog`) | `2702:2987` |

---

## 9. Core vs extensions and the full legend (promoted in 2.0.0)

Promoted from `dewey-proposed.md` on 2026-12-13 (CNTRL-T-042, #375, PR #376) on Powerline's instruction. Decision detail (the per-layer batches, multiplayer, hub and peer-to-peer decisions) stays in `dewey-proposed.md` as the decision record.

**Reading the code tree.** The module letters in §4 rows were written before 2.0.0. Where a module was renamed, moved or retired, §9.3 gives the new module; the CCC and III numbers carry over unchanged. Code and tests still use some old module letters; moving them is tracked per item (for example #425).

### 9.1 The rule and the split

> **If Central runs without it, it is an extension.** Everything else is core.

**Core (the Central app)**

Core is what the Central app needs to start, open a vault and show objects. It ships with the app, not through the Marketplace.

| Part | Layer / module | Today | Notes |
|---|---|---|---|
| Shell (dock, app rail, title bar, top bar, right side rail, vault entry, settings, Bentos, start menu, tutorial, panels, share button) | `SHL.*` | Adopted, with the module changes in **SHL module decisions** below | `apps/central-shell`. |
| Canvas (blocks, dashboards, query views, schema, views) | `CVS.*` | Adopted | `CVS.BLK` (Block Editor), `CVS.QRY` (Query Views Engine), `CVS.SCM` (Schema, Types & Templates), plus the views below. Panels moved to `SHL.BNT` (Bento) and `SHL.SET.420`, and sharing split into `ENG.PRM` (Permissions & Sharing Data) and `SHL.SHR` (Share); see **CVS module decisions**. |
| **Views**: table, Kanban, calendar, grid, graph | `CVS.TBL` (Table View), `CVS.KAN` (Kanban View), `CVS.CAL` (Calendar View), `CVS.GRD` (Grid View), `CVS.GPH` (Graph View) | Not built as modules | See the view stubs below. |
| Engines: vault, objects, types, properties | `ENG.VLT` (Vault Core) | Adopted | Objects, types and properties are already `ENG.VLT.3xx` codes (`crates/db-core`). No new module proposed. |
| Engines: sync | `ENG.SYN` (P2P Sync & UCAN) | Adopted | `crates/db-sync`. |
| Engines: sharing and permissions data | `ENG.PRM` (Permissions & Sharing Data) | Not built as a module | Data half of the retired `CVS.SHR` (Privacy & Sharing, retired); works headless. See **CVS module decisions**. |
| Engines: media and file storage, extension host, local search | `ENG.CAS` (CAS Media), `ENG.EXH` (Extension Host), `ENG.SRH` (Vault Search) | `CAS` adopted; `EXH` (was `EXT`, before that `XRT`); `SRH` not built | Supporting engines, stay core. The vector store moved out to `AGT.VEC` (AI memory). |
| Shell binary | `apps/central-shell` hosts every `SHL.*` module | Adopted | Its old window-host code `SHL.HST` (Window Host & Design Tokens, retired) is now `SHL.ENT` (vault entry); the binary itself has no module code in this proposal. |
| Server | `ENG.SRV` (Headless Server Node) | Adopted | `apps/server-node`. |

**Extensions umbrella:** `TOL` (Tools), `PCK` (Packs), `PLG` (Plugins), `AGT` (Agent), `APP` (Applications), `EXT` (Extensions area), `HUB` (Community Hub). Each extension is its own root-level crate. `DEV` (`DEV.OPS`, `DEV.TST`) is dev tooling, not shipped.

**Third-party codes (X-ID grammar, resolved 2026-12-13).** First-party modules use three letters in the `MMM` slot. Third-party hubs, packs and plugins get a registry-assigned ID: the letter `X` plus four digits (for example `X0042`), assigned when the item first registers; its packs are numbered under it. Three-letter codes stay reserved for first-party. The grep regex becomes `\b[A-Z]{3}\.(?:[A-Z]{3}|X\d{4})\.\d{3}\.\d{3}\.[A-Z]{3}(?:-\d{3})?\b`, which still matches every existing code. The registry service itself is not designed yet.

**Organization replaces Company** as an object type (short form Org), same slot `ENG.VLT.310.206`. One type catalog defines every type once; packs only switch types on and mark them required. Docs are updated and the code enum is now `ObjectType::Organization` (PR #440). The catalog (`docs/catalog/types.md`) uses the same slot, `310.206`; approved 2026-12-14.

### 9.2 Full legend (every layer and module)

| Layer | Name |
|---|---|
| `SHL` | Shell Frame |
| `CVS` | Core Canvas |
| `ENG` | Engines |
| `DEV` | Dev Tooling |
| `TOL` | Installed Tools |
| `PCK` | Installed Packs |
| `PLG` | Installed Plugins & Connectors |
| `AGT` | Agent & Agent Spaces |
| `APP` | Applications |
| `EXT` | Extensions |
| `HUB` | Community Hub |

| Layer | Module | Name | Short description |
|---|---|---|---|
| `SHL` | `SHL.ENT` | Vault Entry | Vault unlock and entry: vault key field and the first window the user sees. |
| `SHL` | `SHL.TUT` | Tutorial | Tutorial and getting-started flow (stub). |
| `SHL` | `SHL.DOK` | Dock | The dock of apps and channels (leftmost rail). |
| `SHL` | `SHL.RAL` | Side rails | The left and right side rails and what pops out of them (4.0.0). |
| `SHL` | `SHL.ARL` | App Rail *(retired)* | Now `SHL.RAL` (§9.4). |
| `SHL` | `SHL.CRL` | Context Rail *(retired)* | Now `SHL.RAL` (§9.4). Was `SHL.RSB` / `SHL.INS` / `SHL.CXR`. |
| `SHL` | `SHL.TTL` | Title Bar | Title bar: the Central menu, the tab bar and the window controls (close, maximize, minimize). |
| `SHL` | `SHL.TOP` | Top Bar | The new top bar (second of the two bars). |
| `SHL` | `SHL.BNT` | Bento | Bento cards and layout primitives in Team Library (e.g. `SHL.BNT.010.101` `bento-card`); product successor to retired **`SHL.WGT`**. |
| `SHL` | `SHL.WGT` | Widgets *(retired)* | Now `SHL.BNT`. `110.001` and `310.001` are archived in Figma; `410.101` is `SHL.BNT.410.101` since 5.0.0. |
| `SHL` | `SHL.SET` | Settings & Vault Admin | Settings windows and vault administration. |
| `SHL` | `SHL.STM` | Start Menu | Start menu (stub). |
| `SHL` | `SHL.PNL` | Panels *(retired)* | Plugin panels are now `SHL.BNT.050`; plugin setup is `SHL.SET.420` (§9.4). |
| `SHL` | `SHL.CFL` | Conflict Card | Card in the top slot of the left side rail (`SHL.RAL.020.003`), in flow, shown only when sync cannot settle a clash itself: pick a winner for a multi-value conflict. |
| `SHL` | `SHL.SHR` | Share | The share dialog (UI): the two-function share button, share out, and view or edit permissions. The rules behind it live in `ENG.PRM`. |
| `SHL` | `SHL.NTF` | Notifications | Notification center in the shell: mentions, invites, replies. |
| `CVS` | `CVS.BLK` | Block Editor | Block editor canvas: notes, blocks, object header and properties. |
| `CVS` | `CVS.COE` | Co-editing | Live cursors, selections and "who is editing" markers on the canvas, on top of the CRDT sync. |
| `CVS` | `CVS.DSH` | Dashboard Canvas *(retired)* | Now `SHL.BNT` (7.0.0, §9.5). |
| `CVS` | `CVS.QRY` | Query Views Engine | Query views over objects. |
| `CVS` | `CVS.SCM` | Schema, Types & Templates | Object types, properties, templates and the type library. |
| `CVS` | `CVS.TBL` | Table View | Table view. |
| `CVS` | `CVS.KAN` | Kanban View | Kanban view. |
| `CVS` | `CVS.CAL` | Calendar View | Calendar view. |
| `CVS` | `CVS.GRD` | Grid View | Grid view. |
| `CVS` | `CVS.GPH` | Graph View | Graph view. |
| `ENG` | `ENG.VLT` | Vault Core | Vault core: objects, types, properties, CRDT store (`crates/db-core`). |
| `ENG` | `ENG.SYN` | P2P Sync & UCAN | Peer-to-peer sync: Ed25519, UCAN, Iroh QUIC (`crates/db-sync`). |
| `ENG` | `ENG.PRS` | Presence | Who is online and where: presence state per Space and object, typing and cursor positions, sent over the sync engine. |
| `ENG` | `ENG.MBR` | Members & Roles | Members of a shared Space, their roles, invites, join and leave; roles are enforced through `ENG.PRM`. |
| `ENG` | `ENG.SWM` | Swarm | Peer hosting: members' devices serve encrypted, signed chat chunks when the owner is offline; consent, storage and bandwidth caps, Wi-Fi only by default. |
| `ENG` | `ENG.RDV` | Rendezvous | Introduces peers and relays when they cannot connect directly. |
| `ENG` | `ENG.RET` | Retention & Expiry | Per-type retention property and optional per-object expiry date; peers drop copies when something expires or is deleted. |
| `ENG` | `ENG.CAS` | CAS Media | Content-addressed media and file storage: BLAKE3, thumbnails, lazy fetch (`crates/storage-cas`). |
| `ENG` | `ENG.EXH` | Extension Host | Extension host: Wasm and IPC plugin runtime plus the plugin SDK (`crates/ext-runtime`, `crates/plugin-sdk`). |
| `ENG` | `ENG.SRH` | Vault Search | Local full-text search of the vault database, built into the binary (Tantivy, not Elasticsearch). |
| `ENG` | `ENG.SRV` | Headless Server Node | Headless Docker / NAS server node: relay, CAS, intake, agent-ask (`apps/server-node`). |
| `ENG` | `ENG.PRM` | Permissions & Sharing Data | Permission rules (security logic): a "where it's shared" property on every object plus a permissions table; works headless. The share dialog (UI) is `SHL.SHR`. |
| `DEV` | `DEV.OPS` | DevOps & Docs | Builds, releases, docs and Dewey gates, Windows installer. |
| `DEV` | `DEV.TST` | Smoke Tests | Smoke tests: Slint UI smoke harness, release smoke tests. |
| `TOL` | `TOL.CLK` | Clock | Basic clock tool. |
| `TOL` | `TOL.TMR` | Timer | Basic timer tool. |
| `TOL` | `TOL.CLC` | Finance & Tax Calculators | Finance and tax calculators. |
| `TOL` | `TOL.POL` | Polls | Polls and voting, meant for community hubs and supplied by the hub. |
| `PCK` | `PCK.CRM` | Sovereign CRM Pack | First-party CRM pack. |
| `PCK` | `PCK.JRN` | Second-Brain Journal Pack | First-party journal pack. |
| `PLG` | `PLG.BNK` | Bank Connect | Bank connect: ledger extension plugin, connector subtype (`plugins/finance`). |
| `PLG` | `PLG.INV` | Invoicing | Invoicing: ledger extension plugin. |
| `PLG` | `PLG.PAY` | Payroll | Payroll: ledger extension plugin. |
| `PLG` | `PLG.TAX` | Tax | Tax: ledger extension plugin. |
| `PLG` | `PLG.GML` | Gmail | Gmail connector. |
| `PLG` | `PLG.GCL` | Google Calendar | Google Calendar connector. |
| `PLG` | `PLG.NFC` | Solana-NFC Hardware | NFC hardware connector (`extensions/hw-solana-nfc`). |
| `PLG` | `PLG.MED` | Media-Automation | Media automation connector: DaVinci / OBS IPC (`extensions/hw-media-automation`, a stub `src/lib.rs`). |
| `PLG` | `PLG.ATP` | Anytype MCP | Anytype MCP connector (`extensions/conn-anytype-mcp`). |
| `PLG` | `PLG.GIT` | GitHub | Full GitHub plugin: all GitHub read and write permissions and connector work (issues, pull requests, Projects, repositories), not just the Kanban. |
| `PLG` | `PLG.CHT` | Chat | Chat between people and with agents: channels, direct messages, threads, mentions. Agents join as participants, so agent chat (and Central Talk voice dictation) depends on this plugin. |
| `PLG` | `PLG.BRD` | Boards | Discussion boards and topics for a Space or hub. |
| `PLG` | `PLG.TPO` | Tempo | Tempo time blocking: pre-installed plugin (`plugins/tempo`, #317 / #319). |
| `AGT` | `AGT.CMD` | Agents Central | Agents Central: the global agent space, its chat and canvas. |
| `AGT` | `AGT.PRF` | Agent Profile | Each agent's own profile (`plugins/ai/ui/agt/prf.slint`, component `AgtProfileView`): system prompt, routing and temperature, Space memory lock, tool grants, conversation thread, approval card. |
| `AGT` | `AGT.RTR` | Model Router & Memory | Dual-model router, provider layer, ACP adapter, outside MCP client, one-shot CLI (`plugins/ai/src/agent/`). |
| `AGT` | `AGT.BYK` | Bring-Your-Own Keys | Bring-your-own AI provider keys for the agent. |
| `AGT` | `AGT.VCE` | Voice Providers | Voice model providers: STT and TTS, including the remote speech endpoints (`AGT.VCE.610.103`, `630.104`). |
| `AGT` | `AGT.VEC` | Vector Store | Vector and semantic search for AI memory; lives with the AI (`plugins/ai/src/memory`). |
| `AGT` | `AGT.RUN` | Agent Run | Agent run core: crate manifest and registration, policy gate, rules, delegation, child-process supervisor. |
| `AGT` | `AGT.SKL` | Skills | Agent skills; agent-only, not listed in the Marketplace. |
| `APP` | `APP.LDG` | Ledger | Finance core: accounts, transactions, budgets, reports. |
| `EXT` | `EXT.MKT` | Marketplace | Getting new things. Frame and search (`010`, `110`); one tab per kind, the tab as the last `CCC` digit: Hubs `211`, Packs `212`, Plugins `213`, Tools `214`, Apps `215`, Connectors `216`, Templates `217` (deferred). Connectors keep their `PLG.*` codes. |
| `EXT` | `EXT.MGR` | Extension hub (manager) | What is already installed on this device, its settings, and the empty state (5.0.0, renamed 8.0.0). |
| `HUB` | `HUB.CUS` | Custom User-Hosted Hub | User-hosted community hub. |
| `HUB` | `HUB.HST` | Hub Host | The hub server role: holds the full chat history for its Spaces, is the source of truth, and acts as the rendezvous point (via `ENG.RDV`). |
| `HUB` | `HUB.TMP` | Community Templates | Community surface templates (dashboards, canvas presets). |
| `HUB` | `HUB.COM` | Community Types & Properties | Community-uploaded object types and properties. |
| `HUB` | `HUB.SWS` | Shared Workspaces | Shared community workspaces. |
| `HUB` | `HUB.PCK` | Community Packs | Community pack upload and publish. |
| `HUB` | `HUB.LYT` | Layouts & Dashboards | Layout and dashboard product contributions. |
| `HUB` | `HUB.TOL` | Community Tools | Community tool upload and publish. |

### 9.3 Old to new crosswalk (superseded codes)

| Withdrawn | Superseded by | Source |
|---|---|---|
| `SHL.APP` (module) | **`APP`** layer + per-app `APP.<MMM>` modules | #366, PR #367 |
| `MKT.SKL` (module) | **`AGT.SKL`** | #366, PR #367; Joshua 2026-12-12 |
| `APP.SKL` (module) | **`AGT.SKL`** | #366, PR #367; **Approved by Joshua (Powerline), 2026-12-12** |
| `MKT.CNP` (module) | **(withdrawn)** — connectors are plugins and keep `PLG.*` codes. The marketplace window has a Connectors tab in the Figma library, coded `MKT.CON` (5.0.0), now `EXT.MKT.216` (8.0.0) | #366, PR #367; decision §1 withdrawn Joshua 2026-12-12 |
| `MKT.EXT` (module) | **(withdrawn)**, then superseded 8.0.0: the 2026-12-12 "unified Marketplace, no separate Extensions view" decision is replaced by the `EXT` layer (Powerline, 2026-12-29) | #366, PR #367; decision §2 revised Joshua 2026-12-12; Powerline 2026-12-29 |
| `COM` layer | **`HUB` layer** | #366, PR #367 |
| `SHL.HST` (Window Host & Design Tokens, retired) | **`SHL.ENT`** (Vault Entry) | CNTRL-T-042, #375, 2026-12-13 |
| `SHL.CHN` (Zone 1 Channels Rail, retired) | **`SHL.DOK`** (Dock) | CNTRL-T-042, #375, 2026-12-13 |
| `SHL.SPC` (Zone 2 Space Sidebar, retired) | `SHL.ARL` (App Rail), then **`SHL.RAL`** (Side rails, 4.0.0) | CNTRL-T-042, #375, 2026-12-13 |
| `SHL.TOP` (old title bar meaning) | **`SHL.TTL`** (Title Bar); `SHL.TOP` (Top Bar) is reused for the new top bar | CNTRL-T-042, #375, 2026-12-13 |
| `SHL.RSB` (Zone 5 Right Sidebar, retired) | `SHL.INS` / `SHL.CXR` / `SHL.CRL` (Context Rail), then **`SHL.RAL`** (Side rails, 4.0.0) | CNTRL-T-042, #375, 2026-12-13; CNTRL-T-050, 2026-12-25; CNTRL-T-067, 2026-12-26 |
| `SHL.INS` (Inspector, retired) | `SHL.CXR`, `SHL.CRL`, then **`SHL.RAL`** (Side rails, 4.0.0) | CNTRL-T-050, 2026-12-25; CNTRL-T-067, 2026-12-26 |
| `SHL.CXR` (Context Rail module, 2.2.1–2.4) | `SHL.CRL` (3.0.0), then **`SHL.RAL`** (Side rails, 4.0.0) | CNTRL-T-067, #768, 2026-12-26 |
| `SHL.ARL.110.201.DSK` as workspace-header (2.2.0) | **`SHL.ARL.110.204.DSK`** | CNTRL-T-050, 2026-12-25 |
| `SHL.ARL.230.104.DSK` as widget · Bin (2.2.0) | **`SHL.ARL.230.106.DSK`** | CNTRL-T-050, 2026-12-25 |
| `CVS.QRY.270.102.DSK` as graph-node (2.2.0) | **`CVS.QRY.270.105.DSK`** | CNTRL-T-050, 2026-12-25 |
| `SHL.SPC.260.101.DSK` (roadmap / sprint 29; wrong mount) | **`CVS.QRY.210.101.DSK`** (All Objects page) | #449, CNTRL-F-138, 2026-12-26 |
| `SHL.ARL.260.101` (unpromoted) | **`CVS.QRY.210.101.DSK`** | #449, CNTRL-F-138, 2026-12-26 |
| `SHL.ENT.011.130–139.DSK` as `button/top-bar` (Figma draft only) | **`SHL.ENT.011.200–209.DSK`** | CNTRL-T-067, #768, 2026-12-26 |
| `CVS.CLD` (stub, never adopted) | **`CVS.CAL`** (Calendar View) | CNTRL-T-042, #375, 2026-12-13 |
| `CVS.SHR.*` UI slots `110.101`, `110.102`, `210.101` to `210.103`, `210.401`, `230.201`, `250.101`, `250.401`, `270.101`, `410.401`, `420.401`, `910.101` (renumbered 2026-12-14, CNTRL-T-049) | **`SHL.SHR.*`** (same CCC.III.PPP, `.DSK`); no slot duplicated an existing `SHL.SHR` or `ENG.PRM` slot, so nothing was folded | CNTRL-T-049, 2026-12-14 |
| `CVS.SHR.*` member slots `220.101`, `220.201`, `220.202`, `230.202` (renumbered 2026-12-14, CNTRL-T-049) | **`ENG.MBR.*`** (same CCC.III, `.COR`): member card, members list, hand space root, remove member | CNTRL-T-049, 2026-12-14 |
| `CVS.SHR` (Privacy & Sharing, retired) | **`ENG.PRM`** (permission rules, security logic) + **`SHL.SHR`** (share dialog, UI) | CNTRL-T-042, #375, 2026-12-13; split approved 2026-12-14 |
| `CVS.PNL` (Plugin Panels, retired) | `SHL.PNL`, then **`SHL.BNT.050`** and **`SHL.SET.420`** (4.0.0) | CNTRL-T-042, #375, 2026-12-13 |
| `ENG.XRT` (Wasm/IPC Host, retired) | **`ENG.EXT`** (Extension Host) | CNTRL-T-042, #375, 2026-12-13 |
| `ENG.VEC` (Vector Store, retired) | **`AGT.VEC`** (Vector Store) | CNTRL-T-042, #375, 2026-12-13 |
| `ENG.OPS` (DevOps & Docs, retired) | **`DEV.OPS`** (DevOps & Docs) | CNTRL-T-042, #375, 2026-12-13 |
| `ENG.QAH` (Smoke QA, retired) | **`DEV.TST`** (Smoke Tests) | CNTRL-T-042, #375, 2026-12-13 |
| `TOL.CAL` (Finance & Tax Calculators, retired) | **`TOL.CLC`** (Finance & Tax Calculators) | CNTRL-T-042, #375, 2026-12-13 |
| `TOL.TIM` (Time-Engine, retired) | **`PLG.TPO`** (Tempo, pre-installed plugin) | CNTRL-T-042, #375, 2026-12-13 |
| `APP.TIM` (candidate, retired) | **`PLG.TPO`** (Tempo); watch and phone are platform suffixes | CNTRL-T-042, #375, 2026-12-13 |
| `PLG.TPO` (Tempo, proposed earlier the same day, withdrawn) | **`PLG.TPO`** (Tempo); `TMP` stays reserved for templates | CNTRL-T-042, #375, 2026-12-13 |
| `APP.WOS`, `APP.PHN` (proposed earlier the same day, withdrawn) | **`PLG.TPO`** with platform suffix `.AND` / `.MOB` | CNTRL-T-042, #375, 2026-12-13 |
| `PLG.AIX` (Central AI Plugin, retired) | **`AGT`** (the optional crate itself); old slots re-mapped later | CNTRL-T-042, #375, 2026-12-13 |
| `PLG.BYK` (Bring-Your-Own Keys, retired) | **`AGT.BYK`** (Bring-Your-Own Keys) | CNTRL-T-042, #375, 2026-12-13 |
| `PLG.VCE` (Voice Providers, retired) | **`AGT.VCE`** (Voice Providers) | CNTRL-T-042, #375, 2026-12-13 |
| `PLG.CTK` (Central Talk, retired) | **`AGT.CTK`** (Central Talk) | CNTRL-T-042, #375, 2026-12-13 |
| `APP.AGT` (Agent CC, deprecated) | **`AGT`** (Agent CC UI is `AGT.CMD`) | CNTRL-T-042, #375, 2026-12-13 |
| `APP.AGT.210.201.DSK` (Agent CC canvas slot, deprecated) | **`AGT.CMD.210.209.DSK`** | CNTRL-T-042, #375, 2026-12-13 |
| `AGT.ARB` (CRDT Conflict Arbiter, retired) | **`SHL.CFL`** (Conflict Card) | CNTRL-T-042, #375, 2026-12-13 |
| `AGT.CTK` (Central Talk, retired) | **`PLG.CHT`** (Chat): agents join the chat plugin as participants; voice slots `650.101` to `650.105` move with it | CNTRL-T-048, 2026-12-14 |
| `SHL.TOP.100.101`, `SHL.TOP.115.101` to `115.103`, `SHL.TOP.410.101`, `SHL.TOP.410.102` (title bar slots) | **`SHL.TTL.*`** (same CCC.III.PPP) | CNTRL-T-048, 2026-12-14 |
| `AGT.DRW` (Co-Pilot Drawer, retired) | **`AGT.CMD`** (chat panel, object chat) and **`PLG.CHT`** (voice parts, by way of `AGT.CTK`) | CNTRL-T-042, #375, 2026-12-13 |
| `AGT.OBJ` (Agent Object View) | **`AGT.PRF`** (Agent Profile); all `AGT.OBJ.*` sub-codes keep CCC.III.PPP | CNTRL-T-042, #375, 2026-12-13 |
| `APP.HST` (Shell App, candidate) | dropped; the shell stays core (`SHL`) | CNTRL-T-042, #375, 2026-12-13 |
| `APP.SRV` (Server App, candidate) | dropped; the server stays core (`ENG.SRV`) | CNTRL-T-042, #375, 2026-12-13 |
| `APP.GIT` (GitHub Kanban App, candidate) | **`PLG.GIT`** (GitHub, full plugin) | CNTRL-T-042, #375, 2026-12-13 |
| `MKT.THB`, `MKT.TPK`, `MKT.TTL`, `MKT.TPL` (the four old tab codes) | Hubs, Packs, Tools, Plugins or Templates tab: `EXT.MKT.211`, `.212`, `.214`, `.213`, `.217` | PR #367, folded into one row 2026-12-13; 8.0.0 |
| `MKT` (layer) | **`EXT`** (layer, Extensions) | 8.0.0, Powerline 2026-12-29 |
| `MKT.STR.CCC.III` | `EXT.MKT.CCC.III` (same numbers) | 8.0.0 |
| `MKT.HUB.210`, `MKT.PCK.210`, `MKT.PLG.210`, `MKT.TOL.210`, `MKT.APP.210`, `MKT.CON.210` | `EXT.MKT.211`, `.212`, `.213`, `.214`, `.215`, `.216` (`III` unchanged) | 8.0.0 |
| `MKT.PLG.110`, `.310`, `.910` | `EXT.MKT.113`, `.313`, `.913` (`III` unchanged) | 8.0.0 |
| `MKT.TOL.310`, `.910` | `EXT.MKT.314`, `.914` (`III` unchanged) | 8.0.0 |
| `MKT.INS.CCC.III` | `EXT.MGR.CCC.III` (same numbers) | 8.0.0 |
| `EXT.MGR.210.201` (installed tab in the marketplace window) | `EXT.MGR.220.101` (installed list in the extension hub's side rail) | 9.0.0 |
| `ENG.EXT` (Extension Host) | **`ENG.EXH`** (same numbers), so `EXT` means only Extensions | 8.0.0, Powerline 2026-12-29 |
| Company (type, `ENG.VLT.310.206`) | **Organization** (short form Org), same slot | CNTRL-T-042, #375, 2026-12-13 |
| `CVS.SHR.220.201.DSK` (Members list, #137) | **`ENG.MBR.220.201`** (members, data) with a Members page in Space settings (`SHL.SET`) | CNTRL-T-042, #375, 2026-12-13 (approved 2026-12-14) |
| `SHL.TOP.140.101.DSK` (sync pill, old title bar code) | `SHL.ARL.140.101.DSK`, then its `SHL.RAL` code in §9.4 | CNTRL-T-042, #375, 2026-12-13 |
| `TOL.LDG` (Ledger-Finance, retired) | **`APP.LDG`** (Ledger) | CNTRL-T-042, #375, 2026-12-13 |
| `TOL.BIL` (Billbot Invoicing, retired) | **`PLG.INV`** (Invoicing) | CNTRL-T-042, #375, 2026-12-13 |
| `APP.BIL` (proposed earlier the same day, withdrawn) | **`PLG.INV`** (Invoicing) | CNTRL-T-042, #375, 2026-12-13 |
| `TOL.VOT` (Community-Engine Voting, retired) | **`TOL.POL`** (Polls) | CNTRL-T-042, #375, 2026-12-13 |

---

**Codes changed in 5.0.0** (the module moves above now reach every code, test and file name in the app):

| Old | New | Source |
|---|---|---|
| `SHL.WGT.410.101.DSK` | `SHL.BNT.410.101.DSK` | Bento rename, 2026-12-26 |
| `AGT.ARB.410.501.DSK` | `SHL.CFL.410.501.DSK` | #375 |
| `AGT.DRW.010.001.DSK` / `.210.501` | `AGT.CMD.010.001.DSK` / `.210.501` | #375 |
| `AGT.DRW.110.101.DSK` / `.150.301` / `.210.502` | `PLG.CHT.110.101.DSK` / `.150.301` / `.210.502` | #375, then `AGT.CTK` → `PLG.CHT` |
| `ENG.QAH.060.*` | `DEV.TST.060.*` | #375 |
| `ENG.OPS.060.*` | `DEV.OPS.060.*` | #375 |
| `SHL.CHN.*` rows in §4 | `SHL.DOK.*` (same numbers) | #375 |
| `CVS.BLK.210.107.DSK` (to-do) | `CVS.BLK.210.201.DSK` | Powerline, 2026-12-25 |
| `CVS.BLK.210.201.DSK` (code) / `.210.202` (quote) | `CVS.BLK.210.202.DSK` (code) / part of `.210.306` (quote) | Powerline, 2026-12-25 |
| `SHL.ENT.011.077` / `.079` / `.084.DSK` | `SHL.ENT.011.001` / `.098` / `.016.DSK` | Same part, two codes |
| `SHL.ENT.011.007` / `.008.DSK` | `SHL.ENT.011.096` / `.142.DSK` | Dewey chip and icon button, one code each |
| `SHL.ENT.011.011.DSK` (menu base row) | `SHL.ENT.011.074.DSK` (list item) | §8.6 |
| `SHL.ENT.011.012.DSK` (nav row) | none, archived | Figma component archive, 2026-12-26 |
| `SHL.ENT.011.072` / `.075.DSK` (snackbar, app-pin) | none, archived | Figma component archive, 2026-12-26 |
| `SHL.ENT.011.073.DSK` (hover helper) | `SHL.ENT.011.059.DSK` (Tooltip) | Merged in Figma, 2026-12-26 |
| `CVS.DSH.210.101.DSK` (Global Command Center) | `CVS.DSH.210.003.DSK` (Home) for the drawn frame; `210.101` stays a planned feature | Archived in Figma, 2026-12-26 |
| `SHL.SET.080.001.DSK` (Space settings window) | `SHL.SET.070.016.DSK` (Types & Properties page) | It shared its code with the old Space settings, Powerline, 2026-12-28 |
| `SHL.SET.210.208.DSK` | Settings › Editor › Spell check switch | — |
| `SHL.SET.230.302.DSK` | APIs & MCPs: add a custom MCP server | — |
| `SHL.SET.230.303.DSK` | APIs & MCPs: add a third-party MCP server from the Marketplace | — |
| `TOL.TMP.*` on the Tempo page | `PLG.TPO.*` (same numbers) | Tempo is a plugin (§9.2) |

### 9.4 Side rail codes (4.0.0)

`SHL.ARL`, `SHL.CRL` (and its older names) and `SHL.PNL` are retired and never reused. All codes end in `.DSK`. Where several old codes merged, a value after the code (for example `@show`) keeps the parts apart.

| Code | Name | Was |
|---|---|---|
| `SHL.RAL.001.001.DSK` | Shared side rail frame, left or right | new |
| `SHL.RAL.001.002.DSK` | Both side rails around the canvas | new |
| `SHL.RAL.001.301.DSK` | Side rail resize handle | new |
| `SHL.RAL.020.001.DSK` | Left side rail: the left side rail in its default mode | `SHL.ARL.010.001`, `SHL.ARL.260.201` |
| `SHL.RAL.020.002.DSK` | Space bentos: the left side rail in Edit mode | `SHL.ARL.260.227` |
| `SHL.RAL.020.003.DSK` | Conflict card: the left side rail with a conflict in the top slot | `SHL.ARL.260.228` |
| `SHL.RAL.020.101.DSK` | Optional three-pane layout that keeps a tree visible | `SHL.ARL.270.101` |
| `SHL.RAL.020.201.DSK` | Edit the Space name, icon and description | `SHL.ARL.010.201` |
| `SHL.RAL.040.001.DSK` | Right side rail frame, one panel at a time | `SHL.CRL.010.001` |
| `SHL.RAL.040.301.DSK` | Properties button and Ctrl+Shift+R open and close the right side rail | `SHL.CRL.110.301` |
| `SHL.BNT.050.001.DSK` | Plugin panel host | `SHL.PNL.010.001` |
| `SHL.BNT.050.201.DSK` | Plugin panel node event (button, input, toggle, select) | `SHL.PNL.210.201` |
| `SHL.RAL.110.001.DSK` | Space header | `SHL.ARL.110.204` |
| `SHL.RAL.110.002.DSK` | Level header: Back row and level title (archived in Figma 2026-12-27; Menu header `110.003` replaces it) | `SHL.ARL.110.205` |
| `SHL.RAL.110.003.DSK` | Menu header: Back and New on one row | `SHL.ARL.110.206` |
| `SHL.RAL.120.201.DSK` | Space settings button beside the Space name | `SHL.ARL.120.201` |
| `SHL.RAL.120.202.DSK` | New object button | `SHL.ARL.120.202` |
| `SHL.RAL.120.204.DSK` | Settings Back button | `SHL.ARL.120.204` |
| `SHL.RAL.120.205.DSK` | New type or property button | `SHL.ARL.120.205` |
| `SHL.RAL.130.001.DSK` | List section row: name, count, open or closed | `SHL.ARL.260.226` |
| `SHL.RAL.130.002.DSK` | Right side rail section header | `SHL.CRL.110.101`, `SHL.CXR.110.101`, `SHL.INS.110.101` |
| `SHL.RAL.140.101.DSK` | Sync status pill | `SHL.ARL.140.101` |
| `SHL.RAL.210.001.DSK` | Agents section | `SHL.ARL.210.101` |
| `SHL.RAL.210.002.DSK` | Object types section | `SHL.ARL.220.101` |
| `SHL.RAL.210.003.DSK` | Favorites section | `SHL.ARL.230.101` |
| `SHL.RAL.210.004.DSK` | Saved views section | `SHL.ARL.230.102` |
| `SHL.RAL.210.005.DSK` | Tools section | `SHL.ARL.230.103` |
| `SHL.RAL.210.006.DSK` | Recent section | `SHL.ARL.260.202` |
| `SHL.RAL.210.007.DSK` | Bin link | `SHL.ARL.230.106` |
| `SHL.RAL.210.008.DSK` | Favorites only the member sees | `SHL.ARL.230.104` |
| `SHL.RAL.210.009.DSK` | Space overview pin | `SHL.ARL.110.201` |
| `SHL.RAL.210.010.DSK` | Space links | `SHL.ARL.110.203` |
| `SHL.RAL.210.011.DSK` | Pinned section: pins sit at the root folder level at the top of the left side rail, separate from Favorites and not fed from saved views (Powerline, 2026-12-28) (`space-bento/pinned`, draft) | `2403:17356` |
| `SHL.RAL.210.012.DSK` | Favorites section heading: caret, "Favorites" and a more button; click collapses the section (Powerline, 2026-12-29) (`space-bento/favorites-heading`, draft) | `2472:26072` |
| `SHL.RAL.210.102.DSK` | Show or hide empty types | `SHL.ARL.220.203`, `SHL.ARL.110.302` |
| `SHL.RAL.210.203.DSK` | Open an agent's chat | `SHL.ARL.210.201` |
| `SHL.RAL.210.204.DSK` | New agent | `SHL.ARL.210.202` |
| `SHL.RAL.210.205.DSK` | Open a type | `SHL.ARL.220.201` |
| `SHL.RAL.210.206.DSK` | New object of the selected type | `SHL.ARL.220.204` |
| `SHL.RAL.210.207.DSK` | Shared data link | `SHL.ARL.230.105` |
| `SHL.RAL.210.208.DSK` | Open today's journal | `SHL.ARL.270.201` |
| `SHL.RAL.210.209.DSK` | Space conversation entry | `SHL.ARL.320.201` |
| `SHL.RAL.210.210.DSK` | Choose what the Space opens on | `SHL.ARL.110.202` |
| `SHL.RAL.210.211.DSK` | New type button on the Types section header (draft) | `110:525` |
| `SHL.RAL.220.001.DSK` | Settings menu | `SHL.ARL.260.203` |
| `SHL.RAL.220.003.DSK` | Space settings menu | `SHL.ARL.260.205` |
| `SHL.RAL.220.004.DSK` | Settings page menu, the shared pattern | `SHL.ARL.260.204` |
| `SHL.RAL.220.011.DSK` | Settings page: Security | `SHL.ARL.260.210` |
| `SHL.RAL.220.012.DSK` | Settings page: Identity | `SHL.ARL.260.211` |
| `SHL.RAL.220.013.DSK` | Settings page: Appearance | `SHL.ARL.260.212` |
| `SHL.RAL.220.014.DSK` | Settings page: Editor | `SHL.ARL.260.213` |
| `SHL.RAL.220.015.DSK` | Settings page: Language & region | `SHL.ARL.260.214` |
| `SHL.RAL.220.016.DSK` | Settings page: Vault & storage | `SHL.ARL.260.215` |
| `SHL.RAL.220.017.DSK` | Settings page: Devices | `SHL.ARL.260.216` |
| `SHL.RAL.220.018.DSK` | Settings page: API keys | `SHL.ARL.260.217` |
| `SHL.RAL.220.019.DSK` | Settings page: Shortcuts & help | `SHL.ARL.260.218` |
| `SHL.RAL.220.020.DSK` | Settings page: Privacy & sharing | `SHL.ARL.260.219` |
| `SHL.RAL.220.021.DSK` | Settings page: Updates | `SHL.ARL.260.220` |
| `SHL.RAL.220.022.DSK` | Space page: General | `SHL.ARL.260.221` |
| `SHL.RAL.220.023.DSK` | Space page: Notifications | `SHL.ARL.260.222` |
| `SHL.RAL.220.024.DSK` | Space page: Remote storage | `SHL.ARL.260.223` |
| `SHL.RAL.220.025.DSK` | Space page: Bin | `SHL.ARL.260.224` |
| `SHL.RAL.220.026.DSK` | Space page: Removal history | `SHL.ARL.260.225` |
| `SHL.RAL.230.001.DSK` | Object types list | `SHL.ARL.260.206` |
| `SHL.RAL.230.002.DSK` | Properties list | `SHL.ARL.260.208` |
| `SHL.RAL.230.003.DSK` | Object types list with search, Added and Add (search reference) | new |
| `SHL.RAL.230.004.DSK` | Properties list with search, Added and Add (search reference) | new |
| `SHL.RAL.240.001.DSK` | Bin page | `SHL.ARL.240.201` |
| `SHL.RAL.240.002.DSK` | Bin toolbar | `SHL.ARL.240.009` |
| `SHL.RAL.240.101.DSK` | Cleanup list beside the Bin | `SHL.ARL.240.205` |
| `SHL.RAL.240.202.DSK` | Restore from the Bin | `SHL.ARL.240.202` |
| `SHL.RAL.240.203.DSK` | Delete from the Bin for good | `SHL.ARL.240.203` |
| `SHL.RAL.240.204.DSK` | Restore or delete several Bin items | `SHL.ARL.240.204`, `SHL.ARL.240.301` |
| `SHL.RAL.250.001.DSK` | Type editor | `SHL.CRL.220.101`, `SHL.ARL.260.207` |
| `SHL.RAL.250.002.DSK` | Type editor, new draft (archived in Figma 2026-12-27; `250.001` covers it) | new |
| `SHL.RAL.250.207.DSK` | Cancel and Save the type editor | `SHL.CRL.220.201` |
| `SHL.RAL.250.208.DSK` | Delete type | `SHL.CRL.220.202` |
| `SHL.RAL.260.001.DSK` | Property options, one menu | `SHL.CRL.220.102` |
| `SHL.RAL.260.002.DSK` | Property options, older copy (archived in Figma 2026-12-27; `260.001` replaces it) | `SHL.CRL.220.103`, `SHL.ARL.260.209` |
| `SHL.RAL.260.203.DSK` | Open a property as an object | new |
| `SHL.RAL.260.204.DSK` | Duplicate a property | new |
| `SHL.RAL.270.001.DSK` | Object properties panel | `SHL.CRL.210.101` |
| `SHL.RAL.270.002.DSK` | Properties on this object only | `SHL.CRL.210.202` |
| `SHL.RAL.270.202.DSK` | Edit a property value | `SHL.CRL.210.201` |
| `SHL.RAL.270.401.DSK` | Shared with row | `SHL.CRL.210.401` |
| `SHL.RAL.280.001.DSK` | Version history panel | new |
| `SHL.RAL.280.002.DSK` | Agent settings panel | new |
| `SHL.RAL.280.003.DSK` | Status panel | new |
| `SHL.RAL.280.004.DSK` | Agent pop-out panel | new |
| `SHL.RAL.280.005.DSK` | Removal history panel | new |
| `SHL.RAL.310.201.DSK` | Type name and plural fields | `SHL.CRL.310.201` |
| `SHL.RAL.310.202.DSK` | Type icon button | `SHL.CRL.310.202` |
| `SHL.RAL.320.001.DSK` | Layout settings in the type editor | `SHL.CRL.320.001` |
| `SHL.RAL.320.202.DSK` | Header position | `SHL.CRL.320.202` |
| `SHL.RAL.320.203.DSK` | Properties view: Line or List | `SHL.CRL.320.203` |
| `SHL.RAL.320.204.DSK` | Layout width | `SHL.CRL.320.204` |
| `SHL.RAL.320.205.DSK` | Description switch | `SHL.CRL.320.205` |
| `SHL.RAL.320.206.DSK` | Layout choices | `SHL.CRL.320.201` |
| `SHL.RAL.330.101.DSK` | Template cards | `SHL.CRL.330.101` |
| `SHL.RAL.330.201.DSK` | Add a template | `SHL.CRL.330.201` |
| `SHL.RAL.330.202.DSK` | Set the default template | `SHL.CRL.330.202` |
| `SHL.RAL.340.001.DSK` | Properties in the type editor | `SHL.CRL.340.001` |
| `SHL.RAL.340.003.DSK` | Property row with its placement | new |
| `SHL.RAL.340.101.DSK` | Header properties | `SHL.CRL.340.101` |
| `SHL.RAL.340.102.DSK` | Properties panel list | `SHL.CRL.340.102` |
| `SHL.RAL.340.103.DSK` | Hidden properties | `SHL.CRL.340.103` |
| `SHL.RAL.340.104.DSK` | Found in objects | `SHL.CRL.340.104` |
| `SHL.RAL.340.201.DSK` | Add or remove a property on the type | `SHL.CRL.340.201` |
| `SHL.RAL.340.301.DSK` | Move a property between sections | `SHL.CRL.340.301` |
| `SHL.RAL.350.101.DSK` | Bento board or compact links | `SHL.ARL.250.101` |
| `SHL.RAL.350.102.DSK` | Reorder, hide and add back sections | `SHL.ARL.280.101` |
| `SHL.RAL.350.201.DSK` | Bentos open their targets | `SHL.ARL.250.201`, `SHL.ARL.250.302` |
| `SHL.RAL.350.202.DSK` | Hide or remove a bento | `SHL.ARL.250.202` |
| `SHL.RAL.350.203.DSK` | Drag rail entries to reorder | `SHL.ARL.250.203` |
| `SHL.RAL.350.204.DSK` | Add a bento from an open object or a drop | `SHL.ARL.250.204`, `SHL.ARL.250.301` |
| `SHL.RAL.350.205.DSK` | Calendar, board and gallery bento layouts | `SHL.ARL.250.205` |
| `SHL.RAL.350.206.DSK` | Tree bento can hide icons | `SHL.ARL.250.206` |
| `SHL.RAL.350.207.DSK` | Edit bentos and Done | `SHL.ARL.280.201`, `SHL.ARL.260.401`, `SHL.ARL.260.402`, `SHL.ARL.260.403`, `SHL.ARL.260.404` |
| `SHL.RAL.350.208.DSK` | Edit types: show or hide each type on the left side rail (draft) | `110:525` |
| `SHL.RAL.350.301.DSK` | Drag handle in Edit mode | `SHL.ARL.260.302` |
| `SHL.RAL.350.302.DSK` | Show or hide eye in Edit mode | `SHL.ARL.260.303` |
| `SHL.RAL.360.001.DSK` | Side rail row, shared by both rails (`side-rail/row`) | new |
| `SHL.RAL.360.002.DSK` | Section arrow beside a section heading (`side-rail/section-arrow`) | new |
| `SHL.RAL.410.101.DSK` | Space switcher | `SHL.ARL.410.101` |
| `SHL.RAL.410.102.DSK` | Space menu | `SHL.ARL.420.206` |
| `SHL.RAL.410.103.DSK` | Types section menu (New type), library `left-side-rail/types-menu` (draft) | `2404:28801` |
| `SHL.RAL.410.104.DSK` | Section menu (Hide section, Manage sections) (draft) | `2409:122516` |
| `SHL.RAL.410.105.DSK` | Favorites and Recent section menu, with list or bentos (draft) | `2409:122585` |
| `SHL.RAL.410.201.DSK` | Delete a Space, name typed to confirm | `SHL.ARL.110.303` |
| `SHL.RAL.420.001.DSK` | New object menu | `SHL.ARL.420.001`, `SHL.ARL.110.301`, `SHL.ARL.420.301`, `SHL.ARL.420.401` |
| `SHL.RAL.420.005.DSK` | New object menu, row menu | new |
| `SHL.RAL.420.101.DSK` | New object menu, row button | `SHL.ARL.420.101` |
| `SHL.RAL.420.201.DSK` | Set as default | `SHL.ARL.420.201` |
| `SHL.RAL.420.202.DSK` | Open type | `SHL.ARL.420.202`, `SHL.ARL.420.204` |
| `SHL.RAL.420.205.DSK` | New object menu filter | `SHL.ARL.420.205` |
| `SHL.RAL.430.001.DSK` | Settings New menu | `SHL.ARL.120.203` |
| `SHL.RAL.430.002.DSK` | New type dialog | `SHL.ARL.220.202` |
| `SHL.RAL.440.401.DSK` | Who can see this | `SHL.CRL.410.401` |
| `SHL.SET.420.001.DSK` | Plugin setup window | `SHL.PNL.030.001` |
| `SHL.SET.420.201.DSK` | Its footer: Back, Next, Cancel, Done | `SHL.PNL.030.201` |

### 9.5 Dashboard codes (7.0.0)

`CVS.DSH` is retired: dashboards are bento layouts under `SHL.BNT` (Powerline, 2026-12-28). Old codes are never reused.

| Code | Name | Was |
|---|---|---|
| `SHL.BNT.240.101.DSK` | Command Center | `CVS.DSH.210.101.DSK` |
| `SHL.BNT.240.102.DSK` | Space Overview | `CVS.DSH.220.101.DSK` |
| `SHL.BNT.010.002.DSK` | Bento grid canvas and slot router | `CVS.DSH.010.001.DSK` |
| `SHL.BNT.110.203.DSK` | Add bento toolbar | `CVS.DSH.110.201.DSK` |
| `SHL.BNT.110.202.DSK` | Customize layout | `CVS.DSH.110.202.DSK` |
| `SHL.BNT.310.101.DSK` | Quick capture bento | `CVS.DSH.310.101.DSK` |
| `SHL.BNT.310.102.DSK` | Today schedule bento | `CVS.DSH.310.102.DSK` |
| `SHL.BNT.310.103.DSK` | Pinned objects bento | `CVS.DSH.310.103.DSK` |
| `SHL.BNT.310.104.DSK` | Storage health bento | `CVS.DSH.310.104.DSK` |
| `SHL.BNT.310.105.DSK` | File backup bento | `CVS.DSH.310.105.DSK` |
| *(none; folded into `SHL.BNT.240.101.DSK`)* | Home Command Center | `CVS.DSH.210.003.DSK` |


## Changelog

Every update to this taxonomy gets an entry here **and** a matching entry on the
Figma "Central — Team Library" **Dewey index** page changelog (its own page since 2.1.0).

### 10.0.6 (2027-01-01)

**PATCH.** Powerline, 2027-01-01 (`CNTRL-F-494`, #1209): Retired `SHL.SET.030.002.DSK` (Choose location) and `SHL.SET.240.202.DSK` (Choose / move vault folder); vault location is fixed to the app's built-in data folder and existing custom-folder vaults copy-and-verify into it automatically on startup. `SHL.SET.030.001.DSK` clarified.

### 10.0.5 (2027-01-01)

**PATCH.** Powerline, 2026-12-31 (queue item 5, Option A, #1131): Component & prose rename only, no code changes. `space-rail/*` / Space rail (`SHL.RAL.*`) is now `left-side-rail/*` / left side rail across code, tests, docs, wiring map, and live rows of this file. Historical entries stay as written.

### 10.0.4 (2027-01-01)

**PATCH.** Powerline, 2026-12-30 (queue item 11, #857, #1126): Label rename only, no code changes. "Agent CC" / "Agent Command Center" / "Multi-agent command center" (`AGT.CMD.*`, `SHL.DOK.120.201.DSK`) is now **Agents Central** across UI strings, plugin chrome, tests, docs, wiring map, and live rows of this file. Historical entries stay as written.

### 10.0.3 (2027-01-01)

**PATCH.** Powerline, 2026-12-31 (queue item 9, #1132): Label rename only, no code changes. The Home "Command Center" dashboard (`SHL.BNT.240.101.DSK`, `SHL.DOK.110.201.DSK`) is now **Home** across UI strings, tests, docs, wiring map, and live rows of this file. Historical entries stay as written.

### 10.0.2 (2026-12-31)

**PATCH.** Powerline, 2026-12-30 (voice order, #905 / CNTRL-T-077): Prose **app rail** → **left side rail** and **context rail** → **right side rail**; Team Library **context-rail*** → `right-side-rail`, `right-side-rail-property`, `right-side-rail/property-options`, `right-side-rail-section-header`. Left-side library parts stay **`space-rail/workspace-header`** and **`space-rail/space-menu`** (were `app-rail/workspace-*`); no further rename decided. No Dewey code is added, moved or retired; retired `SHL.ARL`, `SHL.CRL` and history rows stay as written.

### 10.0.1 (2026-12-30)

**PATCH.** Powerline, 2026-12-30: "Rename everything". The leftover "widget" wording is now **Bento** (dashboards and the side rails) or **panel** (the Layout, Templates and Properties frames in the editing-type sidebar), in this file, the docs and the app code. No code is added, moved or retired. The library component `menu-widget-appearance` is now `menu-bento-appearance`. Names of retired `SHL.WGT` parts and past entries stay as written.

### 9.1.0 (2026-12-30)

**MINOR.** Added `CVS.QRY.290.202` (Timeline: give an undated row dates), approved in #230.

### 9.0.1 (2026-12-30)

**PATCH.** Powerline approved the New space mock-up: the account menu (`SHL.STM.410.005`) gains a New space row that opens the New space window, which keeps its code `SHL.DOK.410.201`. No code added or moved. The Team Library has the `new-space-dialog` component again.

### 9.0.0 (2026-12-29)

**MAJOR.** Powerline: the marketplace window no longer has an Installed tab, because the extension hub (`EXT.MGR`, Extensions: manager) lists what is installed. `EXT.MGR.210.201` (installed tab) is retired; see §9.3.

### 8.1.0 (2026-12-29)

**MINOR.** Five codes for the extension hub (Extensions: manager), layout 2: `EXT.MGR.010.001` (screen), `.110.101` (search installed), `.120.201` (item header), `.220.101` (installed list in the side rail), `.410.101` (remove dialog). §8.17.

### 8.0.0 (2026-12-29)

**MAJOR.** Powerline, 2026-12-29: Marketplace is now part of **Extensions**. Layer `MKT` is replaced by layer **`EXT`** with modules `EXT.MKT` (marketplace, tabs as `CCC` `x11`–`x17`) and `EXT.MGR` (extension hub: what is installed and its settings). Extension Host `ENG.EXT` is renamed **`ENG.EXH`** so `EXT` means only Extensions. Old to new in §9.3. Supersedes the 2026-12-12 "unified Marketplace, no separate Extensions view" decision.

### 7.0.0 (2026-12-28)

**MAJOR.** On Powerline's decision, `CVS.DSH` is retired and every dashboard code moves to `SHL.BNT` (§9.5). `CVS.DSH.210.003` (Home) folds into `SHL.BNT.240.101` (Command Center). Pins and favorites are different: `SHL.RAL.210.003` is the Favorites list and `SHL.RAL.210.011` holds the pins rule. `SHL.SET.080.001` is retired: the Types & Properties page is now `SHL.SET.070.016`. 5.2.0 (#1036), 5.3.0 (#1042) and 6.0.0 (#1045) are taken.

### 5.1.0 (2026-12-27)

**MINOR.** Added eleven codes for library parts (§8.16): `SHL.RAL.001.302`, `SHL.RAL.360.003`, `CVS.QRY.010.011`, `CVS.QRY.210.207`, `CVS.QRY.220.206`, `CVS.QRY.240.105`, `CVS.SCM.010.102`, `CVS.BLK.120.303`, `CVS.BLK.210.004`, `PLG.TPO.210.202`, `PLG.TPO.210.203`. The Figma labels left on old codes in 5.0.0 are fixed.

### 5.0.0 (2026-12-27)

**MAJOR.** Every part in the Figma library now has its code here, and the Figma Dewey index and the app code use the same codes. Some Figma labels still show an old code. Codes left on retired modules moved to their successors (§9.3): `SHL.WGT` → `SHL.BNT`, `AGT.ARB` → `SHL.CFL`, `AGT.DRW` → `AGT.CMD` / `PLG.CHT`, `ENG.QAH` → `DEV.TST`, `ENG.OPS` → `DEV.OPS`, `SHL.CHN` → `SHL.DOK`. To-do is `CVS.BLK.210.201`, code `210.202`, divider `210.203`; `210.107` retired. `SHL.ENT.011.077`, `.079`, `.084` folded into `.001`, `.098`, `.016`. Added §8.15, `SHL.RAL.001.002`, `.260.203`, `.260.204`, `.360.001`, `.360.002`, `SHL.SET.080.001`–`.006`, and the modules `MKT.CON` and `MKT.INS`. Module table §3.3 now follows §9.2. The proposed inbox is empty.

### 4.7.0 (2026-12-27)

**MINOR.** Added `CVS.QRY.230.202` and `.301` (Schedule dragging).

### 4.6.0 (2026-12-27)

**MINOR.** Added `CVS.BLK.140.201` (time field in the date calendar).

### 4.5.0 (2026-12-27)

**MINOR.** Added `CVS.QRY.290.301` (Timeline drag and resize).

### 4.4.0 (2026-12-27)

**MINOR.** Added `CVS.QRY.230.101`, `290.102`, `290.302` and `290.901` (date layouts).

### 4.3.0 (2026-12-27)

**MINOR.** Added `CVS.QRY.230.102`, `.302` and `.901` (Schedule view).

### 4.2.0 (2026-12-27)

**MINOR.** Added `CVS.QRY.260.302` (Calendar month or week switch).

### 4.1.0 (2026-12-27)

**MINOR.** Added `SHL.SET.410.003` and `SHL.ENT.410.102`, approved 2026-12-25 (§8.14).

### 4.0.0 (2026-12-27)

**MAJOR.** Both side rails move to the new module `SHL.RAL`; `SHL.ARL`, `SHL.CRL` and `SHL.PNL` are retired; plugin panels move to `SHL.BNT.050` (they work on any Bento grid) and plugin setup to `SHL.SET.420`. Approved by Powerline on a call. The old to new list is §9.4.

### 3.7.0 (2026-12-27)

**MINOR.** Added `SHL.ENT.110.101`, `SHL.ENT.410.101`, `CVS.TBL.410.102`, `CVS.SCM.400.101` and `CVS.BLK.230.208` (§8.13). `SHL.SPC.420.101`, `.201`, `.202` renamed to `SHL.ARL.420.101`, `.201`, `.202`. `CVS.QRY.410.202` points to `743:161`. `SHL.SET.030.001` is Name your vault; the folder is chosen on `SHL.SET.030.002`.

### 3.6.0 (2026-12-27)

**MINOR.** 26 codes added: `SHL.SET.250.203` (Sign out row), eight Space settings codes `SHL.SET.080.201`–`080.203`, `080.301`, `080.302`, `080.401`, `080.402`, `080.501` (#498), and 17 vault entry codes `SHL.SET.010.003`–`010.012`, `020.002`, `030.002`, `050.002`–`050.004`, `060.003`, `410.005` (#555–#575).

### 3.5.0 (2026-12-27)

**MINOR.** Added **`SHL.SET.010.002.DSK`** Vault entry, Create a new space (#554).

### 3.4.0 (2026-12-27)

**MINOR.** Six codes added (§8.12): `CVS.SCM.210.110`, `CVS.SCM.010.003`, `CVS.SCM.010.004`, `CVS.BLK.120.302`, `CVS.QRY.010.009`, `CVS.BLK.110.206`. New codes no longer need Powerline's approval; only a conflict that isn't easy to decide does.

### 3.3.0 (2026-12-27)

**MINOR.** Added **`CVS.BLK.430.104.DSK`** layout-width-slider (approved by Powerline). Note text width is no longer the 728px column under `SHL.CRL.320.204`. `SHL.CFL` conflict card placement: top slot of the app rail, in flow (#451, #467).

### 3.2.0 (2026-12-26)

**MINOR.** On Powerline's approval: **`CVS.DSH.210.003.DSK`** Home Command Center promoted from `dewey-proposed.md` (#714; S&W `1502:6687`). Quick-capture menu **`SHL.TOP.130.202.DSK`** retired (#517); it was never listed here, and its use in code and tests is removed separately. Collection chips menu **`CVS.QRY.430.101.DSK`** retired (#543).

### 3.1.0 (2026-12-26)

**MINOR.** Notification codes on Powerline's approval (#780, #450, §8.11): bell **`SHL.TOP.140.104.DSK`**, inbox **`SHL.NTF.010.001.DSK`**, row **`SHL.NTF.310.001.DSK`**.

### 3.0.1 (2026-12-26)

**PATCH (MINOR add).** All Objects canvas page: **`SHL.SPC.260.101.DSK`** and unpromoted **`SHL.ARL.260.101`** → **`CVS.QRY.210.101.DSK`** (#449, CNTRL-F-138; Figma `all-objects-page` `993:20861`, S&W `1234:8733`). Roadmap, sprint plan and sprint-29 registry updated; no MAJOR semver on this document.

### 3.0.0 (2026-12-26)

**MAJOR.** Context rail module **`SHL.CXR` → `SHL.CRL`** (Powerline, 2026-12-26): same `CCC.III.PPP` on every slot; code, tests, `v4-modules.yaml` and docs updated. Matches Figma Team Library **3.0.0**. Catalog paths **`docs/content-model/` → `docs/types-and-properties/`** (Types & Properties). Bundle 1 Buttons (§8.8) and audit label parity fold into this release; further audit codes remain proposed.

### 2.4.0 — Bundle 1 Buttons (2026-12-26, draft until tracker closeout)

**MINOR (partial).** Team Library **Buttons** page (`159:10`, Buttons · 2.4.0 · 26.12.26b1): documents `SHL.ENT.011.005`, the `button/action` band `.100–.140` (including Marketplace `.126–.129`), `icon-button` `.142`, and top-bar `button/top-bar` `.200–.209` (renumbered off Figma draft `.130–.139`). Label parity / audit notes (Bento, Types & Properties, retired `SHL.WGT`, `DEV.OPS` Dewey index) without promoting proposed codes — see §8.9. Full document semver bump with #768 final pass.

### 2.3.0 (2026-12-25)
**MINOR.** 14 codes added on Powerline's approval (§8.7): shared components `SHL.ENT.011.077` to `011.089`, and the New object menu `SHL.ARL.420.001`.

### 2.2.1 (2026-12-25)
**PATCH.** The inspector is now the **Context Rail**: `SHL.INS` is retired into `SHL.CXR`, numbers carry over, so `SHL.INS.110.101` is `SHL.CXR.110.101`. Three 2.2.0 codes that clashed with earlier reservations are renumbered: workspace-header `SHL.ARL.110.204`, Bin widget `SHL.ARL.230.106`, graph-node `CVS.QRY.270.105`. The `SHL.RSB` rows in section 4, `v4-modules.yaml` and the code keep their old names until a code pass (landed in 3.0.0 as `SHL.CRL`).

### 2.2.0 (2026-12-14)
**MINOR.** 19 more Figma component codes (§8.6): `list-item` and `app-pin` primitives and `badge` (`SHL.ENT.011.074–076`), app rail workspace header and menu drafts, Bin page and widget, inspector section header, settings window and content model, object row, calendar day and event, graph node, type header, template card and three bank sync parts. 15 components mapped to existing codes. `menu/base-row` deprecated in favour of `list-item`.

### 2.1.0 (2026-12-14)
**MINOR.** 89 Figma component codes assigned on Powerline's approval (§8.5): atoms `SHL.ENT.011.028–073`, `SHL.WGT` widget slots, `SHL.TTL.010.001` and `410.103–108`, `SHL.STM.410.001–003`, `SHL.ARL.420.205`, and `CVS.BLK`/`SCM`/`QRY`/`TBL`/`GPH` menu, editor and layout slots. Four Figma components mapped to existing codes (toggle list `170.101`, callout `210.306`, table `230.201`, divider dots `210.203`). The Figma Dewey index moved off Getting started onto its own page, 1:1 with this file.

### 2.0.5 (2026-12-14)
**PATCH.** `CVS.SHR.*` slots renumbered (CNTRL-T-049): the 12 share UI slots are now `SHL.SHR.*`, and the member slots (`220.101`, `220.201`, `220.202`, `230.202`) are `ENG.MBR.*.COR`. Same CCC.III numbers; none duplicated an existing `SHL.SHR` or `ENG.PRM` slot. Code, tests and registries updated.

### 2.0.4 (2026-12-14)
**PATCH.** Three open decisions approved by Powerline: (1) `CVS.SHR` splits into `SHL.SHR` (share dialog, UI) and `ENG.PRM` (permission rules, security logic); (2) `ENG.MBR` approved for Space members (#137); (3) Organization keeps `ENG.VLT.310.206`, and `docs/catalog/types.md` is corrected from `310.202`. The existing `CVS.SHR.*` slots are not renumbered yet.

### 2.0.3 (2026-12-14)
**PATCH.** `AGT.CTK` (Central Talk) retired: agent chat reuses the chat plugin `PLG.CHT`, agents join as participants, and the five voice slots `650.101` to `650.105` are now `PLG.CHT.650.10x` (CNTRL-T-048). Title bar slots (Central menu, tabs, window menu) moved from `SHL.TOP` to `SHL.TTL`; the `SHL.TTL` legend now also covers the window controls. `AGT.DRW`, the share codes and the Organization slot are untouched.

### 2.0.2 (2026-12-13)
**PATCH.** Crosswalk renames applied in code, tests and registries (CNTRL-T-045 to 047, #437 to #439; `ENG.VEC`, `PLG.BYK/VCE/CTK`, `TOL.LDG/BIL/VOT/CAL`) and the Organization type name in code (#428). Section 4 rows and `v4-modules.yaml` updated to the new codes. No new codes.

### 2.0.1 (2026-12-13)
**PATCH.** Label rename only, no code changes (CNTRL-T-040, #368, PR #433): "Pepper" is now "Central agent" and "Pepper HQ" is "Agent CC" in layer, module and item titles (`AGT` layer title, `AGT.CMD` "Global Agent CC", `SHL.CHN.120.201`, `SHL.TOP.150.101`, `SHL.TOP.150.201`). `AGT.RTR` path is now `plugins/ai/src/agent/central_agent.rs`. All codes unchanged.

### 2.0.0 (2026-12-13)
**MAJOR.** Promoted the core-vs-extensions scaffold from `dewey-proposed.md` (CNTRL-T-042, #375, PR #376): new §9 with the rule, the third-party X-ID grammar, and the full legend of every layer and module; new layer `DEV`; module renames and retirements with an old-to-new crosswalk (`SHL.HST`→`SHL.ENT`, `ENG.XRT`→`ENG.EXT`, `AGT.OBJ`→`AGT.PRF`, `APP.AGT`→`AGT`, and the rest of §9.3); new codes `ENG.PRS`, `ENG.MBR`, `ENG.SWM`, `ENG.RDV`, `ENG.RET`, `CVS.COE`, `SHL.NTF`, `PLG.CHT`, `PLG.BRD`, `HUB.HST`; Company type renamed Organization. §4 rows keep their pre-2.0.0 module letters and CCC/III numbers; §9.3 maps them.

### 1.0.0 (2026-12-12)

**MAJOR** — **Approved by Joshua (Powerline), 2026-12-12:** Marketplace tab codes **`MKT.THB` → `MKT.HUB`**, **`MKT.TPK` → `MKT.PCK`**, **`MKT.TPL` → `MKT.PLG`** (plugins tab); **`TPL` retired**; **`MKT.TMP`** = deferred templates tab only; **`HUB.TPL` → `HUB.TMP`**. **Strict tab scoping** rule (single-type tabs). Code + test renames (CNTRL-T-039 / PR #367). **Proposed-only:** **`HUB.CTM` → `HUB.COM`**, **`HUB.WSP` → `HUB.SWS`**, **`HUB.UPK` → `HUB.PCK`**, **`HUB.UTL` → `HUB.TOL`**. **Reconcile semver with PR #372** (`0.2.1`) at merge.

### 0.3.0 (2026-12-12)

**MINOR** — **`HUB`** / **`MKT`** / **`PLG`** (connector subtype; **`PLG.CTK`** Central Talk full plugin); **`PLG.AIX` → `APP.AGT` annotated**; **`AGT.SKL`**; Joshua approvals 2026-12-12; Marketplace §1 Connectors filter **withdrawn**; §2 unified Marketplace (**`MKT.EXT` withdrawn**) (CNTRL-T-039 / PR #367).

### 0.2.0 (2026-12-12)

Baseline after the refactor; adds the **APP** layer (#370), semver rules, and the full proposed list in `dewey-proposed.md` (**APP**, **APP.SKL**, **APP.AGT**, **HUB.TMP**, migration flags, extension-guide manifest hooks). Paired with `dewey-proposed.md` **0.2.0**. CNTRL-T-041.

### Pre-semver history (dated)

| Date | Change | By |
|---|---|---|
| 2026-12-11 | Created changelog section; added taxonomy ↔ Figma parity rule to AGENTS.md | Claude |
| 2026-12-12 | Segment labels renamed SSS→**CCC**, FFF→**III** in grammar prose and Figma PREFIX LEGEND mirror; IDs unchanged (CNTRL-T-037, #360) | Grok |
| 2026-12-12 | Added `CVS.PNL` (plugin panels) with `CVS.PNL.030.001.DSK` setup modal and `CVS.PNL.030.201.DSK` footer; added `PLG.BNK.410.301`, `410.401`, `510.101`, `510.201` (bank setup modal, CNTRL-F-050, #263). Moved from `dewey-proposed.md` | Claude |
| 2026-12-12 | Added `PLG.AIX.660.201.COR` (child-process supervisor) and planned `AGT.RTR.210.502.COR`, `210.503.COR`, `210.504.COR` (ACP adapter, outside MCP client, one-shot CLI), CNTRL-F-016, #142 | Claude |
| 2026-12-12 | `AGT.RTR.210.504.COR` (one-shot CLI fallback) built and tested, planned → 🧪, CNTRL-F-016, #142 | Claude |
| 2026-12-12 | Added `PLG.AIX.510.401`, `510.501`, `AGT.CMD.110.201`, `AGT.CMD.210.205`, `AGT.CMD.210.208`, `AGT.PRF.310.201`; reworded `AGT.PRF.110.404` (Tool grants allow, ask or never); Agent run `ENG.VLT.310.242` and Rule `ENG.VLT.310.243` types in `types.md`; their 12 properties proposed in `dewey-proposed.md` (CNTRL-F-015, #141) | Claude |
| 2026-12-12 | Added `AGT.CMD.210.204.DSK`, `AGT.CMD.220.201.DSK`; Schedule `ENG.VLT.310.244` and Trigger `ENG.VLT.310.245` types; schedule properties `ENG.VLT.320.300`–`309` (CNTRL-F-019, #145 Part A) | Grokbot |
| 2026-12-12 | Added `ENG.SRV.040.206.SVR` (`POST /v1/agent/ask` phone agent-ask relay, CNTRL-F-019, #145 Part B). Moved from `dewey-proposed.md` | Grokbot |
| 2026-12-12 | `AGT.RTR.210.502.COR` (ACP adapter) and `AGT.RTR.210.503.COR` (outside MCP client, rmcp) built and tested, planned → 🧪; tool-grant screens and run-record wiring still to do, CNTRL-F-016, #142 | Claude |
| 2026-12-30 | 10.0.0: Audio `ENG.VLT.310.101` → `310.251` and Video `310.116` → `310.252` (now default types); Participant type `310.108` retired for the property `ENG.VLT.320.134.COR` | Claude |
