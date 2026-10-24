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

- [ ] `SHL.HST.010.001.DSK` Base 4-zone Slint window frame & splitter geometry <!-- prior evidence unverified (✅): `apps/central-shell/ui/shell.slint` Zones 1–4 -->
- [ ] `SHL.HST.010.002.DSK` Material 3 surface & color tokens (`design-tokens.slint`) <!-- prior evidence unverified (✅): `apps/central-shell/ui/design-tokens.slint` -->
- [ ] `SHL.HST.010.003.DSK` Typography & icon font loader <!-- prior evidence unverified (📋): N1; no in-app font loader yet -->
- [ ] `SHL.HST.020.001.MOB` Screen_09 adaptive mobile bottom navigation bar
- [ ] `SHL.HST.030.001.WIN` Windows 11 native `.exe` build without WebView2 <!-- prior evidence unverified (✅): `.github/workflows/win11-shell.yml` -->

#### `SHL.CHN`

- [ ] `SHL.CHN.010.001.DSK` Channels rail surface, subtle right border & collapse toggle <!-- prior evidence unverified (✅): `shell.slint` ZONE 1 -->
- [ ] `SHL.CHN.110.201.DSK` Global Pin 1: Master Command Center Dashboard button
- [ ] `SHL.CHN.120.201.DSK` Global Pin 2: Pepper HQ Agent Space button
- [ ] `SHL.CHN.210.101.DSK` Local Spaces list bound to `VecModel<UiSpace>` <!-- prior evidence unverified (✅): `main.rs` bind spaces -->
- [ ] `SHL.CHN.210.201.DSK` `select_space(space_id)` switching active vault partition <!-- prior evidence unverified (✅): `UiIntent::SwitchSpace` -->
- [ ] `SHL.CHN.220.101.DSK` Joined Public Community Hubs list (generic third-party)
- [ ] `SHL.CHN.410.201.DSK` + New Space creation modal & UCAN root initialization <!-- prior evidence unverified (✅): `UiIntent::CreateSpace` -->

#### `SHL.SPC`

- [ ] `SHL.SPC.010.001.DSK` Space sidebar container & active Space title header <!-- prior evidence unverified (✅): n/a -->
- [ ] `SHL.SPC.110.201.DSK` Space Pin 1: Space Overview Dashboard button
- [ ] `SHL.SPC.210.101.DSK` Space Agents section listing `system/agent` objects
- [ ] `SHL.SPC.210.201.DSK` Click Space Agent → open Agent Chat (`AGT.OBJ`)
- [ ] `SHL.SPC.210.202.DSK` + New Agent button in Space Agents section
- [ ] `SHL.SPC.220.101.DSK` Object Types / Sets tree with live SQLite counts <!-- prior evidence unverified (✅): n/a -->
- [ ] `SHL.SPC.220.201.DSK` Click Object Type → route Zone 4 to Query View <!-- prior evidence unverified (✅): n/a -->
- [ ] `SHL.SPC.220.202.DSK` + New Type popover / custom type creation <!-- prior evidence unverified (✅): `UiIntent::CreateCustomType` -->
- [ ] `SHL.SPC.230.101.DSK` Pinned Favorites list
- [ ] `SHL.SPC.230.102.DSK` Saved Views nav links
- [ ] `SHL.SPC.230.103.DSK` Installed Tool shortcut links
- [ ] `SHL.SPC.240.201.DSK` Trash / Bin soft-delete list
- [ ] `SHL.SPC.240.202.DSK` Restore from Bin
- [ ] `SHL.SPC.240.203.DSK` Permanent purge from Bin

#### `SHL.TOP`

