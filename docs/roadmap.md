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

- [ ] `ENG.VLT.210.201.COR` Vault bootstrap — `VaultManager`, Automerge, compaction, SQLite WAL <!-- prior evidence unverified (✅): n/a -->
- [ ] `ENG.VLT.220.201.COR` Create and update an ObjectType in a Space (typed object DB write)
- [ ] `ENG.VLT.220.202.COR` Create an object of a type in a Space (typed object DB write)
- [ ] `ENG.VLT.220.203.COR` Set and change a typed property on an object (typed object DB write)
- [ ] `ENG.VLT.220.101.COR` Query objects by Space, type, and property filter from the SQLite projection (only query path for UI / HTTP / MCP; `QueryCapability` owner vs UCAN scope; `None` → empty; no caller SQL) <!-- tests: eng_vlt_220_101_* in crates/db-core; not promoted pending Joshua review -->

#### `ENG.SYN`

- [ ] `ENG.SYN.210.401.COR` `crates/db-sync` Ed25519, UCAN, Iroh QUIC P2P <!-- prior evidence unverified (✅): n/a -->

#### `ENG.CAS`

- [ ] `ENG.CAS.210.201.COR` `crates/storage-cas` BLAKE3, thumbnailer, lazy fetch <!-- prior evidence unverified (✅): n/a -->

#### `ENG.VEC`

- [ ] `ENG.VEC.210.101.COR` `crates/memory-vector` i8 quantized SIMD search <!-- prior evidence unverified (✅): n/a -->

#### `ENG.XRT`

- [ ] `ENG.XRT.210.201.COR` `crates/ext-runtime` Wasmtime + IPC supervisor <!-- prior evidence unverified (✅): n/a -->

#### `ENG.SRV`

- [ ] `ENG.SRV.010.201.SVR` Headless Docker / NAS Server Node — Axum relay, CAS, intake, NTAG424 verify <!-- prior evidence unverified (🧪): APIs + tests ✅; `Dockerfile` + `docker-compose.nas.yml` + cloudflared present -->

#### `ENG.QAH`

- [ ] `ENG.QAH.010.101.BLD` Slint UI smoke harness & `@N-####` runner

#### `ENG.OPS`

- [ ] `ENG.OPS.010.101.BLD` Dewey YAML validator & features↔roadmap sync gate

## More to come

New IDs are added here first (📋), then promoted to Features after tests pass.

## Public site harvest

Status: **planned**. These rows come from public pages on `anytype.io` and `community.anytype.io`: the home page, pricing, FAQ, and the community news, release-note, feature-request, and bug categories. Earlier sections of this file are unchanged.

Each row is a Central behavior on Rust, Slint, Material 3, the typed object database, SQLite, and Automerge. Sharing stays UCAN. Marketplace, pack, tool, plugin, and hub rows stay in the sections above.

Suggested sprint numbers start at 26 so they follow sprints 15–25 on the object-behavior harvest without editing that work. A behavior already listed in this file, or already proposed in that harvest, is not repeated here.

### Suggested sprint 26 — Writing

