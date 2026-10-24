# Central product roadmap

> **Source of unfinished work.** All Dewey v4 IDs start here as 📋.
> Codes: [`docs/taxonomy/dewey-draft.md`](taxonomy/dewey-draft.md) (LOCKED).
> Implemented inventory: [`docs/features.md`](features.md) (empty until tests pass).

## Promotion rule

A Dewey ID moves from **this roadmap** to **`docs/features.md`** only after a **passing Rust test + review**:

1. A dedicated **Rust** test for that ID **passes** in CI (`cargo test` — Slint `ElementHandle` by `accessible-label` and/or crate unit/integration), and
2. The change has been **reviewed** (PR review).

Until then the ID stays 📋 here. Partial scaffolds do **not** earn 🧪 or ✅.
Prior audit notes in the Dewey draft are **unverified** — use them as sprint hints only.
Playwright is deferred (Wasm-only, later sprint) and does **not** promote native IDs.
Dewey IDs are **not** semver’d; the shared UI kit is (`docs/versioning/versioning.md`, kit **`0.1.0`**). Optional `kit_components` slugs may be added per row later — no backfill now.

See also [`docs/testing/workspace-qa.md`](testing/workspace-qa.md), [`docs/testing/test-tags.md`](testing/test-tags.md), and [`docs/sprint-plan.md`](sprint-plan.md).

## IDs by layer / module

### SHL — Shell Frame & Persistent Rails (Zones 1–3)

#### `SHL.HST`

- [ ] `DSK.SHL.HST.010.001` Base 4-zone Slint window frame & splitter geometry <!-- prior evidence unverified (✅): `apps/central-shell/ui/shell.slint` Zones 1–4 -->
- [ ] `DSK.SHL.HST.010.002` Material 3 surface & color tokens (`design-tokens.slint`) <!-- prior evidence unverified (✅): `apps/central-shell/ui/design-tokens.slint` -->
- [ ] `DSK.SHL.HST.010.003` Typography & icon font loader <!-- prior evidence unverified (📋): N1; no in-app font loader yet -->
- [ ] `MOB.SHL.HST.020.001` Screen_09 adaptive mobile bottom navigation bar
- [ ] `WIN.SHL.HST.030.001` Windows 11 native `.exe` build without WebView2 <!-- prior evidence unverified (✅): `.github/workflows/win11-shell.yml` -->

#### `SHL.CHN`

- [ ] `DSK.SHL.CHN.010.001` Channels rail surface, subtle right border & collapse toggle <!-- prior evidence unverified (✅): `shell.slint` ZONE 1 -->
- [ ] `DSK.SHL.CHN.110.201` Global Pin 1: Master Command Center Dashboard button
- [ ] `DSK.SHL.CHN.120.201` Global Pin 2: Pepper HQ Agent Space button
- [ ] `DSK.SHL.CHN.210.101` Local Spaces list bound to `VecModel<UiSpace>` <!-- prior evidence unverified (✅): `main.rs` bind spaces -->
- [ ] `DSK.SHL.CHN.210.201` `select_space(space_id)` switching active vault partition <!-- prior evidence unverified (✅): `UiIntent::SwitchSpace` -->
- [ ] `DSK.SHL.CHN.220.101` Joined Public Community Hubs list (generic third-party)
- [ ] `DSK.SHL.CHN.410.201` + New Space creation modal & UCAN root initialization <!-- prior evidence unverified (✅): `UiIntent::CreateSpace` -->

#### `SHL.SPC`

