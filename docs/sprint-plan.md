# Central sprint plan (Dewey v4)

> **Promotion rule:** Roadmap → Features only after a **passing Rust test + Joshua’s review**.
> Agents do not edit [`docs/features.md`](features.md). Leave the roadmap checkbox open.
> Codes: [`docs/taxonomy/dewey.md`](taxonomy/dewey.md) (LOCKED).
> Testing: [`docs/testing/workspace-qa.md`](testing/workspace-qa.md) · [`docs/testing/test-tags.md`](testing/test-tags.md).
> Versions: [`docs/versioning/versioning.md`](versioning/versioning.md).
> Stuck work: [`docs/powerline-review.md`](powerline-review.md).

Dewey IDs are `<LLL>.<MMM>.<CCC>.<III>.<PPP>`. One ID belongs to one sprint. Shared backend rows use platform `COR`.

**Harness:** Rust-native. Slint `i-slint-backend-testing` finds a control with `ElementHandle` by `accessible-label` equal to the full Dewey ID. Engines use `cargo test`. **Playwright is deferred** to a later Wasm-only sprint.

**Stack:** pure Rust, Slint with Central's own components and icons (designed in Figma, reused for the WebAssembly web app), Automerge, rusqlite. Brand is Central. Sharing is UCAN (Read, Write, Share). Queries go through `Vault::query_objects` / `VaultManager::query_objects` with `QueryCapability`. UI, HTTP, and MCP do not query storage themselves.

## Roster

Four sprint devs, one QA agent, one Figma agent, and the coordinator. A check every 10 minutes starts the next unstarted sprint only while fewer than four devs have a turn in flight. Sprints run in number order through 33, then stop for bug fixes. A stuck sprint is logged in [`docs/powerline-review.md`](powerline-review.md) and the next sprint starts.

Figma stays three pages: Production, Dev/Staging, Components. Sprint agents do not add a page. Each sprint’s UI lives in its own Slint file, included from `shell.slint` without reformatting that file or editing another sprint’s module.

## Done when

Every feature sprint is done when all of these are true:

1. Each in-scope ID has one Rust test. UI tests look up `accessible-label`. Crate tests cover IDs with no widget. The test name contains the ID in snake case, such as `shl_dok_010_001` or `eng_vlt_220_201`.
2. `cargo test` is green for every package the sprint touches.
3. The branch contains the latest `origin/staging`.
4. `cargo test --workspace` and the integrated shell tests pass on that combined tree.
5. The pull request targets `staging` and is merged there by QA after that green run.
6. `main` is not pushed or merged.
7. `docs/features.md` is not edited.

If an ID stays blocked, merge the IDs that pass, name the stuck IDs and the blocker in the pull request, and stop. Do not wait.

## Out of scope for every sprint

- Stored formula, rollup, or lookup properties, and experimental Gantt.
- Paid name registration, Anytype’s gallery, and their connector store.
- Named Obsidian or Notion importers.
- ACL, invite links, guest keys, and read receipts. Two-person chats are UCAN grants.
- Hunspell or other share-alike dictionaries.
- SubTerra, Axiom, Time-Shift, and Freelance Ops.
- Copying non-MIT source, or committing third-party screenshots.
- A fourth Figma page, a second QA agent, or a second Figma agent.

## Batches

`b1` sprint 1. `b2` sprint 2. `b3` is the integration batch already on `main`. `b4` is the text-field fix already under `staging`. `b5` sprint 3 through `b16` sprint 14. Sprints 15–33 take the next free stamp after `b16`. Do not rebuild a stamp that already shipped. Windows files are named `central-win11-vYY.MM.DDbX.exe`. The UI kit semver stays separate. Dewey IDs are not versions.

## Index

| Sprint | Title | IDs |
|---:|---|---:|
| 0 | Rust test harness and CI gate | 0 |
| 1 | ENG engines | 12 |
| 2 | SHL host and settings | 9 |
| 3 | SHL channels rail | 7 |
| 4 | SHL space sidebar | 14 |
| 5 | SHL top bar | 8 |
| 6 | CVS dashboards | 9 |
| 7 | CVS schema and sharing | 8 |
| 8 | CVS block editor | 13 |
| 9 | CVS query views | 14 |
| 10 | AGT agents | 14 |
| 11 | Extensions: marketplace shell | 6 |
| 12 | TOL ledger and billbot | 11 |
| 13 | TOL time, voting, and calendar | 8 |
| 14 | Packs, plugins, and hubs | 9 |
| 15 | Object chrome | 15 |
| 16 | Templates and the property library | 10 |
| 17 | Queries, views, and links | 7 |
| 18 | Editor blocks | 5 |
| 19 | Sidebar, favorites, conversation, and trees | 8 |
| 20 | Seeds, files, members, history, and keys | 9 |
| 21 | Editor marks, structure, and object chrome | 24 |
| 22 | Views, filters, and the property library | 24 |
| 23 | Search, links, and Space chrome | 19 |
| 24 | Files, scopes, history, and import | 12 |
| 25 | Account, devices, conversation, and agents | 26 |
| 26 | Writing | 18 |
| 27 | Media, canvas, and capture | 13 |
| 28 | Views and the property library | 21 |
| 29 | Navigation, session, and chat | 20 |
| 30 | Settings and search | 15 |
| 31 | Sharing expressed as UCAN | 2 |
| 32 | Dates, files, and backup | 14 |
| 33 | Optional on-device assistant | 2 |
| | **Total** | **406** |

Sprints 1–14 are 142 IDs. Sprints 15–33 are 264 IDs. Together they cover all 406 roadmap rows.

## Sprint 0 — Rust test harness and CI gate

**IDs:** 0

**Batch:** none (infra)

**Goal.** Make every later sprint testable in CI without a display.

**Out of scope.** Infra only. No feature ID is owned here. `DEV.TST.010.101.BLD` stays on sprint 1. An example ElementHandle may point at a control whose ID belongs to a later sprint; that example does not finish the later ID.

**Sprint gate.** No promotions. Exit is a green workspace `cargo test` in CI and one Slint `ElementHandle` test that finds a control by its Dewey `accessible-label`.

**In scope.** No feature IDs.

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 1 — ENG engines

**IDs:** 12

**Batch:** `v26.10.24b1` (used)

**Goal.** Prove the typed object database in `db-core` as the only query surface, then the rest of the engine crates.

**Out of scope.** Do the four typed-database writes and the query in the listed order before bootstrap and the other engines. UI, HTTP, and MCP call `VaultManager::query_objects` with a `QueryCapability`. Later `ENG.VLT.230+`, `ENG.SYN.210.402`, `ENG.CAS.220`, and `ENG.SRV.020` belong to sprints 16–32.

**Sprint gate.** Cargo tests in `db-core`, `db-sync`, `storage-cas`, `central-plugin-ai` (vector memory), `ext-runtime`, `server-node`, and the shell smoke. No Slint feature work.

**In scope.**

- `ENG.VLT.220.201.COR` Create and update an ObjectType in a Space (typed object DB write) <!-- tests: eng_vlt_220_201_* in crates/db-core; not promoted pending Joshua review -->
- `ENG.VLT.220.202.COR` Create an object of a type in a Space (typed object DB write) <!-- tests: eng_vlt_220_202_* in crates/db-core; not promoted pending Joshua review -->
- `ENG.VLT.220.203.COR` Set and change a typed property on an object (typed object DB write) <!-- tests: eng_vlt_220_203_* in crates/db-core; not promoted pending Joshua review -->
- `ENG.VLT.220.101.COR` Query objects by Space, type, and property filter from the SQLite projection (only query path for UI / HTTP / MCP; `QueryCapability` owner vs UCAN scope; `None` → empty; no caller SQL) <!-- tests: eng_vlt_220_101_* in crates/db-core; not promoted pending Joshua review -->
- `ENG.VLT.210.201.COR` Vault bootstrap — `VaultManager`, Automerge, compaction, SQLite WAL <!-- tests: eng_vlt_210_201_* in crates/db-core; not promoted pending Joshua review -->
- `ENG.SYN.210.401.COR` `crates/db-sync` Ed25519, UCAN, Iroh QUIC P2P <!-- tests: eng_syn_210_401_* in crates/db-sync; not promoted pending Joshua review -->
- `ENG.CAS.210.201.COR` `crates/storage-cas` BLAKE3, thumbnailer, lazy fetch <!-- tests: eng_cas_210_201_* in crates/storage-cas; not promoted pending Joshua review -->
- `AGT.VEC.210.101.COR` `plugins/ai/src/memory` i8 quantized SIMD search <!-- tests: agt_vec_210_101_* in central-plugin-ai; not promoted pending Joshua review -->
- `ENG.EXH.210.201.COR` `crates/ext-runtime` Wasmtime + IPC supervisor <!-- tests: eng_exh_210_201_* in crates/ext-runtime; not promoted pending Joshua review -->
- `ENG.SRV.010.201.SVR` Headless Docker / NAS Server Node — Axum relay, CAS, intake, NTAG424 verify <!-- tests: eng_srv_010_201_* in apps/server-node; not promoted pending Joshua review -->
- `DEV.TST.010.101.BLD` Slint UI smoke harness & `@N-####` runner <!-- tests: dev_tst_010_101_* in apps/central-shell/tests/shell_ui_smoke.rs; not promoted pending Joshua review -->
- `DEV.OPS.010.101.BLD` Dewey YAML validator & features↔roadmap sync gate <!-- tests: dev_ops_010_101_* in crates/db-core/tests; not promoted pending Joshua review -->

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 2 — SHL host and settings