- [ ] `CVS.BLK.210.101.DSK` Word count for the open object
- [ ] `CVS.BLK.210.307.DSK` Drag blocks onto another object in the sidebar to move them there
- [ ] `CVS.BLK.210.308.DSK` Select, copy, cut, or quote text that spans blocks; pasted text stays text and keeps its line breaks
- [ ] `CVS.BLK.210.309.DSK` Block-select mode, separate from typing, so several blocks can be moved or styled together
- [ ] `CVS.BLK.210.319.DSK` Any block can be collapsed
- [ ] `CVS.BLK.210.320.DSK` Code blocks and inline code show the characters as typed, including markdown punctuation
- [ ] `CVS.BLK.170.102.DSK` Find on the page matches text inside collapsed toggles and opens those toggles
- [ ] `CVS.BLK.230.205.DSK` A callout or toggle can hold several nested blocks, including headings
- [ ] `CVS.BLK.230.206.DSK` Pasting a link offers mention, bookmark, or plain URL, plus paste as plain text; the last choice is remembered
- [ ] `CVS.BLK.230.207.DSK` A synced block is the same block shown in more than one object
- [ ] `CVS.BLK.230.208.DSK` Select several table cells to copy, clear, or color them; move between cells with the keyboard
- [ ] `CVS.BLK.230.209.DSK` A link card can show the description, the type, or a short content preview
- [ ] `CVS.BLK.230.101.DSK` Inline math also renders inside the table of contents and inside link titles
- [ ] `CVS.BLK.230.401.DSK` Opening a web address warns when the address looks unsafe
- [ ] `CVS.BLK.010.101.DSK` A table-of-contents rail beside the page, including jumps into collapsed sections
- [ ] `CVS.BLK.220.203.DSK` An inline query keeps the source name and rules in sync, while its views are a local copy
- [ ] `CVS.SCM.220.205.DSK` A template has its own label, separate from the name new objects inherit or leave blank
- [ ] `CVS.SCM.400.102.DSK` The template picker always offers a blank start that is not an editable template

### Suggested sprint 27 — Media, canvas, and capture

- [ ] `CVS.BLK.240.205.DSK` Image caption and crop, copy the image to the clipboard, and download the original bytes
- [ ] `CVS.BLK.240.206.DSK` Open a PDF in the app and annotate it
- [ ] `CVS.BLK.240.207.DSK` Link a file in place without copying it, or open it in another app and write the saved bytes back
- [ ] `CVS.BLK.240.208.DSK` Dropping a folder files it as a collection of file objects that keeps the folder shape
- [ ] `CVS.BLK.240.209.DSK` Insert a file that is already in the space instead of uploading a second copy
- [ ] `CVS.BLK.240.210.DSK` Before saving a bookmark, show the fetched preview; the user can keep or skip the article text; a clipped page creates a file object for an image only when asked
- [ ] `CVS.BLK.280.201.DSK` Freeform canvas object for boards and diagrams
- [ ] `CVS.BLK.280.202.DSK` Ink and handwriting on a page
- [ ] `CVS.QRY.300.101.DSK` Mind-map layout of a parent-and-child hierarchy
- [ ] `SHL.TOP.130.202.DSK` Quick-capture menu: pin types, choose the default type, and capture into the current object or a new one
- [ ] `SHL.TOP.160.201.DSK` Capture a page or a selection from the browser or the system share sheet
- [ ] `SHL.HST.050.201.DSK` Mount the vault as a folder of objects on the desktop
- [ ] `SHL.HST.050.202.AND` Expose the vault to the Android document picker, and attach a photo or video the user picks

### Suggested sprint 28 — Views and the property library