- [ ] `DSK.SHL.SPC.010.001` Space sidebar container & active Space title header <!-- prior evidence unverified (✅): n/a -->
- [ ] `DSK.SHL.SPC.110.201` Space Pin 1: Space Overview Dashboard button
- [ ] `DSK.SHL.SPC.210.101` Space Agents section listing `system/agent` objects
- [ ] `DSK.SHL.SPC.210.201` Click Space Agent → open Agent Chat (`DSK.AGT.OBJ`)
- [ ] `DSK.SHL.SPC.210.202` + New Agent button in Space Agents section
- [ ] `DSK.SHL.SPC.220.101` Object Types / Sets tree with live SQLite counts <!-- prior evidence unverified (✅): n/a -->
- [ ] `DSK.SHL.SPC.220.201` Click Object Type → route Zone 4 to Query View <!-- prior evidence unverified (✅): n/a -->
- [ ] `DSK.SHL.SPC.220.202` + New Type popover / custom type creation <!-- prior evidence unverified (✅): `UiIntent::CreateCustomType` -->
- [ ] `DSK.SHL.SPC.230.101` Pinned Favorites list
- [ ] `DSK.SHL.SPC.230.102` Saved Views nav links
- [ ] `DSK.SHL.SPC.230.103` Installed Tool shortcut links
- [ ] `DSK.SHL.SPC.240.201` Trash / Bin soft-delete list
- [ ] `DSK.SHL.SPC.240.202` Restore from Bin
- [ ] `DSK.SHL.SPC.240.203` Permanent purge from Bin

#### `SHL.TOP`

- [ ] `DSK.SHL.TOP.010.001` Sticky horizontal topbar layout <!-- prior evidence unverified (✅): n/a -->
- [ ] `DSK.SHL.TOP.110.101` Breadcrumb trail display <!-- prior evidence unverified (🧪): `breadcrumb_trail` property -->
- [ ] `DSK.SHL.TOP.110.102` Back / forward navigation stack
- [ ] `DSK.SHL.TOP.120.101` Global command & i8 semantic vector search bar
- [ ] `DSK.SHL.TOP.130.201` Primary + New Object button <!-- prior evidence unverified (✅): `UiIntent::CreateObject` -->
- [ ] `DSK.SHL.TOP.140.101` Iroh P2P sync status pill <!-- prior evidence unverified (🧪): chrome present; not full live peer health -->
- [ ] `DSK.SHL.TOP.140.401` Share Object UCAN context trigger <!-- prior evidence unverified (🧪): share button; placeholder target space -->
- [ ] `DSK.SHL.TOP.150.201` [🤖 Ask Pepper] Co-Pilot Drawer toggle (Cmd+J)

#### `SHL.SET`

- [ ] `DSK.SHL.SET.210.201` Appearance / M3 accent theme preferences
- [ ] `DSK.SHL.SET.210.202` Rail collapse preferences
- [ ] `DSK.SHL.SET.220.101` Ed25519 identity / profile display <!-- prior evidence unverified (🧪): `profile_username` in settings modal; not a full key inspector -->
- [ ] `DSK.SHL.SET.220.201` Reset / Wipe Local Vault button <!-- prior evidence unverified (✅): `UiIntent::ResetVault` / `VaultManager::reset_vault` -->

### CVS — Core Workspace Canvas (Zone 4 modes)

#### `CVS.DSH`

- [ ] `DSK.CVS.DSH.010.001` Responsive bento-grid dashboard canvas & widget slot router
- [ ] `DSK.CVS.DSH.110.201` + Add Widget toolbar
- [ ] `DSK.CVS.DSH.110.202` Customize Dashboard Layout
- [ ] `DSK.CVS.DSH.210.101` Global Master Command Center view
- [ ] `DSK.CVS.DSH.220.101` Space Overview Dashboard view
- [ ] `DSK.CVS.DSH.310.101` Built-in widget: QuickCaptureCard
- [ ] `DSK.CVS.DSH.310.102` Built-in widget: TodayScheduleCard
- [ ] `DSK.CVS.DSH.310.103` Built-in widget: PinnedObjectsCard
- [ ] `DSK.CVS.DSH.310.104` Built-in widget: StorageHealthCard

#### `CVS.BLK`

