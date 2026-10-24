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

## Future sprints — harvested behavior

Status: **planned**. These rows are future sprints. Sprint 1 engine rows above are unchanged. The locked draft still lists the original 142 IDs; this section adds to the roadmap only.

Suggested sprint numbers continue after the current sprint plan (Sprints 0–14). They are an order for later work, not an edit to `docs/sprint-plan.md`.

Each row is reimplemented on Central’s stack: Rust, Slint, the typed object database, the SQLite query index, Automerge, and UCAN. Space seeds use Central names only.

The object menu calls existing rows where the behavior is already listed: change type (`CVS.BLK.110.203`), move to the bin (`SHL.SPC.240.201`), share (`SHL.TOP.140.401`), in-Space favorites (`SHL.SPC.230.101`), and add a property (`CVS.BLK.120.202`). `CVS.SCM.210.202` stays the type-inspector shell. `CVS.SCM.220.201` and `CVS.SCM.220.202` stay the template editor and apply action.

### Suggested sprint 15 — Object chrome

- [ ] `CVS.BLK.140.001.DSK` Open an object in the layout its type recommends: document, note, task, profile, bookmark, query, collection, or media
- [ ] `CVS.BLK.130.101.DSK` Properties sidebar for regular properties, grouped by the object’s type and by each collection it is filed under, separate from the featured header row
- [ ] `CVS.SCM.410.101.DSK` Type-settings sidebar: singular and plural name, icon, layout, header alignment, full width, and how featured properties are drawn
- [ ] `CVS.SCM.410.201.DSK` In type settings, assign each property to featured, sidebar, files, or hidden
- [ ] `CVS.SCM.410.202.DSK` Set the type’s default template and default view from the type-settings sidebar
- [ ] `CVS.BLK.410.001.DSK` Top-right object menu; omit an action the object is not allowed to perform
- [ ] `CVS.BLK.410.202.DSK` Menu: open this object with a different layout
- [ ] `CVS.BLK.410.203.DSK` Menu: duplicate the object, copying property values and the body; file bytes and saved views remain on the source
- [ ] `CVS.BLK.410.204.DSK` Menu: copy a stable link to the object
- [ ] `CVS.BLK.410.205.DSK` Menu: save this object as a template of its type
- [ ] `CVS.SHR.410.401.DSK` Menu: publish a read-only snapshot of the object, or take that snapshot down
- [ ] `CVS.BLK.160.101.DSK` Version history panel for the open object
- [ ] `CVS.BLK.160.201.DSK` Restore an earlier revision by writing it forward as a new change
- [ ] `CVS.BLK.400.201.DSK` After creating an object, ask for a type and then a template before the editor takes focus
- [ ] `CVS.BLK.110.204.DSK` Cover image with a focal position, separate from the object icon

### Suggested sprint 16 — Templates and the property library

- [ ] `ENG.VLT.230.201.COR` A template is an object of its target type, filed in a hidden template collection and left out of ordinary queries
- [ ] `CVS.SCM.400.101.DSK` Template picker lists that type’s templates by title and offers the default
- [ ] `CVS.SCM.220.203.DSK` Stamp the source template and its version on new objects, show the stamp read-only, and let the user copy current template values forward when the version is newer
- [ ] `ENG.VLT.230.202.COR` Space-wide property library: one definition shared by many types, with the format fixed after creation
- [ ] `ENG.VLT.230.203.COR` An object has one type and may be filed under many collections; each collection adds its own property values
- [ ] `CVS.SCM.230.101.DSK` Property library screen: format, colored options, allowed target types, and which objects use the property
- [ ] `CVS.SCM.230.201.DSK` Property formats for URL, email, phone, checkbox, files, date with or without a time, and object links limited to chosen types
- [ ] `CVS.SCM.230.202.DSK` Display formats for currency, percent, rating, duration, a date range, and a map point
- [ ] `ENG.VLT.230.204.COR` Uninstalling a type or property hides it in the library and keeps existing objects and stored values
- [ ] `CVS.SCM.210.203.DSK` Type library: installed types in the Space, with hidden types available to restore