- [ ] `SHL.TOP.010.001.DSK` Sticky horizontal topbar layout <!-- prior evidence unverified (✅): n/a -->
- [ ] `SHL.TOP.110.101.DSK` Breadcrumb trail display <!-- prior evidence unverified (🧪): `breadcrumb_trail` property -->
- [ ] `SHL.TOP.110.102.DSK` Back / forward navigation stack
- [ ] `SHL.TOP.120.101.DSK` Global command & i8 semantic vector search bar
- [ ] `SHL.TOP.130.201.DSK` Primary + New Object button <!-- prior evidence unverified (✅): `UiIntent::CreateObject` -->
- [ ] `SHL.TOP.140.101.DSK` Iroh P2P sync status pill <!-- prior evidence unverified (🧪): chrome present; not full live peer health -->
- [ ] `SHL.TOP.140.401.DSK` Share Object UCAN context trigger <!-- prior evidence unverified (🧪): share button; placeholder target space -->
- [ ] `SHL.TOP.150.201.DSK` [🤖 Ask Pepper] Co-Pilot Drawer toggle (Cmd+J)

#### `SHL.SET`

- [ ] `SHL.SET.210.201.DSK` Appearance / M3 accent theme preferences
- [ ] `SHL.SET.210.202.DSK` Rail collapse preferences
- [ ] `SHL.SET.220.101.DSK` Ed25519 identity / profile display <!-- prior evidence unverified (🧪): `profile_username` in settings modal; not a full key inspector -->
- [ ] `SHL.SET.220.201.DSK` Reset / Wipe Local Vault button <!-- prior evidence unverified (✅): `UiIntent::ResetVault` / `VaultManager::reset_vault` -->

### CVS — Core Workspace Canvas (Zone 4 modes)

#### `CVS.DSH`

- [ ] `CVS.DSH.010.001.DSK` Responsive bento-grid dashboard canvas & widget slot router
- [ ] `CVS.DSH.110.201.DSK` + Add Widget toolbar
- [ ] `CVS.DSH.110.202.DSK` Customize Dashboard Layout
- [ ] `CVS.DSH.210.101.DSK` Global Master Command Center view
- [ ] `CVS.DSH.220.101.DSK` Space Overview Dashboard view
- [ ] `CVS.DSH.310.101.DSK` Built-in widget: QuickCaptureCard
- [ ] `CVS.DSH.310.102.DSK` Built-in widget: TodayScheduleCard
- [ ] `CVS.DSH.310.103.DSK` Built-in widget: PinnedObjectsCard
- [ ] `CVS.DSH.310.104.DSK` Built-in widget: StorageHealthCard

#### `CVS.BLK`

- [ ] `CVS.BLK.010.001.DSK` Zone 4 Object Editor scroll container <!-- prior evidence unverified (✅): n/a -->
- [ ] `CVS.BLK.110.201.DSK` Editable object title <!-- prior evidence unverified (✅): `update_object_title` -->
- [ ] `CVS.BLK.110.202.DSK` Object icon picker
- [ ] `CVS.BLK.110.203.DSK` Clickable Type badge mutation <!-- prior evidence unverified (✅): `change_object_type` -->
- [ ] `CVS.BLK.120.101.DSK` Dynamic properties & relations header <!-- prior evidence unverified (✅): n/a -->
- [ ] `CVS.BLK.120.201.DSK` Inline property value editing <!-- prior evidence unverified (✅): `update_object_property` -->
- [ ] `CVS.BLK.120.202.DSK` + Add Property schema popover <!-- prior evidence unverified (✅): `add_property_to_object` -->
- [ ] `CVS.BLK.120.401.DSK` Per-property privacy lock toggle <!-- prior evidence unverified (✅): `toggle_property_visibility` -->
- [ ] `CVS.BLK.210.301.DSK` Enter key → split / insert block <!-- prior evidence unverified (✅): `split_or_insert_block` / `editor-block::split_or_insert_after` -->
- [ ] `CVS.BLK.210.302.DSK` Backspace at offset 0 → merge into previous block <!-- prior evidence unverified (🧪): `MergeEditorBlock` + `editor-block::merge` exist; **not wired in `central-shell`** -->
- [ ] `CVS.BLK.210.303.DSK` `/slash` command kind conversion (`/h1`, `/todo`, `/code`, `/embed`) <!-- prior evidence unverified (✅): `update_block_text_or_slash` -->
- [ ] `CVS.BLK.210.304.DSK` Block reorder up / down <!-- prior evidence unverified (✅): `reorder_block` in shell -->
- [ ] `CVS.BLK.210.305.DSK` Delete empty / selected block <!-- prior evidence unverified (✅): `delete_block` -->