- [ ] `DSK.CVS.BLK.010.001` Zone 4 Object Editor scroll container <!-- prior evidence unverified (✅): n/a -->
- [ ] `DSK.CVS.BLK.110.201` Editable object title <!-- prior evidence unverified (✅): `update_object_title` -->
- [ ] `DSK.CVS.BLK.110.202` Object icon picker
- [ ] `DSK.CVS.BLK.110.203` Clickable Type badge mutation <!-- prior evidence unverified (✅): `change_object_type` -->
- [ ] `DSK.CVS.BLK.120.101` Dynamic properties & relations header <!-- prior evidence unverified (✅): n/a -->
- [ ] `DSK.CVS.BLK.120.201` Inline property value editing <!-- prior evidence unverified (✅): `update_object_property` -->
- [ ] `DSK.CVS.BLK.120.202` + Add Property schema popover <!-- prior evidence unverified (✅): `add_property_to_object` -->
- [ ] `DSK.CVS.BLK.120.401` Per-property privacy lock toggle <!-- prior evidence unverified (✅): `toggle_property_visibility` -->
- [ ] `DSK.CVS.BLK.210.301` Enter key → split / insert block <!-- prior evidence unverified (✅): `split_or_insert_block` / `editor-block::split_or_insert_after` -->
- [ ] `DSK.CVS.BLK.210.302` Backspace at offset 0 → merge into previous block <!-- prior evidence unverified (🧪): `MergeEditorBlock` + `editor-block::merge` exist; **not wired in `central-shell`** -->
- [ ] `DSK.CVS.BLK.210.303` `/slash` command kind conversion (`/h1`, `/todo`, `/code`, `/embed`) <!-- prior evidence unverified (✅): `update_block_text_or_slash` -->
- [ ] `DSK.CVS.BLK.210.304` Block reorder up / down <!-- prior evidence unverified (✅): `reorder_block` in shell -->
- [ ] `DSK.CVS.BLK.210.305` Delete empty / selected block <!-- prior evidence unverified (✅): `delete_block` -->

#### `CVS.QRY`

- [ ] `DSK.CVS.QRY.010.001` View tab switcher chrome (Table | Kanban | Timeline | Gallery) <!-- prior evidence unverified (✅): n/a -->
- [ ] `DSK.CVS.QRY.010.201` + New View button
- [ ] `DSK.CVS.QRY.110.201` Status filter bar <!-- prior evidence unverified (✅): `set_view_filter` / `status_filter` -->
- [ ] `DSK.CVS.QRY.110.202` Sort ascending / descending toggle <!-- prior evidence unverified (✅): `sort_descending` -->
- [ ] `DSK.CVS.QRY.110.203` Group-by control
- [ ] `DSK.CVS.QRY.210.201` TableView spreadsheet grid <!-- prior evidence unverified (✅): n/a -->
- [ ] `DSK.CVS.QRY.210.202` Table inline cell / title editing <!-- prior evidence unverified (✅): n/a -->
- [ ] `DSK.CVS.QRY.220.201` KanbanView status columns <!-- prior evidence unverified (✅): n/a -->
- [ ] `DSK.CVS.QRY.220.202` Kanban card move → status callback <!-- prior evidence unverified (✅): `MoveCardStatus` -->
- [ ] `DSK.CVS.QRY.230.201` TimelineView 24-hour schedule grid <!-- prior evidence unverified (✅): n/a -->
- [ ] `DSK.CVS.QRY.240.101` GalleryView visual card grid UI <!-- prior evidence unverified (🧪): gallery tab in `shell.slint` -->
- [ ] `DSK.CVS.QRY.240.201` **Prerequisite:** add `ViewLayoutMode::Gallery` to `db-core` + indexer/migration <!-- prior evidence unverified (📋): **strict gate before Gallery → ✅**; no code in this PR -->
- [ ] `DSK.CVS.QRY.240.102` Gallery CAS thumbnail binding (<20KB) <!-- prior evidence unverified (📋): depends on `.240.201` -->
- [ ] `DSK.CVS.QRY.420.001` RadialClockPicker analog dial <!-- prior evidence unverified (🧪): hour/duration quick controls only; not full analog component -->

#### `CVS.SHR`

- [ ] `DSK.CVS.SHR.210.101` Outbound shared objects table <!-- prior evidence unverified (🧪): shared_data tab -->
- [ ] `DSK.CVS.SHR.210.102` Inbound shared objects table
- [ ] `DSK.CVS.SHR.210.103` Group grants by Space (generic labels) <!-- prior evidence unverified (🧪): n/a -->
- [ ] `DSK.CVS.SHR.210.401` 1-click Revoke Share <!-- prior evidence unverified (✅): `UiIntent::RevokeShareGrant` -->

#### `CVS.SCM`