**IDs:** 9

**Batch:** `v26.10.24b2` (used)

**Goal.** Window host, Central design tokens, adaptive chrome, and the first settings surfaces.

**Out of scope.** Only the nine IDs below. Later host, session, and settings IDs in sprints 23–30 are out of scope, including `SHL.ENT.040`, `SHL.ENT.050`, `SHL.SET.210.203` and after, and `SHL.SET.220.202`.

**Sprint gate.** Slint tests in `apps/central-shell` for each ID. Own Slint file for host and settings. Do not reformat `shell.slint`.

**In scope.**

- `SHL.ENT.010.001.DSK` Base 4-zone Slint window frame & splitter geometry <!-- tests: shl_ent_010_001_* in apps/central-shell/tests; not promoted pending Joshua review -->
- `SHL.ENT.010.002.DSK` Central surface & color tokens (`design-tokens.slint`) <!-- tests: shl_ent_010_002_* in apps/central-shell/tests; not promoted pending Joshua review -->
- `SHL.ENT.010.003.DSK` Typography & icon font loader <!-- tests: shl_ent_010_003_* in apps/central-shell/tests; not promoted pending Joshua review -->
- `SHL.ENT.020.001.MOB` Screen_09 adaptive mobile bottom navigation bar <!-- tests: shl_ent_020_001_* in apps/central-shell/tests; not promoted pending Joshua review -->
- `SHL.ENT.030.001.WIN` Windows 11 native `.exe` build without WebView2 <!-- tests: shl_ent_030_001_* in apps/central-shell/tests; not promoted pending Joshua review -->
- `SHL.SET.210.201.DSK` Appearance / accent theme preferences <!-- tests: shl_set_210_201_* in apps/central-shell/tests; not promoted pending Joshua review -->
- `SHL.SET.210.202.DSK` Rail collapse preferences <!-- tests: shl_set_210_202_* in apps/central-shell/tests; not promoted pending Joshua review -->
- `SHL.SET.220.101.DSK` Ed25519 identity / profile display <!-- tests: shl_set_220_101_* in apps/central-shell/tests; not promoted pending Joshua review -->
- `SHL.SET.220.201.DSK` Reset / Wipe Local Vault button <!-- tests: shl_set_220_201_* in apps/central-shell/tests; not promoted pending Joshua review -->

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 3 — SHL channels rail

**IDs:** 7

**Batch:** `v26.10.24b5` (sprint 3)

**Goal.** Zone 1 channels, the two global pins, the spaces list, community hubs, and new-space creation.

**Out of scope.** Only these seven IDs. Account favorites, space pin shortcuts, the notification inbox, the contact book, and sandbox-space launch belong to sprints 19, 23, and 29.

**Sprint gate.** Each control has `accessible-label` equal to its Dewey ID. New space creates a UCAN root, not an ACL invite.

**In scope.**

- `SHL.DOK.010.001.DSK` Channel sidebar surface, subtle right border & top-left toggle (200 → 64 → 0px) <!-- prior evidence unverified (✅): `shell.slint` ZONE 1 -->
- `SHL.DOK.110.201.DSK` Global Pin 1: Master Command Center Dashboard button
- `SHL.DOK.120.201.DSK` Global Pin 2: Agent CC Agent Space button
- `SHL.DOK.210.101.DSK` Local Spaces list bound to `VecModel<UiSpace>` <!-- prior evidence unverified (✅): `main.rs` bind spaces -->
- `SHL.DOK.210.201.DSK` `select_space(space_id)` switching active vault partition <!-- prior evidence unverified (✅): `UiIntent::SwitchSpace` -->
- `SHL.DOK.220.101.DSK` Joined Public Community Hubs list (generic third-party)
- `SHL.DOK.410.201.DSK` + New Space creation modal & UCAN root initialization <!-- prior evidence unverified (✅): `UiIntent::CreateSpace` -->

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 4 — SHL space sidebar

**IDs:** 14

**Batch:** `v26.10.24b6` (sprint 4)

**Goal.** Zone 2 space rail: overview pin, agents, types, favorites, and the bin.

**Out of scope.** Only these fourteen IDs. Widget boards, wiki trees, journal entry, and per-member favorites belong to sprints 19, 23, and 29.

**Sprint gate.** Sidebar tests in the space-sidebar Slint file. Bin actions are soft-delete, restore, and purge.

**In scope.**

- `SHL.RAL.020.001.DSK` Widgets sidebar container, active Space title header & top-left show/hide toggle (200 ↔ 0px) <!-- prior evidence unverified (✅): n/a -->
- `SHL.RAL.210.009.DSK` Space Pin 1: Space Overview Dashboard button
- `SHL.SPC.210.101.DSK` Space Agents section listing `system/agent` objects
- `SHL.SPC.210.201.DSK` Click Space Agent → open Agent Chat (`AGT.PRF`)
- `SHL.SPC.210.202.DSK` + New Agent button in Space Agents section
- `SHL.RAL.210.002.DSK` Object Types / Sets tree with live SQLite counts <!-- prior evidence unverified (✅): n/a -->
- `SHL.RAL.210.205.DSK` Click Object Type → route Zone 4 to Query View <!-- prior evidence unverified (✅): n/a -->
- `SHL.RAL.430.002.DSK` + New Type popover / custom type creation <!-- prior evidence unverified (✅): `UiIntent::CreateCustomType` -->
- `SHL.RAL.210.003.DSK` Favorites list
- `SHL.RAL.210.004.DSK` Saved Views nav links
- `SHL.RAL.210.005.DSK` Installed Tool shortcut links
- `SHL.RAL.240.001.DSK` Trash / Bin soft-delete list
- `SHL.RAL.240.202.DSK` Restore from Bin
- `SHL.RAL.240.203.DSK` Permanent purge from Bin

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 5 — SHL top bar

**IDs:** 8

**Batch:** `v26.10.24b7` (sprint 5)

**Goal.** Zone 3 top bar: breadcrumbs, search, new object, sync pill, share, and the Co-Pilot toggle.

**Out of scope.** Only these eight IDs. Richer search, sync detail, progress, and notices belong to sprints 23, 27, 28, and 30. Share is a UCAN trigger.

**Sprint gate.** Top-bar Slint file. Search calls the vault query and vector APIs. It does not query SQLite itself.

**In scope.**

- `SHL.TOP.010.001.DSK` Sticky horizontal topbar layout <!-- prior evidence unverified (✅): n/a -->
- `SHL.TOP.110.101.DSK` Breadcrumb trail display <!-- prior evidence unverified (🧪): `breadcrumb_trail` property -->
- `SHL.TOP.110.102.DSK` Back / forward navigation stack
- `SHL.TOP.120.101.DSK` Global command & i8 semantic vector search bar
- `SHL.TOP.130.201.DSK` Primary + New Object button <!-- prior evidence unverified (✅): `UiIntent::CreateObject` -->
- `SHL.TOP.140.101.DSK` Iroh P2P sync status pill <!-- prior evidence unverified (🧪): chrome present; not full live peer health -->
- `SHL.TOP.140.401.DSK` Share Object UCAN context trigger <!-- prior evidence unverified (🧪): share button; placeholder target space -->
- `SHL.TOP.150.201.DSK` [🤖 Ask Central Agent] Co-Pilot Drawer toggle (Cmd+J)

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 6 — CVS dashboards

**IDs:** 9

**Batch:** `v26.10.24b8` (sprint 6)

**Goal.** Global Command Center and Space Overview bento, plus the four built-in cards.

**Out of scope.** Only these nine IDs. The file-backup widget `SHL.BNT.310.105.DSK` is sprint 24.

**Sprint gate.** Dashboard Slint file. Widget data comes from the vault query API.

**In scope.**

- `SHL.BNT.010.002.DSK` Responsive bento-grid dashboard canvas & widget slot router
- `SHL.BNT.110.203.DSK` + Add Widget toolbar
- `SHL.BNT.110.202.DSK` Customize Dashboard Layout
- `SHL.BNT.240.101.DSK` Global Master Command Center view
- `SHL.BNT.240.102.DSK` Space Overview Dashboard view
- `SHL.BNT.310.101.DSK` Built-in Bento: QuickCaptureCard
- `SHL.BNT.310.102.DSK` Built-in Bento: TodayScheduleCard
- `SHL.BNT.310.103.DSK` Built-in Bento: PinnedObjectsCard
- `SHL.BNT.310.104.DSK` Built-in Bento: StorageHealthCard

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 7 — CVS schema and sharing