- [ ] `CVS.QRY.010.203.DSK` A new view starts as a copy of the current view's filters, sorts, and columns
- [ ] `CVS.QRY.110.206.DSK` Search inside the open view matches titles and body text
- [ ] `CVS.QRY.210.205.DSK` On a multi-value property, a batch edit can add or remove one value and leave the other values on each row as they are
- [ ] `CVS.QRY.220.204.DSK` Kanban cards can show the object cover
- [ ] `CVS.QRY.240.104.DSK` Play audio or video from a gallery card without opening the object
- [ ] `CVS.QRY.250.206.DSK` List rows show chosen properties beside or before the name, and those properties edit in place
- [ ] `CVS.QRY.260.202.DSK` Drag a card on the calendar to change its date property
- [ ] `CVS.QRY.260.203.DSK` Create an object on a chosen calendar day
- [ ] `CVS.QRY.270.202.DSK` Graph controls: filter by type, cluster, local neighborhood, relation-only edges, drag-select, fit to the window, link or delete the selection, and draw an object with no links as unlinked
- [ ] `CVS.QRY.280.101.DSK` A filter can use Current user or This object
- [ ] `CVS.QRY.280.201.DSK` Manual order is stored on the view; empty values sort last; confirming a manual order clears a conflicting sort; with no sort, new rows use creation time
- [ ] `CVS.QRY.280.202.DSK` Dropping an object onto another view writes the properties that view filters on
- [ ] `CVS.QRY.290.101.DSK` Range timeline that spans more than one day
- [ ] `CVS.QRY.310.101.DSK` Matrix view that crosses two properties
- [ ] `CVS.QRY.320.201.DSK` Export the current view to a spreadsheet file
- [ ] `CVS.SCM.230.209.DSK` Select options can be reordered, renamed, and deleted; the saved order is what views use, a rename sticks, and a deleted option leaves the menus
- [ ] `CVS.SCM.260.201.DSK` A property can be limited to one collection instead of the whole space
- [ ] `CVS.SCM.260.202.DSK` Reuse a property, template, or view definition in another space the same owner already belongs to
- [ ] `CVS.SCM.260.203.DSK` One collection is the object's primary face in search and in the graph
- [ ] `CVS.BLK.150.201.DSK` Link two objects from the menu or the graph without inserting a block
- [ ] `SHL.TOP.120.201.DSK` Save the current search as a new or existing collection

### Suggested sprint 29 — Navigation, session, and chat

- [ ] `SHL.HST.010.004.WEB` Browser shell for the same vault
- [ ] `SHL.HST.040.201.DSK` After relaunch, restore the last space, open objects, scroll position, and an optional home that opens the last object
- [ ] `SHL.HST.040.202.DSK` Object tabs: open, pin, reorder, middle-click, and drag a tab out into a new window; tabs return on relaunch
- [ ] `SHL.HST.040.203.DSK` Show two objects side by side
- [ ] `SHL.HST.060.001.MOB` Tablet layout and landscape, including sidebar widgets
- [ ] `SHL.CHN.210.202.DSK` Pin spaces to the top of the channel rail and switch the first nine with a shortcut
- [ ] `SHL.CHN.240.101.DSK` Notification inbox, a dock badge, and alerts while the window is in the background
- [ ] `SHL.CHN.250.101.DSK` Vault contact book of profiles reachable across spaces
- [ ] `SHL.CHN.410.203.DSK` First launch opens a sandbox space that stays separate from spaces the user creates
- [ ] `SHL.SPC.220.203.DSK` The user can show empty sections, including the bin and types that have no objects yet
- [ ] `SHL.SPC.230.104.DSK` Per-member favorites that other members do not see, kept apart from shared pins
- [ ] `SHL.SPC.240.205.DSK` A cleanup list beside the bin suggests objects to review; dismissing a suggestion leaves the object in place
- [ ] `SHL.SPC.250.204.DSK` Turn the open object, or a drop onto the sidebar, into a widget
- [ ] `SHL.SPC.250.205.DSK` A widget can use a calendar, board, or gallery layout
- [ ] `SHL.SPC.250.206.DSK` A tree widget can hide icons
- [ ] `SHL.SPC.260.101.DSK` All-objects browser in the main canvas, with unlinked objects called out
- [ ] `SHL.SPC.260.202.DSK` Recently opened stays on this device; recently edited can include the whole space or only the current member
- [ ] `SHL.SPC.270.101.DSK` Optional three-pane layout that keeps a tree visible while editing
- [ ] `CVS.BLK.260.207.DSK` Pin a chat message, forward it, write a code block in the composer, and download one attachment or all of them
- [ ] `CVS.BLK.290.201.DSK` Discussion on an object, with replies, reactions, and attachments, kept apart from the space conversation

### Suggested sprint 30 — Settings and search