- [ ] `DSK.CVS.SCM.210.201` Custom ObjectType creation <!-- prior evidence unverified (🧪): `CreateCustomType` modal; not full inspector -->
- [ ] `DSK.CVS.SCM.210.202` Property schema designer / type inspector
- [ ] `DSK.CVS.SCM.220.201` Reusable Template (`system/template`) block-tree editor
- [ ] `DSK.CVS.SCM.220.202` Apply template to new object

### AGT — Pepper AI & Agent Spaces

#### `AGT.CMD`

- [ ] `DSK.AGT.CMD.210.201` Multi-agent command center UI
- [ ] `DSK.AGT.CMD.210.202` Background task monitor
- [ ] `DSK.AGT.CMD.210.203` Procedural memory browser
- [ ] `DSK.AGT.CMD.310.201` Local GGUF model downloader & manager

#### `AGT.OBJ`

- [ ] `DSK.AGT.OBJ.110.401` Agent header: system prompt editor
- [ ] `DSK.AGT.OBJ.110.402` Temperature & routing controls
- [ ] `DSK.AGT.OBJ.110.403` Scoped Space memory lock
- [ ] `DSK.AGT.OBJ.110.404` MCP tool grant checkboxes
- [ ] `DSK.AGT.OBJ.210.501` Persistent conversation thread UI
- [ ] `DSK.AGT.OBJ.210.502` Agent-to-agent query hooks

#### `AGT.DRW`

- [ ] `DSK.AGT.DRW.010.001` Collapsible right-hand split drawer chrome
- [ ] `DSK.AGT.DRW.210.501` Context-aware chat grounded on open ObjectDoc / View

#### `AGT.RTR`

- [ ] `DSK.AGT.RTR.210.201` Route between local GGUF and cloud API <!-- prior evidence unverified (🧪): `DualInferenceRouter` + trait + Gemini URL validator + MockDualBackend; **no `llama-cpp-rs` / `rig-core` deps** -->

#### `AGT.ARB`

- [ ] `DSK.AGT.ARB.410.501` Interactive merge / pick-winner card for `MultiValueConflict`

### MKT — Marketplace Storefront UI

#### `MKT.STR`

- [ ] `DSK.MKT.STR.010.001` Marketplace overlay frame <!-- prior evidence unverified (🧪): `extension_library_open` toggle only -->
- [ ] `DSK.MKT.STR.110.101` Marketplace search field

#### `MKT.THB`

- [ ] `DSK.MKT.THB.210.201` Tab 1: browse & join Community Hubs

#### `MKT.TPK`

- [ ] `DSK.MKT.TPK.210.201` Tab 2: preview & inject `.pack` templates

#### `MKT.TTL`

- [ ] `DSK.MKT.TTL.210.201` Tab 3: install / uninstall in-shell Tools

#### `MKT.TPL`

- [ ] `DSK.MKT.TPL.210.201` Tab 4: install Plugins / connectors

### TOL — Installed Tools

#### `TOL.LDG`

- [ ] `DSK.TOL.LDG.010.201` Ledger-Finance manifest & Space activation
- [ ] `DSK.TOL.LDG.110.201` Inject Transaction / BudgetAccount / Receipt schemas
- [ ] `DSK.TOL.LDG.210.201` Mount DoubleEntryLedger view
- [ ] `DSK.TOL.LDG.220.201` Mount ReceiptInspector view
- [ ] `DSK.TOL.LDG.310.101` NetWorth / Budget bento card
- [ ] `DSK.TOL.LDG.510.501` Register `categorize_transactions` MCP tool

#### `TOL.BIL`

- [ ] `DSK.TOL.BIL.110.201` Inject Invoice schemas
- [ ] `DSK.TOL.BIL.210.201` Mount InvoicePreview / billing board
- [ ] `DSK.TOL.BIL.310.101` Unpaid Invoices bento widget
- [ ] `DSK.TOL.BIL.350.201` `/invoice` slash-embed
- [ ] `DSK.TOL.BIL.510.501` Register `generate_invoice` MCP tool

#### `TOL.TIM`

- [ ] `DSK.TOL.TIM.110.201` Inject TimeBlock schema
- [ ] `DSK.TOL.TIM.210.201` Mount auto-scheduler into TimelineView
- [ ] `DSK.TOL.TIM.310.101` Active Billable Timer bento widget
- [ ] `DSK.TOL.TIM.350.201` Compact timer pill in Topbar