**IDs:** 8

**Batch:** `v26.10.24b9` (sprint 7)

**Goal.** Type and template editing, plus the UCAN share tables.

**Out of scope.** Only these eight IDs. The property library, type settings sidebar, member list, and member-root handoff belong to sprints 15, 16, 20, 25, and 31. Grants are UCAN Read, Write, or Share.

**Sprint gate.** Schema and sharing Slint files. Revoke calls the existing share-grant path.

**In scope.**

- `CVS.SCM.210.201.DSK` Custom ObjectType creation <!-- prior evidence unverified (🧪): `CreateCustomType` modal; not full inspector -->
- `CVS.SCM.210.202.DSK` Property schema designer / type inspector
- `CVS.SCM.220.201.DSK` Reusable Template (`system/template`) block-tree editor
- `CVS.SCM.220.202.DSK` Apply template to new object
- `SHL.SHR.210.101.DSK` Outbound shared objects table <!-- prior evidence unverified (🧪): shared_data tab -->
- `SHL.SHR.210.102.DSK` Inbound shared objects table
- `SHL.SHR.210.103.DSK` Group grants by Space (generic labels) <!-- prior evidence unverified (🧪): n/a -->
- `SHL.SHR.210.401.DSK` 1-click Revoke Share <!-- prior evidence unverified (✅): `UiIntent::RevokeShareGrant` -->

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 8 — CVS block editor

**IDs:** 13

**Batch:** `v26.10.24b10` (sprint 8)

**Goal.** Object page: title, icon, type, properties, and the first block operations.

**Out of scope.** Only these thirteen IDs. Layouts, menus, marks, lists, tables, and media belong to sprints 15, 18, 21, and 26–27.

**Sprint gate.** Block editor Slint file plus `editor-block` crate tests for split, merge, slash, reorder, and delete.

**In scope.**

- `CVS.BLK.010.001.DSK` Zone 4 Object Editor scroll container <!-- prior evidence unverified (✅): n/a -->
- `CVS.BLK.110.201.DSK` Editable object title <!-- prior evidence unverified (✅): `update_object_title` -->
- `CVS.BLK.110.202.DSK` Object icon picker
- `CVS.BLK.110.203.DSK` Clickable Type badge mutation <!-- prior evidence unverified (✅): `change_object_type` -->
- `CVS.BLK.120.101.DSK` Dynamic properties header <!-- prior evidence unverified (✅): n/a -->
- `CVS.BLK.120.201.DSK` Inline property value editing <!-- prior evidence unverified (✅): `update_object_property` -->
- `CVS.BLK.120.202.DSK` + Add Property schema popover <!-- prior evidence unverified (✅): `add_property_to_object` -->
- `CVS.BLK.120.401.DSK` Per-property privacy lock toggle <!-- prior evidence unverified (✅): `toggle_property_visibility` -->
- `CVS.BLK.210.301.DSK` Enter key → split / insert block <!-- prior evidence unverified (✅): `split_or_insert_block` / `editor-block::split_or_insert_after` -->
- `CVS.BLK.210.302.DSK` Backspace at offset 0 → merge into previous block <!-- prior evidence unverified (🧪): `MergeEditorBlock` + `editor-block::merge` exist; **not wired in `central-shell`** -->
- `CVS.BLK.210.303.DSK` `/slash` command kind conversion (`/h1`, `/todo`, `/code`, `/embed`) <!-- prior evidence unverified (✅): `update_block_text_or_slash` -->
- `CVS.BLK.210.304.DSK` Block reorder up / down <!-- prior evidence unverified (✅): `reorder_block` in shell -->
- `CVS.BLK.210.305.DSK` Delete empty / selected block <!-- prior evidence unverified (✅): `delete_block` -->

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 9 — CVS query views

**IDs:** 14

**Batch:** `v26.10.24b11` (sprint 9)

**Goal.** Table, Kanban, Timeline, and Gallery, plus filter, sort, and group.

**Out of scope.** List, calendar, graph, filter builder, and later view chrome belong to sprints 17, 22, and 28. Gallery layout mode `CVS.QRY.240.201.DSK` lands before thumbnail binding `CVS.QRY.240.102.DSK`.

**Sprint gate.** Query-view Slint file. Every row set comes from `Vault::query_objects` or `VaultManager::query_objects`.

**In scope.**

- `CVS.QRY.010.001.DSK` View tab switcher chrome (Table | Kanban | Timeline | Gallery) <!-- prior evidence unverified (✅): n/a -->
- `CVS.QRY.010.201.DSK` + New View button
- `CVS.QRY.110.201.DSK` Status filter bar <!-- prior evidence unverified (✅): `set_view_filter` / `status_filter` -->
- `CVS.QRY.110.202.DSK` Sort ascending / descending toggle <!-- prior evidence unverified (✅): `sort_descending` -->
- `CVS.QRY.110.203.DSK` Group-by control
- `CVS.QRY.210.201.DSK` TableView spreadsheet grid <!-- prior evidence unverified (✅): n/a -->
- `CVS.QRY.210.202.DSK` Table inline cell / title editing <!-- prior evidence unverified (✅): n/a -->
- `CVS.QRY.220.201.DSK` KanbanView status columns <!-- prior evidence unverified (✅): n/a -->
- `CVS.QRY.220.202.DSK` Kanban card move → status callback <!-- prior evidence unverified (✅): `MoveCardStatus` -->
- `CVS.QRY.230.201.DSK` TimelineView 24-hour schedule grid <!-- prior evidence unverified (✅): n/a -->
- `CVS.QRY.240.101.DSK` GalleryView visual card grid UI <!-- prior evidence unverified (🧪): gallery tab in `shell.slint` -->
- `CVS.QRY.240.201.DSK` **Prerequisite:** add `ViewLayout::Gallery` to `db-core` + indexer/migration <!-- prior evidence unverified (📋): **strict gate before Gallery → ✅**; no code in this PR -->
- `CVS.QRY.240.102.DSK` Gallery CAS thumbnail binding (<20KB) <!-- prior evidence unverified (📋): depends on `.240.201` -->
- `CVS.QRY.420.001.DSK` RadialClockPicker analog dial <!-- prior evidence unverified (🧪): hour/duration quick controls only; not full analog component -->

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 10 — AGT agents

**IDs:** 14

**Batch:** `v26.10.24b12` (sprint 10)

**Goal.** Agent CC, a space agent, the Co-Pilot drawer, local-or-cloud routing, and conflict pick-winner.

**Out of scope.** Schedules, effect traces, credential isolation, and the on-switch belong to sprints 25 and 33. Do not turn AI surfaces on by default.

**Sprint gate.** Agent Slint files plus Central agent router tests in `central-plugin-ai`. Credentials stay out of prompts.

**In scope.**

- `AGT.CMD.210.201.DSK` Multi-agent command center UI
- `AGT.CMD.210.202.DSK` Background task monitor
- `AGT.CMD.210.203.DSK` Procedural memory browser
- `AGT.CMD.310.201.DSK` Local GGUF model downloader & manager
- `AGT.PRF.110.401.DSK` Agent header: system prompt editor
- `AGT.PRF.110.402.DSK` Temperature & routing controls
- `AGT.PRF.110.403.DSK` Scoped Space memory lock
- `AGT.PRF.110.404.DSK` MCP tool grant checkboxes
- `AGT.PRF.210.501.DSK` Persistent conversation thread UI
- `AGT.PRF.210.502.DSK` Agent-to-agent query hooks
- `AGT.CMD.010.001.DSK` Collapsible right-hand split drawer chrome
- `AGT.CMD.210.501.DSK` Context-aware chat grounded on open ObjectDoc / View
- `AGT.RTR.210.201.COR` Route between local GGUF and cloud API <!-- prior evidence unverified (🧪): `DualInferenceRouter` + trait + Gemini URL validator + MockDualBackend; **no `llama-cpp-rs` / `rig-core` deps** -->
- `SHL.CFL.410.501.DSK` Interactive merge / pick-winner card for `MultiValueConflict`

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 11 — Extensions: marketplace shell

**IDs:** 6

**Batch:** `v26.10.24b13` (sprint 11)

**Goal.** Central’s Marketplace: search, hubs, packs, tools, and plugins.

**Out of scope.** This is Central’s marketplace. Anytype’s gallery and connector store are out of scope. No extra tabs beyond the six IDs.

**Sprint gate.** Marketplace Slint file. Install actions record a local install. They do not call a third-party gallery.

**In scope.**