#### `CVS.QRY`

- [ ] `CVS.QRY.010.001.DSK` View tab switcher chrome (Table | Kanban | Timeline | Gallery) <!-- prior evidence unverified (✅): n/a -->
- [ ] `CVS.QRY.010.201.DSK` + New View button
- [ ] `CVS.QRY.110.201.DSK` Status filter bar <!-- prior evidence unverified (✅): `set_view_filter` / `status_filter` -->
- [ ] `CVS.QRY.110.202.DSK` Sort ascending / descending toggle <!-- prior evidence unverified (✅): `sort_descending` -->
- [ ] `CVS.QRY.110.203.DSK` Group-by control
- [ ] `CVS.QRY.210.201.DSK` TableView spreadsheet grid <!-- prior evidence unverified (✅): n/a -->
- [ ] `CVS.QRY.210.202.DSK` Table inline cell / title editing <!-- prior evidence unverified (✅): n/a -->
- [ ] `CVS.QRY.220.201.DSK` KanbanView status columns <!-- prior evidence unverified (✅): n/a -->
- [ ] `CVS.QRY.220.202.DSK` Kanban card move → status callback <!-- prior evidence unverified (✅): `MoveCardStatus` -->
- [ ] `CVS.QRY.230.201.DSK` TimelineView 24-hour schedule grid <!-- prior evidence unverified (✅): n/a -->
- [ ] `CVS.QRY.240.101.DSK` GalleryView visual card grid UI <!-- prior evidence unverified (🧪): gallery tab in `shell.slint` -->
- [ ] `CVS.QRY.240.201.DSK` **Prerequisite:** add `ViewLayoutMode::Gallery` to `db-core` + indexer/migration <!-- prior evidence unverified (📋): **strict gate before Gallery → ✅**; no code in this PR -->
- [ ] `CVS.QRY.240.102.DSK` Gallery CAS thumbnail binding (<20KB) <!-- prior evidence unverified (📋): depends on `.240.201` -->
- [ ] `CVS.QRY.420.001.DSK` RadialClockPicker analog dial <!-- prior evidence unverified (🧪): hour/duration quick controls only; not full analog component -->

#### `CVS.SHR`

- [ ] `CVS.SHR.210.101.DSK` Outbound shared objects table <!-- prior evidence unverified (🧪): shared_data tab -->
- [ ] `CVS.SHR.210.102.DSK` Inbound shared objects table
- [ ] `CVS.SHR.210.103.DSK` Group grants by Space (generic labels) <!-- prior evidence unverified (🧪): n/a -->
- [ ] `CVS.SHR.210.401.DSK` 1-click Revoke Share <!-- prior evidence unverified (✅): `UiIntent::RevokeShareGrant` -->

#### `CVS.SCM`

- [ ] `CVS.SCM.210.201.DSK` Custom ObjectType creation <!-- prior evidence unverified (🧪): `CreateCustomType` modal; not full inspector -->
- [ ] `CVS.SCM.210.202.DSK` Property schema designer / type inspector
- [ ] `CVS.SCM.220.201.DSK` Reusable Template (`system/template`) block-tree editor
- [ ] `CVS.SCM.220.202.DSK` Apply template to new object

### AGT — Pepper AI & Agent Spaces

#### `AGT.CMD`

- [ ] `AGT.CMD.210.201.DSK` Multi-agent command center UI
- [ ] `AGT.CMD.210.202.DSK` Background task monitor
- [ ] `AGT.CMD.210.203.DSK` Procedural memory browser
- [ ] `AGT.CMD.310.201.DSK` Local GGUF model downloader & manager

#### `AGT.OBJ`