### Suggested sprint 17 — Queries, views, and links

- [ ] `ENG.VLT.240.201.COR` A query object evaluates a live source of types and properties; a collection object stores an ordered membership list
- [ ] `CVS.BLK.220.201.DSK` Inline query or collection block inside a page
- [ ] `CVS.QRY.250.101.DSK` List view
- [ ] `CVS.QRY.260.201.DSK` Calendar view grouped by one date property
- [ ] `CVS.QRY.270.101.DSK` Graph of links between objects, including as a Space home
- [ ] `CVS.QRY.250.202.DSK` A saved view stores shared filters, sorts, and columns; device-only display choices stay on the device
- [ ] `CVS.BLK.150.101.DSK` Links and backlinks panel for the open object

### Suggested sprint 18 — Editor blocks

- [ ] `CVS.BLK.210.306.DSK` Bulleted list, numbered list, quote, toggle, callout, and divider blocks
- [ ] `CVS.BLK.230.201.DSK` Table block with a header row and cells
- [ ] `CVS.BLK.230.202.DSK` Link card to another object (text, card, or inline) and an inline property block
- [ ] `CVS.BLK.230.203.DSK` Table of contents and side-by-side columns
- [ ] `CVS.BLK.210.310.DSK` Mentions of objects and members inside text

### Suggested sprint 19 — Sidebar, favorites, conversation, and trees

- [ ] `SHL.SPC.250.101.DSK` Space sidebar switches between a widget board and a compact link list
- [ ] `SHL.SPC.250.201.DSK` Sidebar widgets open a single link, a tree, a short list, a compact list, or a type’s default view
- [ ] `SHL.CHN.230.201.DSK` Account-wide favorites tree with folders, synced across the owner’s devices, separate from a Space pin list
- [ ] `SHL.SPC.320.201.DSK` Space conversation entry on the Space sidebar
- [ ] `CVS.BLK.260.201.DSK` Conversation layout with messages, authors, and mark-as-read
- [ ] `ENG.VLT.250.201.COR` Journal collection: one page per calendar day; when two devices create the same day, the lowest id is the page shown
- [ ] `ENG.VLT.250.202.COR` Wiki tree on ordinary pages: parent, order, and a folder flag
- [ ] `CVS.SCM.250.201.DSK` Optional type bundles install when the user asks, and a second device adopts the same definitions

### Suggested sprint 20 — Seeds, files, members, history, and keys

- [ ] `ENG.VLT.250.203.COR` New Space seed library: Page, Note, Task, Profile, Bookmark, File, Image, Audio, Video, Query, and Collection, plus system properties for name, description, created, modified, created by, modified by, last opened, links, backlinks, and tag
- [ ] `CVS.BLK.240.201.DSK` File, image, audio, video, and PDF objects, shown as a link or an embed
- [ ] `CVS.BLK.240.202.DSK` Bookmark object that fetches a title, description, and preview image
- [ ] `CVS.SHR.220.201.DSK` Space members list, invite, and leave, expressed as UCAN capabilities
- [ ] `ENG.VLT.260.201.COR` Store a readable change history per object so the history panel can restore forward
- [ ] `ENG.VLT.260.202.COR` Export a Space to a portable folder and import that folder into another vault
- [ ] `ENG.SYN.210.402.COR` A sync relay stores ciphertext only, and the owner can point a Space at another relay without rewriting objects
- [ ] `SHL.SET.230.201.DSK` Local API keys scoped to chosen Spaces and to read or read-write
- [ ] `ENG.SRV.020.201.SVR` Optional push relay for conversation notices; the relay stores ciphertext only

## More to come

New IDs are added here first (📋), then promoted to Features after tests pass.