#### `TOL.VOT`

- [ ] `DSK.TOL.VOT.110.201` Inject VotingTopic schemas
- [ ] `DSK.TOL.VOT.210.201` Mount TopicVoting / Roadmap Board
- [ ] `DSK.TOL.VOT.310.101` Top Active Polls bento card

#### `TOL.CAL`

- [ ] `DSK.TOL.CAL.310.201` Compound-interest / 1099 tax estimator widget

### PCK — Installed Packs

#### `PCK.CRM`

- [ ] `DSK.PCK.CRM.110.201` Sovereign CRM Pack schema + pipeline injection

#### `PCK.JRN`

- [ ] `DSK.PCK.JRN.110.201` Second-Brain Journal Pack templates

### PLG — Installed Plugins & Connectors

#### `PLG.BNK`

- [ ] `DSK.PLG.BNK.610.201` Banking-Sync encrypted setup & ingestion

#### `PLG.GML`

- [ ] `DSK.PLG.GML.610.201` Gmail Wasm OAuth/IMAP ingestion

#### `PLG.GCL`

- [ ] `DSK.PLG.GCL.610.201` Google Calendar ↔ TimeBlock sync

#### `PLG.NFC`

- [ ] `AND.PLG.NFC.410.401` NTAG424 tag tap verification <!-- prior evidence unverified (🧪): `hw-solana-nfc` + server verify; no mobile shell -->

#### `PLG.MED`

- [ ] `DSK.PLG.MED.610.201` Media-Automation IPC (DaVinci/OBS)

#### `PLG.ATP`

- [ ] `DSK.PLG.ATP.610.201` Anytype MCP connector client <!-- prior evidence unverified (🧪): `conn-anytype-mcp`; not Extension Library UX -->

### HUB — Public Community Spaces / Hubs

#### `HUB.CUS`

- [ ] `DSK.HUB.CUS.010.401` Custom User-Hosted Hub join/host flow

### ENG — Headless Rust Engines, QA & Ops

#### `ENG.VLT`

- [ ] `DSK.ENG.VLT.210.201` Vault bootstrap — `VaultManager`, Automerge, compaction, SQLite WAL <!-- prior evidence unverified (✅): n/a -->
- [ ] `DSK.ENG.VLT.220.201` Create and update an ObjectType in a Space (typed object DB write)
- [ ] `DSK.ENG.VLT.220.202` Create an object of a type in a Space (typed object DB write)
- [ ] `DSK.ENG.VLT.220.203` Set and change a typed property on an object (typed object DB write)
- [ ] `DSK.ENG.VLT.220.101` Query objects by Space, type, and property filter from the SQLite projection (only query path for UI / HTTP / MCP)

#### `ENG.SYN`

- [ ] `DSK.ENG.SYN.210.401` `crates/db-sync` Ed25519, UCAN, Iroh QUIC P2P <!-- prior evidence unverified (✅): n/a -->

#### `ENG.CAS`

- [ ] `DSK.ENG.CAS.210.201` `crates/storage-cas` BLAKE3, thumbnailer, lazy fetch <!-- prior evidence unverified (✅): n/a -->

#### `ENG.VEC`

- [ ] `DSK.ENG.VEC.210.101` `crates/memory-vector` i8 quantized SIMD search <!-- prior evidence unverified (✅): n/a -->

#### `ENG.XRT`

- [ ] `DSK.ENG.XRT.210.201` `crates/ext-runtime` Wasmtime + IPC supervisor <!-- prior evidence unverified (✅): n/a -->

#### `ENG.SRV`

- [ ] `SVR.ENG.SRV.010.201` Headless Docker / NAS Server Node — Axum relay, CAS, intake, NTAG424 verify <!-- prior evidence unverified (🧪): APIs + tests ✅; `Dockerfile` + `docker-compose.nas.yml` + cloudflared present -->

#### `ENG.QAH`

- [ ] `DSK.ENG.QAH.010.101` Slint UI smoke harness & `@N-####` runner

#### `ENG.OPS`

- [ ] `BLD.ENG.OPS.010.101` Dewey YAML validator & features↔roadmap sync gate

## More to come

New IDs are added here first (📋), then promoted to Features after tests pass.