- [ ] `AGT.OBJ.110.401.DSK` Agent header: system prompt editor
- [ ] `AGT.OBJ.110.402.DSK` Temperature & routing controls
- [ ] `AGT.OBJ.110.403.DSK` Scoped Space memory lock
- [ ] `AGT.OBJ.110.404.DSK` MCP tool grant checkboxes
- [ ] `AGT.OBJ.210.501.DSK` Persistent conversation thread UI
- [ ] `AGT.OBJ.210.502.DSK` Agent-to-agent query hooks

#### `AGT.DRW`

- [ ] `AGT.DRW.010.001.DSK` Collapsible right-hand split drawer chrome
- [ ] `AGT.DRW.210.501.DSK` Context-aware chat grounded on open ObjectDoc / View

#### `AGT.RTR`

- [ ] `AGT.RTR.210.201.COR` Route between local GGUF and cloud API <!-- prior evidence unverified (🧪): `DualInferenceRouter` + trait + Gemini URL validator + MockDualBackend; **no `llama-cpp-rs` / `rig-core` deps** -->

#### `AGT.ARB`

- [ ] `AGT.ARB.410.501.DSK` Interactive merge / pick-winner card for `MultiValueConflict`

### MKT — Marketplace Storefront UI

#### `MKT.STR`

- [ ] `MKT.STR.010.001.DSK` Marketplace overlay frame <!-- prior evidence unverified (🧪): `extension_library_open` toggle only -->
- [ ] `MKT.STR.110.101.DSK` Marketplace search field

#### `MKT.THB`

- [ ] `MKT.THB.210.201.DSK` Tab 1: browse & join Community Hubs

#### `MKT.TPK`

- [ ] `MKT.TPK.210.201.DSK` Tab 2: preview & inject `.pack` templates

#### `MKT.TTL`

- [ ] `MKT.TTL.210.201.DSK` Tab 3: install / uninstall in-shell Tools

#### `MKT.TPL`

- [ ] `MKT.TPL.210.201.DSK` Tab 4: install Plugins / connectors

### TOL — Installed Tools

#### `TOL.LDG`

- [ ] `TOL.LDG.010.201.DSK` Ledger-Finance manifest & Space activation
- [ ] `TOL.LDG.110.201.DSK` Inject Transaction / BudgetAccount / Receipt schemas
- [ ] `TOL.LDG.210.201.DSK` Mount DoubleEntryLedger view
- [ ] `TOL.LDG.220.201.DSK` Mount ReceiptInspector view
- [ ] `TOL.LDG.310.101.DSK` NetWorth / Budget bento card
- [ ] `TOL.LDG.510.501.DSK` Register `categorize_transactions` MCP tool

#### `TOL.BIL`

- [ ] `TOL.BIL.110.201.DSK` Inject Invoice schemas
- [ ] `TOL.BIL.210.201.DSK` Mount InvoicePreview / billing board
- [ ] `TOL.BIL.310.101.DSK` Unpaid Invoices bento widget
- [ ] `TOL.BIL.350.201.DSK` `/invoice` slash-embed
- [ ] `TOL.BIL.510.501.DSK` Register `generate_invoice` MCP tool

#### `TOL.TIM`

- [ ] `TOL.TIM.110.201.DSK` Inject TimeBlock schema
- [ ] `TOL.TIM.210.201.DSK` Mount auto-scheduler into TimelineView
- [ ] `TOL.TIM.310.101.DSK` Active Billable Timer bento widget
- [ ] `TOL.TIM.350.201.DSK` Compact timer pill in Topbar

#### `TOL.VOT`

- [ ] `TOL.VOT.110.201.DSK` Inject VotingTopic schemas
- [ ] `TOL.VOT.210.201.DSK` Mount TopicVoting / Roadmap Board
- [ ] `TOL.VOT.310.101.DSK` Top Active Polls bento card

#### `TOL.CAL`

- [ ] `TOL.CAL.310.201.DSK` Compound-interest / 1099 tax estimator widget

### PCK — Installed Packs

#### `PCK.CRM`

- [ ] `PCK.CRM.110.201.DSK` Sovereign CRM Pack schema + pipeline injection

#### `PCK.JRN`

- [ ] `PCK.JRN.110.201.DSK` Second-Brain Journal Pack templates