- [ ] `SHL.SET.210.203.DSK` Editor font, text size, and justification
- [ ] `SHL.SET.210.204.DSK` A switch that leaves typed characters as typed, with symbol substitution off
- [ ] `SHL.SET.210.205.DSK` Optional auto-hide of the sidebar when the pointer leaves it
- [ ] `SHL.SET.210.206.DSK` Date format, and which weekday starts the week
- [ ] `SHL.SET.220.204.DSK` Edit the display name and picture in settings; the profile object updates with them
- [ ] `SHL.SET.240.102.DSK` Storage used per space, with a warning as the budget fills
- [ ] `SHL.SET.240.202.DSK` Choose the folder where the vault is stored, including after the vault already exists
- [ ] `SHL.SET.240.203.DSK` Local-only switch asks for confirmation and explains that other devices meet on the local network
- [ ] `SHL.SET.250.202.DSK` Numeric app PIN kept in the OS key store and required again after reboot
- [ ] `SHL.SET.270.201.DSK` In-app notice that a new version is available, including a download before the vault is unlocked
- [ ] `SHL.SET.800.301.DSK` Custom shortcuts, with a prompt when two actions claim the same keys; system shortcuts stay fixed
- [ ] `SHL.SET.500.801.DSK` Reduce motion, follow the OS text scale, and a higher-contrast option
- [ ] `SHL.SET.800.801.DSK` Interface language, including right-to-left layout
- [ ] `SHL.TOP.120.105.DSK` Search matches a partial word and non-Latin text in the body, in properties, in tags, and inside collapsed toggles; results can be filtered by type or property, and search can open a settings screen
- [ ] `SHL.SET.230.202.DSK` A local key can perform the same object, view, chat, and widget actions the shell can in the spaces it is granted

### Suggested sprint 31 — Sharing expressed as UCAN

- [ ] `CVS.SHR.220.202.DSK` The holder of a space root capability can hand that root to another member
- [ ] `CVS.SHR.230.202.DSK` Removing a member offers an export of that space, then drops their access even if the space was open

### Suggested sprint 32 — Dates, files, and backup

- [ ] `ENG.VLT.230.209.COR` A number property stores zero as a real value and shows it when the cell is not focused
- [ ] `ENG.VLT.260.204.COR` One portable reading-order document, with markdown marks, property names, tables, and view definitions, shared by export, import, and the local API
- [ ] `ENG.VLT.260.205.COR` An edit can target an outline, one block, or several operations at once; an invalid operation leaves the object unchanged
- [ ] `ENG.VLT.270.101.COR` A mention of today or tomorrow opens that journal day, and a week page lists what points at that week
- [ ] `ENG.VLT.270.201.COR` A reminder is data on the object; each device evaluates it after decrypting, and a snooze made offline wins when peers meet
- [ ] `ENG.VLT.270.202.COR` A recurring rule creates the next object on the device when its time arrives, and the server never reads the rule
- [ ] `ENG.VLT.270.203.COR` A date keeps the calendar day the user picked across time zones and daylight-saving changes, including dates imported without a time
- [ ] `ENG.VLT.280.201.COR` Scheduled local backup of a space, kept apart from sync, that the user can restore
- [ ] `ENG.VLT.280.202.COR` Copy or move objects into another space, keeping links that point inside the selection, and offer that import while the new space is created
- [ ] `ENG.VLT.290.201.COR` Deleting a type or a parent can move dependents to the bin when the user asks; otherwise those objects stay
- [ ] `ENG.SYN.210.403.COR` Local-only mode syncs only with peers on the local network
- [ ] `ENG.SYN.220.201.COR` File fetch policy: manual, a size cap for automatic download, or unlimited
- [ ] `ENG.CAS.210.202.COR` Purging a file frees its bytes and lowers the storage total
- [ ] `ENG.SRV.020.202.SVR` A reminder wake ping is an empty signal; the device decrypts the reminder and decides whether to notify

### Suggested sprint 33 — Optional on-device assistant

- [ ] `AGT.CMD.210.207.DSK` Every AI surface stays hidden until the user turns AI on
- [ ] `AGT.OBJ.210.503.DSK` In spaces the user invites it to, the assistant can create objects and apply bulk property edits; the user chooses a local model or a remote one