- `EXT.MKT.010.001.DSK` Marketplace overlay frame <!-- prior evidence unverified (🧪): `extension_library_open` toggle only -->
- `EXT.MKT.110.101.DSK` Marketplace search field
- `EXT.MKT.211.201.DSK` Tab 1: browse & join Community Hubs
- `EXT.MKT.212.201.DSK` Tab 2: preview & inject `.pack` templates
- `MKT.TTL.210.201.DSK` Tab 3: install / uninstall in-shell Tools
- `EXT.MKT.213.201.DSK` Plugins tab: install / uninstall
- `EXT.MKT.214.201.DSK` Tools tab: install / uninstall (`MKT.TTL` retired #213; reinstated Joshua 2026-12-12)

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 12 — TOL ledger and billbot

**IDs:** 11

**Batch:** `v26.10.24b14` (sprint 12)

**Goal.** Ledger-finance and billing tools, including their bento cards and MCP tools.

**Out of scope.** Time, voting, and the tax widget are sprint 13. No payment-provider checkout.

**Sprint gate.** Tool views in their own Slint files. MCP tools are registered and covered by crate tests.

**In scope.**

- `APP.LDG.010.201.DSK` Ledger-Finance manifest & Space activation
- `APP.LDG.110.201.DSK` Inject Transaction / BudgetAccount / Receipt schemas
- `APP.LDG.210.201.DSK` Mount DoubleEntryLedger view
- `APP.LDG.220.201.DSK` Mount ReceiptInspector view
- `APP.LDG.310.101.DSK` NetWorth / Budget bento card
- `APP.LDG.510.501.DSK` Register `categorize_transactions` MCP tool
- `PLG.INV.110.201.DSK` Inject Invoice schemas
- `PLG.INV.210.201.DSK` Mount InvoicePreview / billing board
- `PLG.INV.310.101.DSK` Unpaid Invoices bento widget
- `PLG.INV.350.201.DSK` `/invoice` slash-embed
- `PLG.INV.510.501.DSK` Register `generate_invoice` MCP tool

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 13 — TOL time, voting, and calendar

**IDs:** 8

**Batch:** `v26.10.24b15` (sprint 13)

**Goal.** Time blocks, the voting board, and the compound-interest estimator.

**Out of scope.** Only these eight IDs. Journal dates and reminders are sprint 32.

**Sprint gate.** Tool Slint files. The timer pill in the top bar is `PLG.TPO.350.201.DSK` and must not rewrite the sprint 5 top-bar file.

**In scope.**

- `PLG.TPO.110.201.DSK` Inject TimeBlock schema
- `PLG.TPO.210.201.DSK` Mount auto-scheduler into TimelineView
- `PLG.TPO.310.101.DSK` Active Billable Timer bento widget
- `PLG.TPO.350.201.DSK` Compact timer pill in Topbar
- `TOL.POL.110.201.DSK` Inject VotingTopic schemas
- `TOL.POL.210.201.DSK` Mount TopicVoting / Roadmap Board
- `TOL.POL.310.101.DSK` Top Active Polls bento card
- `TOL.CLC.310.201.DSK` Compound-interest / 1099 tax estimator widget

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 14 — Packs, plugins, and hubs

**IDs:** 9

**Batch:** `v26.10.24b16` (sprint 14)

**Goal.** First-party pack install, the listed connectors, and a user-hosted hub.

**Out of scope.** Only these nine IDs. SubTerra, Axiom, Time-Shift, and Freelance Ops are out of scope until a third party publishes them. `PLG.ATP` is a Central MCP client, not their gallery.

**Sprint gate.** Pack, plugin, and hub modules in their own files. This sprint leaves staging green for everything already merged plus these nine IDs.

**In scope.**

- `PCK.CRM.110.201.DSK` Sovereign CRM Pack schema + pipeline injection
- `PCK.JRN.110.201.DSK` Second-Brain Journal Pack templates
- `PLG.BNK.610.201.DSK` Banking-Sync encrypted setup & ingestion
- `PLG.GML.610.201.DSK` Gmail Wasm OAuth/IMAP ingestion
- `PLG.GCL.610.201.DSK` Google Calendar ↔ TimeBlock sync
- `PLG.NFC.410.401.AND` NTAG424 tag tap verification <!-- prior evidence unverified (🧪): `hw-solana-nfc` + server verify; no mobile shell -->
- `PLG.MED.610.201.DSK` Media-Automation IPC (DaVinci/OBS)
- `PLG.ATP.610.201.DSK` Anytype MCP connector client <!-- prior evidence unverified (🧪): `conn-anytype-mcp`; not Extension Library UX -->
- `HUB.CUS.010.401.DSK` Custom User-Hosted Hub join/host flow

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 15 — Object chrome

**IDs:** 15

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Open an object in the layout its type recommends, and give it a type-settings sidebar, object menu, history, and cover.

**Out of scope.** Do not rebuild sprint 8’s title, type badge, or property editor. Menu actions that already have IDs stay on those IDs: change type `CVS.BLK.110.203`, bin `SHL.RAL.240.001`, share `SHL.TOP.140.401`, favorites `SHL.RAL.210.003`, add property `CVS.BLK.120.202`. Publish is a read-only snapshot, not an ACL invite.

**Sprint gate.** History restore writes a new change forward. It does not rewrite past revisions.

**In scope.**

- `CVS.BLK.140.001.DSK` Open an object in the layout its type recommends: document, note, task, profile, bookmark, query, collection, or media
- `SHL.RAL.270.001.DSK` Properties sidebar: the object's properties with their values in the type's order (Header, then Properties panel), with an Edit type button (replaces the retired `CVS.BLK.130.101.DSK`; #201)
- `SHL.RAL.250.001.DSK` Editing type sidebar: Cancel and Save, type name and plural, Layout, Templates and Properties (replaces `CVS.SCM.410.101`, retired)
- `SHL.RAL.340.001.DSK` Properties widget in the editing type sidebar (#206)
- `SHL.RAL.340.101.DSK`–`SHL.RAL.340.104.DSK` Header, panel, hidden, and found-in-objects sections
- `SHL.RAL.340.201.DSK` Add, found-add, and remove property writes
- `SHL.RAL.340.301.DSK` Drag between sections
- `SHL.RAL.330.101.DSK` Templates widget cards in the editing type sidebar (#205)
- `SHL.RAL.330.201.DSK` Templates widget plus adds a template (#205)
- `SHL.RAL.330.202.DSK` Set the type's default template from the Templates widget, on Save (replaces `CVS.SCM.410.202`, retired; #205)
- `CVS.BLK.410.001.DSK` Top-right object menu; omit an action the object is not allowed to perform
- `CVS.BLK.410.202.DSK` Menu: open this object with a different layout
- `CVS.BLK.410.203.DSK` Menu: duplicate the object, copying property values and the body; file bytes and saved views remain on the source
- `CVS.BLK.410.204.DSK` Menu: copy a stable link to the object
- `CVS.BLK.410.205.DSK` Menu: save this object as a template of its type
- `SHL.SHR.410.401.DSK` Menu: publish a read-only snapshot of the object, or take that snapshot down
- `CVS.BLK.160.101.DSK` Version history panel for the open object
- `CVS.BLK.160.201.DSK` Restore an earlier revision by writing it forward as a new change
- `CVS.BLK.400.201.DSK` After creating an object, ask for a type and then a template before the editor takes focus
- `CVS.BLK.110.204.DSK` Cover image with a focal position, separate from the object icon

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 16 — Templates and the property library

**IDs:** 10

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Templates are hidden objects of the target type. Properties are one Space-wide library shared by many types.

**Out of scope.** Sprint 7 still owns the template editor and apply action (`CVS.SCM.220.201`, `CVS.SCM.220.202`). This sprint adds the library, formats, and uninstall-hides behavior. No stored formula, rollup, or lookup.

**Sprint gate.** Template objects are left out of ordinary queries. Format is fixed after creation.

**In scope.**

- `ENG.VLT.230.201.COR` A template is an object of its target type, filed in a hidden template collection and left out of ordinary queries
- `CVS.SCM.400.101.DSK` Template picker lists that type’s templates by title and offers the default
- `CVS.SCM.220.203.DSK` Stamp the source template and its version on new objects, show the stamp read-only, and let the user copy current template values forward when the version is newer
- `ENG.VLT.230.202.COR` Space-wide property library: one definition shared by many types, with the format fixed after creation
- `ENG.VLT.230.203.COR` An object has one type and may be filed under many collections; each collection adds its own property values
- `CVS.SCM.230.101.DSK` Property library screen: format, colored options, allowed target types, and which objects use the property
- `CVS.SCM.230.201.DSK` Property formats for URL, email, phone, checkbox, files, date with or without a time, and object links limited to chosen types
- `CVS.SCM.230.202.DSK` Display formats for currency, percent, rating, duration, a date range, and a map point
- `ENG.VLT.230.204.COR` Uninstalling a type or property hides it in the library and keeps existing objects and stored values
- `CVS.SCM.210.203.DSK` Type library: installed types in the Space, with hidden types available to restore

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 17 — Queries, views, and links

**IDs:** 7

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Separate a live query from a stored collection, and add list, calendar, and graph.

**Out of scope.** Sprint 9 still owns table, kanban, timeline, and gallery. Filter builders and calendar drag belong to sprints 22 and 28.

**Sprint gate.** A saved view stores shared filters, sorts, and columns. Device-only display choices stay on the device.

**In scope.**

- `ENG.VLT.240.201.COR` A query object evaluates a live source of types and properties; a collection object stores an ordered membership list
- `CVS.BLK.220.201.DSK` Inline query or collection block inside a page
- `CVS.QRY.250.101.DSK` List view
- `CVS.QRY.260.201.DSK` Calendar view grouped by one date property
- `CVS.QRY.270.101.DSK` Graph of links between objects, including as a Space home
- `CVS.QRY.250.202.DSK` A saved view stores shared filters, sorts, and columns; device-only display choices stay on the device
- `CVS.BLK.150.101.DSK` Links and backlinks panel for the open object

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 18 — Editor blocks

**IDs:** 5

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Lists, quotes, toggles, callouts, dividers, tables, link cards, and mentions.

**Out of scope.** Inline marks, indent, drag, and spellcheck are sprint 21. Nested callouts and synced blocks are sprint 26.

**Sprint gate.** Block kinds live in `editor-block` with a Slint test per ID.

**In scope.**

- `CVS.BLK.210.306.DSK` Bulleted list, numbered list, quote, toggle, callout, and divider blocks
- `CVS.BLK.230.201.DSK` Table block with a header row and cells
- `CVS.BLK.230.202.DSK` Link card to another object (text, card, or inline) and an inline property block
- `CVS.BLK.230.203.DSK` Table of contents and side-by-side columns
- `CVS.BLK.210.310.DSK` Mentions of objects and members inside text

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 19 — Sidebar, favorites, conversation, and trees

**IDs:** 8

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** A widget-or-list sidebar, account favorites, one Space conversation, journal days, and a wiki tree.

**Out of scope.** Sprint 4 still owns the first sidebar sections. Richer widget drag, three-pane layout, and object discussion are sprint 29. One conversation per Space.

**Sprint gate.** Journal conflicts keep the lowest id as the page shown. Favorites sync across the owner’s devices and stay separate from Space pins.

**In scope.**

- `SHL.RAL.350.101.DSK` Space sidebar switches between a widget board and a compact link list
- `SHL.RAL.350.201.DSK` Sidebar widgets open a single link, a tree, a short list, a compact list, or a type’s default view
- `SHL.DOK.230.201.DSK` Account-wide favorites tree with folders, synced across the owner’s devices, separate from a Space pin list
- `SHL.RAL.210.209.DSK` Space conversation entry on the Space sidebar
- `CVS.BLK.260.201.DSK` Conversation layout with messages, authors, and mark-as-read
- `ENG.VLT.250.201.COR` Journal collection: one page per calendar day; when two devices create the same day, the lowest id is the page shown
- `ENG.VLT.250.202.COR` Wiki tree on ordinary pages: parent, order, and a folder flag
- `CVS.SCM.250.201.DSK` Optional type bundles install when the user asks, and a second device adopts the same definitions

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 20 — Seeds, files, members, history, and keys

**IDs:** 9

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Ship the Central seed types, file and bookmark objects, UCAN members, a readable history, a portable Space folder, and local API keys.

**Out of scope.** Seed names are Central’s: Page, Note, Task, Profile, Bookmark, File, Image, Audio, Video, Query, Collection. No SubTerra or Axiom seeds. Member invite and leave are UCAN capabilities, not ACL invites. Named Obsidian or Notion importers are out of scope.

**Sprint gate.** The relay stores ciphertext only. Changing relay does not rewrite objects.

**In scope.**

- `ENG.VLT.250.203.COR` New Space seed library: Page, Note, Task, Profile, Bookmark, File, Image, Audio, Video, Query, and Collection, plus system properties for name, description, created, modified, created by, modified by, last opened, links, backlinks, and tag
- `CVS.BLK.240.201.DSK` File, image, audio, video, and PDF objects, shown as a link or an embed
- `CVS.BLK.240.202.DSK` Bookmark object that fetches a title, description, and preview image
- `ENG.MBR.220.201.COR` Space members list, invite, and leave, expressed as UCAN capabilities
- `ENG.VLT.260.201.COR` Store a readable change history per object so the history panel can restore forward
- `ENG.VLT.260.202.COR` Export a Space to a portable folder and import that folder into another vault
- `ENG.SYN.210.402.COR` A sync relay stores ciphertext only, and the owner can point a Space at another relay without rewriting objects
- `SHL.SET.230.201.DSK` Local API keys scoped to chosen Spaces and to read or read-write
- `ENG.SRV.020.201.SVR` Optional push relay for conversation notices; the relay stores ciphertext only

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 21 — Editor marks, structure, and object chrome

**IDs:** 24

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Undo, indent, inline marks, drag, paste, spellcheck, and the note, task, and profile layouts.

**Out of scope.** Sprint 15 owns the first object menu and history panel. This sprint adds the difference view, block links, and Markdown export. Spellcheck dictionaries are MIT or BSD only.

**Sprint gate.** Discarding a new untouched object does not delete an object the user edited. Stamps in the properties sidebar are read-only.

**In scope.**

- `CVS.BLK.210.311.DSK` Undo and redo on the open object
- `CVS.BLK.210.312.DSK` Indent and outdent a block, including items in a list
- `CVS.BLK.210.313.DSK` Inline marks for bold, italic, strike, underline, code, and link, plus alignment and text or background color
- `CVS.BLK.210.314.DSK` Drag a block, including into a column or beside another block
- `CVS.BLK.210.315.DSK` Duplicate the selected block
- `CVS.BLK.210.316.DSK` Paste structured text and keep headings, lists, and links
- `CVS.BLK.210.317.DSK` Choose the language on a code block
- `CVS.BLK.210.318.DSK` A third-level heading, and a heading that collapses the blocks under it
- `CVS.BLK.170.101.DSK` Find and replace inside the open object
- `CVS.BLK.170.301.DSK` On-device spellcheck with a personal word list; shipped dictionaries are MIT or BSD
- `CVS.BLK.230.204.DSK` An equation, diagram, or chart the shell renders on the device
- `CVS.BLK.240.203.DSK` A bookmark or file preview shows empty, working, ready, or failed, and a failed preview can be retried
- `CVS.BLK.110.205.DSK` A description slot under the title, one per object
- `CVS.BLK.110.207.DSK` A cover can be a solid color or a gradient as well as an image
- `CVS.BLK.140.002.DSK` A completed task strikes its title
- `CVS.BLK.140.003.DSK` A note is title-first like Anytype's Page: title, description and properties, then the body; a new note opens with the caret in the title
- `CVS.BLK.140.004.DSK` A profile draws a contact card with the name, image, and featured properties
- `CVS.BLK.140.005.DSK` A task can sit in inbox, anytime, or someday, and can carry a planned day and a deadline
- `CVS.BLK.160.102.DSK` Show the difference between two revisions; the history view includes synced fields
- `CVS.BLK.410.207.DSK` Copy a link that opens a specific block
- `CVS.BLK.410.208.DSK` Export the open object as Markdown
- `CVS.BLK.400.202.DSK` Discard a new object the user leaves before editing
- `CVS.BLK.130.102.DSK` Stamps and the template record are read-only in the properties sidebar
- `CVS.BLK.130.201.DSK` File the object under more collections, or remove a filing, while the type stays the same

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 22 — Views, filters, and the property library

**IDs:** 24

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** A real filter builder, column summaries, board and gallery options, and the rest of the property formats.

**Out of scope.** Sprint 9 owns the first filter, sort, and group controls. Sprint 16 owns the first property formats. Do not add formula, rollup, or lookup. Experimental Gantt is out of scope.

**Sprint gate.** A view stays editable when a named property is gone, and that rule is marked. A view group keeps at least one view.

**In scope.**

- `CVS.QRY.110.204.DSK` Filter builder with and/or groups, comparisons, text match, empty checks, and relative dates such as yesterday, today, this week, and a number of days ago
- `CVS.QRY.110.205.DSK` Group a date property by day, week, month, or year
- `CVS.QRY.210.203.DSK` Table columns can be shown or hidden, resized, wrapped, and given a date display
- `CVS.QRY.210.204.DSK` Set one property on several selected rows
- `CVS.QRY.210.105.DSK` A view column can summarize count, empty, sum, average, median, minimum, and maximum
- `CVS.QRY.220.203.DSK` On a board, hide a group, color a group, and order cards by hand inside a group
- `CVS.QRY.240.103.DSK` Gallery cards choose a size, a cover property, fit or fill, and whether the icon shows
- `CVS.QRY.250.205.DSK` A saved view stays editable when a property it names is gone, and that rule is marked; a view group keeps at least one view
- `CVS.QRY.250.103.DSK` A list row can be a single line, or a title with the description under it
- `CVS.QRY.010.202.DSK` A row created inside a view uses that view’s default type and template
- `CVS.QRY.410.101.DSK` Open a row beside the list and keep the list on screen
- `CVS.QRY.250.203.DSK` Drag objects into a collection and reorder the members
- `CVS.QRY.250.204.DSK` Edit the types and properties a query watches
- `CVS.QRY.260.102.DSK` Open a calendar day and list the objects dated that day
- `CVS.BLK.220.202.DSK` A page can hold several named view groups, each with its own ordered views
- `CVS.SCM.220.204.DSK` A collection remembers its own default template for rows created inside it
- `CVS.SCM.230.203.DSK` Open a select option as its own object
- `CVS.SCM.230.204.DSK` A property can carry a default value and a maximum number of values
- `CVS.SCM.230.205.DSK` A member property stores Space identities, and a person who has left stays until someone changes the value
- `CVS.SCM.230.206.DSK` Property formats for short text, long text, and markdown
- `CVS.SCM.230.207.DSK` An object-link picker can require chosen types and an extra saved condition
- `CVS.SCM.230.208.DSK` A number can be drawn as a bar against a maximum
- `ENG.VLT.230.207.COR` When a multi-value property is set back to one value, the stored extras remain and the row shows the first value with a count
- `ENG.VLT.240.202.COR` A type can declare a record list that one query reads across every object of that type

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 23 — Search, links, and Space chrome

**IDs:** 19

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Search that opens a block, deep links, sync detail, Space home, and wiki drag.

**Out of scope.** Sprint 5 owns the first search field and sync pill. This sprint adds the states and the sync-now action. Notices clear when any of the owner’s devices reads them.

**Sprint gate.** Deleting a Space requires the user to type its name. Each Space has one conversation, created with the Space.

**In scope.**

- `SHL.TOP.120.102.DSK` Search leads with title matches, then a snippet that opens the matching block or message
- `SHL.TOP.120.103.DSK` Search across every Space the owner can read, and narrow the results to one author
- `SHL.ENT.410.201.DSK` A link can open a Space, an object, a block, a file, or a member
- `SHL.TOP.140.102.DSK` Sync detail for a Space: unknown, offline, syncing, synced, or error, with counts for the relay, the local network, and direct peers
- `CVS.BLK.140.101.DSK` The open object shows its own sync state and the time it last synced
- `SHL.TOP.140.202.DSK` Sync the open Space now
- `SHL.TOP.160.101.DSK` Long-running work, including import and export, shows progress and can be cancelled
- `SHL.TOP.170.101.DSK` While the app is open, a new mention or reaction raises a notice, and the notice clears when any of the owner’s devices reads it
- `SHL.RAL.020.201.DSK` Edit the Space name, icon, and description
- `SHL.RAL.210.210.DSK` Choose the Space home: a widget board, the link graph, or one object
- `SHL.RAL.350.202.DSK` A new type appears as a sidebar widget that can be removed or hidden while the type remains, and a list widget shows a capped number of rows
- `SHL.RAL.350.203.DSK` Drag sidebar entries to reorder them
- `SHL.RAL.020.001.DSK` Create a folder in the wiki tree
- `SHL.ARL.260.301.DSK` Drag a wiki page to a new parent or a new position among its siblings
- `SHL.RAL.210.208.DSK` Open today’s journal page, creating that day’s page when it is missing
- `SHL.RAL.240.204.DSK` Restore or purge several bin items in one action
- `SHL.DOK.410.202.DSK` Delete a Space after the user types its name
- `ENG.VLT.250.204.COR` Each Space has one conversation, created with the Space, and that conversation stays for the life of the Space
- `CVS.SCM.410.203.DSK` A type can add a second document or a record list, and the editor shows each as its own surface

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 24 — Files, scopes, history, and import

**IDs:** 12

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Offline file attach, pin and cache, property scope, and a generic import.

**Out of scope.** Import is Markdown, HTML, plain text, CSV, or a folder of notes, with a failure report. No named Obsidian or Notion importer. Property scope is fixed at creation: Space, owner’s devices, or this device.

**Sprint gate.** A private read frontier stays off other members’ views. The owner’s edits start read. Agent writes on the owner’s behalf start unread.

**In scope.**

- `CVS.BLK.240.101.DSK` A file list for the open object
- `CVS.BLK.240.204.DSK` Attach a file by drag or paste while offline; each file shows stored, sending, or storage-limited, and a limited file can be retried
- `ENG.CAS.220.201.COR` Pin a file so its bytes stay on the device, or drop the local bytes once a backup exists, and reclaim cache that is safe to drop
- `ENG.CAS.220.101.COR` Serve a thumbnail or the full bytes, and honor a playback range so a scrub fetches the requested span
- `ENG.CAS.220.202.COR` A backup receipt marks a large file stored; until that receipt exists, another device can still fetch the bytes from a peer that holds them
- `SHL.BNT.310.105.DSK` A file-backup widget counts files that are stored, sending, or storage-limited
- `ENG.VLT.230.205.COR` A property’s scope is fixed when it is created: everyone in the Space, the owner’s devices, or this device only
- `ENG.VLT.230.206.COR` Values remain stored after a type change or after a collection is removed, and they show again when that schema returns
- `ENG.VLT.230.208.COR` A property can be left out of search
- `ENG.VLT.260.203.COR` Import Markdown, HTML, plain text, CSV, or a folder of notes, and keep a report of the rows that failed
- `ENG.VLT.260.404.COR` A private read frontier for the account, shared across the owner’s devices and kept off other members’ views; the owner’s own edits start read, and work an agent writes on the owner’s behalf starts unread
- `CVS.QRY.270.201.DSK` Export the link graph

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 25 — Account, devices, conversation, and agents

**IDs:** 26

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Recovery phrase, device list, conversation reads and replies, and agent schedules stored in the vault.

**Out of scope.** Two-person notes and incoming chats are UCAN grants, not guest keys or ECDH rooms. No read receipts beyond the unread divider already specified. Credentials stay on the host and out of the prompt and the effect trace.

**Sprint gate.** A removed device key stays removed. The device in use refuses to remove itself. Reading messages moves the unread mark only forward.

**In scope.**

- `SHL.SET.220.202.DSK` Show the recovery phrase for confirmation, and restore that vault on another device from the phrase
- `SHL.SET.220.203.DSK` Switch which vault account this machine opens
- `ENG.MBR.220.101.COR` A member card shows the name, a short identity, the description, and an avatar, so two people who share a name stay distinct
- `SHL.SET.240.101.DSK` A device list shows name, system, app version, and which device runs scheduled work; presence comes from the live connection
- `SHL.SET.240.201.DSK` Rename this device, or remove another device; a removed device key stays removed, and the device in use refuses to remove itself
- `SHL.SET.250.201.DSK` This device can advertise to other members of a Space, or stay quiet, while the owner’s other devices still sync
- `SHL.SET.260.101.DSK` A help panel for shortcuts and commands
- `ENG.SYN.220.401.COR` The owner’s devices find each other on the local network and over the direct path, including while the relay is unreachable
- `CVS.BLK.260.101.DSK` An unread divider and a jump to the first unread message, including a message that arrives between ones already read; reading moves only forward
- `CVS.BLK.260.202.DSK` Reactions on a message, with an unread reaction badge for the author of that message
- `CVS.BLK.260.203.DSK` Reply to a message, edit or delete your own message, and show an edited marker from the change itself
- `CVS.BLK.260.204.DSK` A mentions filter treats a reply as a mention, and can jump to the first unread mention
- `CVS.BLK.260.205.DSK` Attach a file or an object link to a message, and open the conversation’s files and links back at that message
- `CVS.BLK.260.102.DSK` Search inside one conversation, one Space, or every Space, jump to the message, and open a conversation from a few letters of its name
- `CVS.BLK.260.206.DSK` An action line in a conversation reads as something the author did
- `CVS.BLK.260.401.DSK` A Space notice level, with a per-conversation override of all, mentions, or mute; the choice stays on the owner’s devices
- `CVS.BLK.260.402.DSK` From a group conversation, send a note that only one other member can read, shown under the original message for those two; the two-person Space uses a UCAN grant
- `CVS.BLK.260.403.DSK` Words this device watches; another person’s message that contains one badges the conversation, and the list stays on this device
- `CVS.BLK.270.101.DSK` A meeting records when it happened, how long it ran, and who took part, and it opens three surfaces: notes, a separate summary, and a transcript of turns the writer can revise
- `SHL.SHR.230.201.DSK` An incoming two-person conversation can be accepted or declined, and a decline sticks; membership is a UCAN grant
- `AGT.CMD.210.204.DSK` Choose which of the owner’s devices runs scheduled agent work
- `AGT.CMD.210.205.DSK` Open an agent run’s effect trace and replay it
- `AGT.CMD.210.206.DSK` Background memory extracts facts, rolls them up, and lets them decay, then later conversations receive that memory
- `AGT.CMD.220.201.DSK` Schedules and event triggers are objects in the vault
- `AGT.CMD.220.202.DSK` Agent programs live in the vault, and editing one applies while the app stays open
- `AGT.PRF.110.405.DSK` Credentials stay on the host and are kept out of the prompt and the effect trace

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 26 — Writing

**IDs:** 18

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Word count, cross-block selection, collapse, synced blocks, and a blank template start.

**Out of scope.** Sprint 18 and 21 own the first block kinds and marks. This sprint adds selection, paste choices, and the table-of-contents rail. Unsafe web addresses warn before open.

**Sprint gate.** An inline query keeps the source name and rules in sync. Its views are a local copy.

**In scope.**

- `CVS.BLK.210.101.DSK` Word count for the open object
- `CVS.BLK.210.307.DSK` Drag blocks onto another object in the sidebar to move them there
- `CVS.BLK.210.308.DSK` Select, copy, cut, or quote text that spans blocks; pasted text stays text and keeps its line breaks
- `CVS.BLK.210.309.DSK` Block-select mode, separate from typing, so several blocks can be moved or styled together
- `CVS.BLK.210.319.DSK` Any block can be collapsed
- `CVS.BLK.210.320.DSK` Code blocks and inline code show the characters as typed, including markdown punctuation
- `CVS.BLK.170.102.DSK` Find on the page matches text inside collapsed toggles and opens those toggles
- `CVS.BLK.230.205.DSK` A callout or toggle can hold several nested blocks, including headings
- `CVS.BLK.230.206.DSK` Pasting a link offers mention, bookmark, or plain URL, plus paste as plain text; the last choice is remembered
- `CVS.BLK.230.207.DSK` A synced block is the same block shown in more than one object
- `CVS.BLK.230.208.DSK` Select several table cells to copy, clear, or color them; move between cells with the keyboard
- `CVS.BLK.230.209.DSK` A link card can show the description, the type, or a short content preview
- `CVS.BLK.230.101.DSK` Inline math also renders inside the table of contents and inside link titles
- `CVS.BLK.230.401.DSK` Opening a web address warns when the address looks unsafe
- `CVS.BLK.010.101.DSK` A table-of-contents rail beside the page, including jumps into collapsed sections
- `CVS.BLK.220.203.DSK` An inline query keeps the source name and rules in sync, while its views are a local copy
- `CVS.SCM.220.205.DSK` A template has its own label, separate from the name new objects inherit or leave blank
- `CVS.SCM.400.102.DSK` The template picker always offers a blank start that is not an editable template

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 27 — Media, canvas, and capture

**IDs:** 13

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Image and PDF tools, a freeform canvas, ink, a mind map, and quick capture.

**Out of scope.** Sprint 20 owns the first file and bookmark objects. This sprint adds caption, crop, annotate, and in-place links. Capture from the browser uses the system share sheet. It does not embed a remote gallery.

**Sprint gate.** A folder drop becomes a collection of file objects and keeps the folder shape. Android document-picker support is `SHL.ENT.050.202.AND` only.

**In scope.**

- `CVS.BLK.240.205.DSK` Image caption and crop, copy the image to the clipboard, and download the original bytes
- `CVS.BLK.240.206.DSK` Open a PDF in the app and annotate it
- `CVS.BLK.240.207.DSK` Link a file in place without copying it, or open it in another app and write the saved bytes back
- `CVS.BLK.240.208.DSK` Dropping a folder files it as a collection of file objects that keeps the folder shape
- `CVS.BLK.240.209.DSK` Insert a file that is already in the space instead of uploading a second copy
- `CVS.BLK.240.210.DSK` Before saving a bookmark, show the fetched preview; the user can keep or skip the article text; a clipped page creates a file object for an image only when asked
- `CVS.BLK.280.201.DSK` Freeform canvas object for boards and diagrams
- `CVS.BLK.280.202.DSK` Ink and handwriting on a page
- `CVS.QRY.300.101.DSK` Mind-map layout of a parent-and-child hierarchy
- `SHL.TOP.130.202.DSK` Quick-capture menu: pin types, choose the default type, and capture into the current object or a new one
- `SHL.TOP.160.201.DSK` Capture a page or a selection from the browser or the system share sheet
- `SHL.ENT.050.201.DSK` Mount the vault as a folder of objects on the desktop
- `SHL.ENT.050.202.AND` Expose the vault to the Android document picker, and attach a photo or video the user picks

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 28 — Views and the property library

**IDs:** 21

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** View copy, in-view search, calendar drag, graph controls, matrix, and property reuse.

**Out of scope.** Sprint 22 owns the filter builder and the first summaries. This sprint adds manual order, Current user, and spreadsheet export. One collection is the object’s primary face in search and in the graph.

**Sprint gate.** Confirming a manual order clears a conflicting sort. Empty values sort last.

**In scope.**

- `CVS.QRY.010.203.DSK` A new view starts as a copy of the current view's filters, sorts, and columns
- `CVS.QRY.110.206.DSK` Search inside the open view matches titles and body text
- `CVS.QRY.210.205.DSK` On a multi-value property, a batch edit can add or remove one value and leave the other values on each row as they are
- `CVS.QRY.220.204.DSK` Kanban cards can show the object cover
- `CVS.QRY.240.104.DSK` Play audio or video from a gallery card without opening the object
- `CVS.QRY.250.206.DSK` List rows show chosen properties beside or before the name, and those properties edit in place
- `CVS.QRY.260.202.DSK` Drag a card on the calendar to change its date property
- `CVS.QRY.260.203.DSK` Create an object on a chosen calendar day
- `CVS.QRY.270.202.DSK` Graph controls: filter by type, cluster, local neighborhood, property-only edges, drag-select, fit to the window, link or delete the selection, and draw an object with no links as unlinked
- `CVS.QRY.280.101.DSK` A filter can use Current user or This object
- `CVS.QRY.280.201.DSK` Manual order is stored on the view; empty values sort last; confirming a manual order clears a conflicting sort; with no sort, new rows use creation time
- `CVS.QRY.280.202.DSK` Dropping an object onto another view writes the properties that view filters on
- `CVS.QRY.290.101.DSK` Range timeline that spans more than one day
- `CVS.QRY.310.101.DSK` Matrix view that crosses two properties
- `CVS.QRY.320.201.DSK` Export the current view to a spreadsheet file
- `CVS.SCM.230.209.DSK` Select options can be reordered, renamed, and deleted; the saved order is what views use, a rename sticks, and a deleted option leaves the menus
- `CVS.SCM.260.201.DSK` A property can be limited to one collection instead of the whole space
- `CVS.SCM.260.202.DSK` Reuse a property, template, or view definition in another space the same owner already belongs to
- `CVS.SCM.260.203.DSK` One collection is the object's primary face in search and in the graph
- `CVS.BLK.150.201.DSK` Link two objects from the menu or the graph without inserting a block
- `SHL.TOP.120.201.DSK` Save the current search as a new or existing collection

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 29 — Navigation, session, and chat

**IDs:** 20

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Restore the session, object tabs, a browser shell, and chat pins.

**Out of scope.** Sprint 2 owns the first mobile bottom bar. This sprint adds tablet layout and the browser shell. The sandbox space from first launch stays separate from spaces the user creates. Object discussion stays apart from the Space conversation.

**Sprint gate.** Tabs, scroll, and the last space return on relaunch. Recently opened stays on this device.

**In scope.**

- `SHL.ENT.010.004.WEB` Browser shell for the same vault
- `SHL.ENT.040.201.DSK` After relaunch, restore the last space, open objects, scroll position, and an optional home that opens the last object
- `SHL.ENT.040.202.DSK` Object tabs: open, pin, reorder, middle-click, and drag a tab out into a new window; tabs return on relaunch
- `SHL.ENT.040.203.DSK` Show two objects side by side
- `SHL.ENT.060.001.MOB` Tablet layout and landscape, including sidebar widgets
- `SHL.DOK.210.202.DSK` Pin spaces to the top of the channel rail and switch the first nine with a shortcut
- `SHL.DOK.240.101.DSK` Notification inbox, a dock badge, and alerts while the window is in the background
- `SHL.DOK.250.101.DSK` Vault contact book of profiles reachable across spaces
- `SHL.DOK.410.203.DSK` First launch opens a sandbox space that stays separate from spaces the user creates
- `SHL.RAL.210.102.DSK` The user can show empty sections, including the bin and types that have no objects yet
- `SHL.RAL.210.008.DSK` Per-member favorites that other members do not see, kept apart from shared pins
- `SHL.RAL.240.101.DSK` A cleanup list beside the bin suggests objects to review; dismissing a suggestion leaves the object in place
- `SHL.RAL.350.204.DSK` Turn the open object, or a drop onto the sidebar, into a widget
- `SHL.RAL.350.205.DSK` A widget can use a calendar, board, or gallery layout
- `SHL.RAL.350.206.DSK` A tree widget can hide icons
- `CVS.QRY.210.101.DSK` All-objects browser in the main canvas, with unlinked objects called out <!-- was CVS.QRY.210.101.DSK; #449, CNTRL-F-138 -->
- `SHL.RAL.210.006.DSK` Recently opened stays on this device; recently edited can include the whole space or only the current member
- `SHL.RAL.020.101.DSK` Optional three-pane layout that keeps a tree visible while editing
- `CVS.BLK.260.207.DSK` Pin a chat message, forward it, write a code block in the composer, and download one attachment or all of them
- `CVS.BLK.290.201.DSK` Discussion on an object, with replies, reactions, and attachments, kept apart from the space conversation

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 30 — Settings and search

**IDs:** 15

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Editor font, date format, vault folder, PIN, shortcuts, contrast, language, and fuller search.

**Out of scope.** Sprint 2 owns appearance, rail collapse, identity display, and vault wipe. This sprint adds the rest of settings. The PIN lives in the OS key store. System shortcuts stay fixed.

**Sprint gate.** A local key can do the same object, view, chat, and widget actions the shell can in the spaces it is granted, and no others.

**In scope.**

- `SHL.SET.210.203.DSK` Editor font, text size, and justification
- `SHL.SET.210.204.DSK` A switch that leaves typed characters as typed, with symbol substitution off
- `SHL.SET.210.205.DSK` Optional auto-hide of the sidebar when the pointer leaves it
- `SHL.SET.210.206.DSK` Date format, and which weekday starts the week
- `SHL.SET.220.204.DSK` Edit the display name and picture in settings; the profile object updates with them
- `SHL.SET.240.102.DSK` Storage used per space, with a warning as the budget fills
- `SHL.SET.240.202.DSK` Choose the folder where the vault is stored, including after the vault already exists
- `SHL.SET.240.203.DSK` Local-only switch asks for confirmation and explains that other devices meet on the local network
- `SHL.SET.250.202.DSK` Numeric app PIN kept in the OS key store and required again after reboot
- `SHL.SET.270.201.DSK` In-app notice that a new version is available, including a download before the vault is unlocked
- `SHL.SET.800.301.DSK` Custom shortcuts, with a prompt when two actions claim the same keys; system shortcuts stay fixed
- `SHL.SET.500.801.DSK` Reduce motion, follow the OS text scale, and a higher-contrast option
- `SHL.SET.800.801.DSK` Interface language, including right-to-left layout
- `SHL.TOP.120.105.DSK` Search matches a partial word and non-Latin text in the body, in properties, in tags, and inside collapsed toggles; results can be filtered by type or property, and search can open a settings screen
- `SHL.SET.230.202.DSK` A local key can perform the same object, view, chat, and widget actions the shell can in the spaces it is granted

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 31 — Sharing expressed as UCAN

**IDs:** 2

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Hand a Space root capability to another member, and remove a member without leaving the Space open to them.

**Out of scope.** Only these two IDs. ACL, invite links, guest keys, and read receipts are out of scope. Sprint 7 owns the share tables. Sprint 20 and 25 own the member list and member cards.

**Sprint gate.** Removal offers an export of that Space, then drops access even if the Space was open.

**In scope.**

- `ENG.MBR.220.202.COR` The holder of a space root capability can hand that root to another member
- `ENG.MBR.230.202.COR` Removing a member offers an export of that space, then drops their access even if the space was open

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 32 — Dates, files, and backup

**IDs:** 14

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Real zero, a portable reading-order document, reminders, recurrence, and local backup.

**Out of scope.** The server never reads a recurrence rule or a reminder body. A reminder wake ping is an empty signal. The device decrypts and decides. Local-only mode syncs only with peers on the local network.

**Sprint gate.** An invalid multi-operation edit leaves the object unchanged. A date keeps the calendar day the user picked across time zones.

**In scope.**

- `ENG.VLT.230.209.COR` A number property stores zero as a real value and shows it when the cell is not focused
- `ENG.VLT.260.204.COR` One portable reading-order document, with markdown marks, property names, tables, and view definitions, shared by export, import, and the local API
- `ENG.VLT.260.205.COR` An edit can target an outline, one block, or several operations at once; an invalid operation leaves the object unchanged
- `ENG.VLT.270.101.COR` A mention of today or tomorrow opens that journal day, and a week page lists what points at that week
- `ENG.VLT.270.201.COR` A reminder is data on the object; each device evaluates it after decrypting, and a snooze made offline wins when peers meet
- `ENG.VLT.270.202.COR` A recurring rule creates the next object on the device when its time arrives, and the server never reads the rule
- `ENG.VLT.270.203.COR` A date keeps the calendar day the user picked across time zones and daylight-saving changes, including dates imported without a time
- `ENG.VLT.280.201.COR` Scheduled local backup of a space, kept apart from sync, that the user can restore
- `ENG.VLT.280.202.COR` Copy or move objects into another space, keeping links that point inside the selection, and offer that import while the new space is created
- `ENG.VLT.290.201.COR` Deleting a type or a parent can move dependents to the bin when the user asks; otherwise those objects stay
- `ENG.SYN.210.403.COR` Local-only mode syncs only with peers on the local network
- `ENG.SYN.220.201.COR` File fetch policy: manual, a size cap for automatic download, or unlimited
- `ENG.CAS.210.202.COR` Purging a file frees its bytes and lowers the storage total
- `ENG.SRV.020.202.SVR` A reminder wake ping is an empty signal; the device decrypts the reminder and decides whether to notify

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Sprint 33 — Optional on-device assistant

**IDs:** 2

**Batch:** next unused batch after `b16`. Do not reuse `b1`–`b16`.

**Goal.** Keep every AI surface hidden until the user turns AI on, then allow create and bulk edit in spaces the user invites.

**Out of scope.** Only these two IDs. Sprint 10 owns the drawer, routing, and model manager. Do not show Central agent, the drawer, or agent chrome until `AGT.CMD.210.207.DSK` is on. The user chooses a local model or a remote one.

**Sprint gate.** Hidden means absent from the shell, not a disabled button. Bulk edits go through the vault write API and show up in the effect trace.

**In scope.**

- `AGT.CMD.210.207.DSK` Every AI surface stays hidden until the user turns AI on
- `AGT.PRF.210.503.DSK` In spaces the user invites it to, the assistant can create objects and apply bulk property edits; the user chooses a local model or a remote one

**Done when.** The shared done-when list above, plus this sprint’s gate.

## Documented shell controls (CNTRL-T-006)

**IDs:** 14 (already on shipping controls; not a new sprint)

Owner-approved on 2026-12-03 and 2026-12-04. Moved from `docs/taxonomy/dewey-proposed.md` into the code tree. Status stays 📋 until a passing Rust test plus review.

**In scope.**

- `SHL.DOK.130.201.DSK` Open settings (gear) in the channel sidebar
- `SHL.RAL.210.206.DSK` New object of the type selected in Object Types
- `SHL.RAL.210.207.DSK` Shared data sidebar link to the Shared Data ledger
- `SHL.TOP.020.001.DSK` Status bar strip along the bottom of the canvas
- `SHL.TOP.140.402.DSK` Vault privacy in the status bar
- `SHL.TOP.150.101.DSK` Agent activity in the status bar
- `SHL.TOP.180.101.DSK` Object stats in the status bar
- `SHL.SET.270.101.DSK` Running build version in the status bar; a click opens Settings › Updates
- `CVS.SCM.010.001.DSK` Schema & types panel frame and the Types button that opens it
- `CVS.SCM.010.002.DSK` Templates and property library overlay frame and its close button
- `CVS.BLK.010.002.DSK` Editor tools surface frame (reserved; Sprint 21 surface removed on staging)
- `CVS.BLK.110.401.DSK` Object-level Private / Shared visibility toggle
- `CVS.BLK.120.102.DSK` Featured properties row under the title
- `CVS.BLK.210.201.DSK` To-do block checkbox marks the block done or not done

## Later — Wasm Playwright smoke (deferred)

**Goal.** Browser smoke for the WebAssembly shell only.

**Out of scope.** Playwright is not a gate for native Slint or desktop promotion.

**Done when.** An optional Wasm CI job exists. Native promotion stays a passing Rust test plus Joshua’s review.

## Checklist

1. Put `accessible-label` on the Slint control, or name the crate test with the Dewey ID.
2. Write the Rust test.
3. Implement until that test is green.
4. Merge latest `origin/staging` and run `cargo test --workspace` plus the integrated shell tests.
5. Open the pull request against `staging`.
6. Leave [`docs/roadmap.md`](roadmap.md) and [`docs/features.md`](features.md) unchanged.