### PLG — Installed Plugins & Connectors

#### `PLG.BNK`

- [ ] `PLG.BNK.610.201.DSK` Banking-Sync encrypted setup & ingestion

#### `PLG.GML`

- [ ] `PLG.GML.610.201.DSK` Gmail Wasm OAuth/IMAP ingestion

#### `PLG.GCL`

- [ ] `PLG.GCL.610.201.DSK` Google Calendar ↔ TimeBlock sync

#### `PLG.NFC`

- [ ] `PLG.NFC.410.401.AND` NTAG424 tag tap verification <!-- prior evidence unverified (🧪): `hw-solana-nfc` + server verify; no mobile shell -->

#### `PLG.MED`

- [ ] `PLG.MED.610.201.DSK` Media-Automation IPC (DaVinci/OBS)

#### `PLG.ATP`

- [ ] `PLG.ATP.610.201.DSK` Anytype MCP connector client <!-- prior evidence unverified (🧪): `conn-anytype-mcp`; not Extension Library UX -->

### HUB — Public Community Spaces / Hubs

#### `HUB.CUS`

- [ ] `HUB.CUS.010.401.DSK` Custom User-Hosted Hub join/host flow

### ENG — Headless Rust Engines, QA & Ops

#### `ENG.VLT`

- [ ] `ENG.VLT.210.201.COR` Vault bootstrap — `VaultManager`, Automerge, compaction, SQLite WAL <!-- tests: eng_vlt_210_201_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.220.201.COR` Create and update an ObjectType in a Space (typed object DB write) <!-- tests: eng_vlt_220_201_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.220.202.COR` Create an object of a type in a Space (typed object DB write) <!-- tests: eng_vlt_220_202_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.220.203.COR` Set and change a typed property on an object (typed object DB write) <!-- tests: eng_vlt_220_203_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.220.101.COR` Query objects by Space, type, and property filter from the SQLite projection (only query path for UI / HTTP / MCP; `QueryCapability` owner vs UCAN scope; `None` → empty; no caller SQL) <!-- tests: eng_vlt_220_101_* in crates/db-core; not promoted pending Joshua review -->

#### `ENG.SYN`

- [ ] `ENG.SYN.210.401.COR` `crates/db-sync` Ed25519, UCAN, Iroh QUIC P2P <!-- tests: eng_syn_210_401_* in crates/db-sync; not promoted pending Joshua review -->

#### `ENG.CAS`

- [ ] `ENG.CAS.210.201.COR` `crates/storage-cas` BLAKE3, thumbnailer, lazy fetch <!-- tests: eng_cas_210_201_* in crates/storage-cas; not promoted pending Joshua review -->

#### `ENG.VEC`

- [ ] `ENG.VEC.210.101.COR` `crates/memory-vector` i8 quantized SIMD search <!-- tests: eng_vec_210_101_* in crates/memory-vector; not promoted pending Joshua review -->

#### `ENG.XRT`

- [ ] `ENG.XRT.210.201.COR` `crates/ext-runtime` Wasmtime + IPC supervisor <!-- tests: eng_xrt_210_201_* in crates/ext-runtime; not promoted pending Joshua review -->

#### `ENG.SRV`

- [ ] `ENG.SRV.010.201.SVR` Headless Docker / NAS Server Node — Axum relay, CAS, intake, NTAG424 verify <!-- tests: eng_srv_010_201_* in apps/server-node; not promoted pending Joshua review -->

#### `ENG.QAH`

- [ ] `ENG.QAH.010.101.BLD` Slint UI smoke harness & `@N-####` runner <!-- tests: eng_qah_010_101_* in apps/central-shell/tests/shell_ui_smoke.rs; not promoted pending Joshua review -->

#### `ENG.OPS`

- [ ] `ENG.OPS.010.101.BLD` Dewey YAML validator & features↔roadmap sync gate <!-- tests: eng_ops_010_101_* in crates/db-core/tests; not promoted pending Joshua review -->

## More to come

New IDs are added here first (📋), then promoted to Features after tests pass.
