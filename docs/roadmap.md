# Central product roadmap

> **Source of unfinished work.** Every ID in this file is **planned**. None are marked done.
> The locked Dewey draft’s 143 IDs are all listed below, together with the harvested rows. Codes: [`docs/taxonomy/dewey.md`](taxonomy/dewey.md) (LOCKED).
> Built-in types and properties (required, default, pack): [`docs/types-and-properties/`](types-and-properties/types.md) is the source of truth; its Alpha rows are listed under *Alpha release: built-in types and properties*.
> Promoted inventory: [`docs/features.md`](features.md). That list stays empty until a Rust-native test passes and Joshua reviews the change.

## Promotion rule

A Dewey ID moves from **this roadmap** to **`docs/features.md`** only after both of these:

1. A dedicated **Rust-native** test for that ID **passes** (`cargo test` — Slint `ElementHandle` by `accessible-label` and/or a crate unit or integration test), and
2. Joshua has reviewed the change.

Until then the ID stays planned here. Partial scaffolds do **not** count as done.
Prior audit notes in the Dewey draft are **unverified** — use them as sprint hints only.
Playwright is deferred (Wasm-only, later sprint) and does **not** promote native IDs.
Dewey IDs are **not** semver’d; the shared UI kit is (`docs/versioning/versioning.md`, kit **`0.1.0`**). Optional `kit_components` slugs may be added per row later — no backfill now.

See also [`docs/testing/workspace-qa.md`](testing/workspace-qa.md), [`docs/testing/test-tags.md`](testing/test-tags.md), and [`docs/sprint-plan.md`](sprint-plan.md).

## IDs by layer / module

### SHL — Shell Frame & Persistent Rails (Zones 1–3 and 5)

#### `SHL.ENT`

- [ ] `SHL.ENT.010.001.DSK` Base 4-zone Slint window frame & splitter geometry <!-- tests: shl_ent_010_001_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.ENT.010.002.DSK` Central surface & color tokens (`design-tokens.slint`) <!-- tests: shl_ent_010_002_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.ENT.010.003.DSK` Typography & icon font loader <!-- tests: shl_ent_010_003_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.ENT.020.001.MOB` Screen_09 adaptive mobile bottom navigation bar <!-- tests: shl_ent_020_001_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.ENT.030.001.WIN` Windows 11 native `.exe` build without WebView2 <!-- tests: shl_ent_030_001_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.ENT.030.002.WIN` Windows app folders: vault, config, state, cache and crash reports <!-- tests: shl_ent_030_002_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.ENT.096.201.LNX` Optional Omarchy theme following maps the current theme into Central tokens and can be turned off <!-- sprint 58; tests: shl_ent_096_201_*; not promoted pending Joshua review -->
- [ ] `SHL.ENT.096.202.LNX` An update notice tells the user a newer package exists without writing files into the vault <!-- sprint 58; tests: shl_ent_096_202_*; not promoted pending Joshua review -->
- [ ] `SHL.ENT.096.101.LNX` No shortcut binding uses the Super key <!-- sprint 58; tests: shl_ent_096_101_*; not promoted pending Joshua review -->
- [ ] `SHL.ENT.097.201.LNX` The root shell type and window title are Central with no Windows product naming <!-- sprint 59; tests: shl_ent_097_201_*; not promoted pending Joshua review -->
- [ ] `SHL.ENT.097.202.LNX` The parity acceptance document lists the Omarchy smoke path and is linked from install-omarchy.md <!-- sprint 59; tests: shl_ent_097_202_*; not promoted pending Joshua review -->

#### `SHL.DOK`

- [ ] `SHL.DOK.010.001.DSK` Dock surface, subtle right border & top-left toggle (200 → 64 → 0px) <!-- prior evidence unverified (✅): `shell.slint` ZONE 1 -->
- [ ] `SHL.DOK.110.201.DSK` Global Pin 1: Home Dashboard button
- [ ] `SHL.DOK.120.201.DSK` Global Pin 2: Agents Central button
- [ ] `SHL.DOK.210.101.DSK` Local Spaces list bound to `VecModel<UiSpace>` <!-- prior evidence unverified (✅): `main.rs` bind spaces -->
- [ ] `SHL.DOK.210.201.DSK` `select_space(space_id)` switching active vault partition <!-- prior evidence unverified (✅): `UiIntent::SwitchSpace` -->
- [ ] `SHL.DOK.220.101.DSK` Joined Public Community Hubs list (generic third-party)
- [ ] `SHL.DOK.410.201.DSK` + New Space creation modal & UCAN root initialization <!-- prior evidence unverified (✅): `UiIntent::CreateSpace` -->

#### `SHL.RAL (was SPC)`

- [ ] `SHL.RAL.020.001.DSK` Left side rail container, active Space title header & top-left show/hide toggle (200 ↔ 0px) <!-- prior evidence unverified (✅): n/a -->
- [ ] `SHL.RAL.210.009.DSK` Space Pin 1: Space Overview Dashboard button
- [ ] `SHL.RAL.420.001.DSK` Create menu searches types and applies the default template when one is set <!-- sprint 51; not promoted pending Joshua review -->
- [ ] `SHL.RAL.210.102.DSK` The types section hides empty types until the user shows them <!-- sprint 51; not promoted pending Joshua review -->
- [ ] `SHL.RAL.410.201.DSK` Deleting a space asks for confirmation and removes it from the account space list <!-- sprint 51; not promoted pending Joshua review -->
- [ ] `SHL.RAL.210.001.DSK` Space Agents section listing `system/agent` objects
- [ ] `SHL.RAL.210.203.DSK` Click Space Agent → open Agent Chat (`AGT.PRF`)
- [ ] `SHL.RAL.210.204.DSK` + New Agent button in Space Agents section
- [ ] `SHL.RAL.210.002.DSK` Object Types / Sets tree with live SQLite counts <!-- prior evidence unverified (✅): n/a -->
- [ ] `SHL.RAL.210.205.DSK` Click Object Type → route Zone 4 to Query View <!-- prior evidence unverified (✅): n/a -->
- [ ] `SHL.RAL.430.002.DSK` + New Type popover / custom type creation <!-- prior evidence unverified (✅): `UiIntent::CreateCustomType` -->
- [ ] `SHL.RAL.210.206.DSK` Sidebar New object offers Task and opens the new task <!-- tests: shl_ral_210_206_*; not promoted pending Joshua review -->
- [ ] `SHL.RAL.210.003.DSK` Favorites list
- [ ] `SHL.RAL.210.004.DSK` Saved Views nav links
- [ ] `SHL.RAL.210.005.DSK` Installed Tool shortcut links
- [ ] `SHL.RAL.240.001.DSK` Trash / Bin soft-delete list
- [ ] `SHL.RAL.240.202.DSK` Restore from Bin
- [ ] `SHL.RAL.240.203.DSK` Permanent purge from Bin
- [ ] `SHL.RAL.240.204.DSK` Bin supports select-all, bulk restore and bulk permanent delete <!-- sprint 51; not promoted pending Joshua review -->
- [ ] `SHL.RAL.350.204.DSK` A bento is created from the open object or from a drop onto the sidebar <!-- sprint 51; not promoted pending Joshua review -->
- [ ] `SHL.RAL.350.201.DSK` Bentos support link, tree, list, compact list and type-default view <!-- sprint 51; not promoted pending Joshua review -->

#### `SHL.TOP`

- [ ] `SHL.TOP.010.001.DSK` Sticky horizontal topbar layout <!-- tests: shl_top_010_001_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.TOP.110.101.DSK` Breadcrumb trail display <!-- tests: shl_top_110_101_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.TOP.110.102.DSK` Back / forward navigation stack <!-- tests: shl_top_110_102_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.TOP.120.101.DSK` Global command & i8 semantic vector search bar <!-- tests: shl_top_120_101_* in apps/central-shell; not promoted pending Joshua review -->
- [ ] `SHL.TOP.120.301.DSK` The search palette is opened with Ctrl+K and does not use the Super key <!-- sprint 54; tests: shl_top_120_301_*; not promoted pending Joshua review -->
- [ ] `SHL.TOP.120.302.DSK` Choosing a body hit opens the object at the matching block <!-- sprint 54; tests: shl_top_120_302_*; not promoted pending Joshua review -->
- [ ] `SHL.TOP.130.201.DSK` Primary + New Object button <!-- tests: shl_top_130_201_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.TOP.140.101.DSK` Iroh P2P sync status pill <!-- tests: shl_top_140_101_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.TOP.140.301.DSK` The sync pill reflects live transport status for the current space <!-- sprint 54; tests: shl_top_140_301_*; not promoted pending Joshua review -->
- [ ] `SHL.TOP.140.401.DSK` Share Object UCAN context trigger <!-- tests: shl_top_140_401_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.TOP.150.201.DSK` [🤖 Ask Central Agent] Co-Pilot Drawer toggle (Cmd+J) <!-- tests: shl_top_150_201_* in apps/central-shell/tests; not promoted pending Joshua review -->

#### `SHL.RAL (was CRL)`

- [ ] `SHL.RAL.040.001.DSK` Zone 5 right sidebar frame beside the object page: 320px, one panel at a time (properties, edit type or version history) <!-- #200; tests: shl_ral_040_001_*; not promoted pending Joshua review -->
- [ ] `SHL.RAL.040.301.DSK` Properties button (Material Symbol `info`) and Ctrl+Shift+R open and close the right sidebar <!-- #200; tests: shl_ral_040_301_*; not promoted pending Joshua review -->
- [ ] `SHL.RAL.270.001.DSK` Properties sidebar: the object's properties with their values in the type's order (Header, then Properties panel; Hidden never shows), with an Edit type button; replaces the old object-page properties panel <!-- #201; tests: shl_ral_270_001_*; not promoted pending Joshua review -->
- [ ] `SHL.RAL.270.401.DSK` Shared with row in the properties sidebar <!-- tests: shl_ral_270_401_* in apps/central-shell/tests; issue #218 -->
- [ ] `SHL.RAL.440.401.DSK` Who can see this popover on an object <!-- tests: shl_ral_440_401_* in apps/central-shell/tests; issue #218 -->
- [ ] `SHL.RAL.270.002.DSK` Local section: properties added to this object only, collapsed by default with a hint; Add to type moves one into the type's Properties panel <!-- #202; tests: shl_ral_270_002_*; not promoted pending Joshua review -->
- [ ] `SHL.RAL.250.001.DSK` Editing type sidebar: Cancel and Save, type name and plural, Layout, Templates and Properties (replaces `CVS.SCM.410.101`, retired) <!-- #203; tests: shl_ral_250_001_*; not promoted pending Joshua review -->
- [ ] `SHL.RAL.330.101.DSK` Templates panel: the type's templates as cards with the start of each body; the default is outlined; a click opens one beside the sidebar <!-- #205; tests: shl_ral_330_101_*; not promoted pending Joshua review -->
- [ ] `SHL.RAL.330.201.DSK` Templates panel plus adds a template for the type <!-- #205; tests: shl_ral_330_201_*; not promoted pending Joshua review -->
- [ ] `SHL.RAL.330.202.DSK` Set the type's default template from the Templates panel; applies on Save (replaces `CVS.SCM.410.202`, retired) <!-- #205; tests: shl_ral_330_202_*; not promoted pending Joshua review -->

#### `SHL.ONB`

- [ ] `SHL.ONB.010.201.DSK` First launch offers create or restore; create shows a new 12-word phrase once before entering the vault <!-- tests: shl_onb_010_201_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.ONB.010.202.DSK` Restore accepts a valid BIP-39 phrase and opens the same account on this device <!-- tests: shl_onb_010_202_* in apps/central-shell/tests; not promoted pending Joshua review -->

#### `SHL.IO`

- [ ] `SHL.IO.010.201.DSK` Import dialog reports created, skipped and failed paths <!-- tests: shl_io_010_201_* in apps/central-shell/tests; sprint 55; not promoted pending Joshua review -->
- [ ] `SHL.IO.010.202.DSK` Export dialog chooses object, view or space scope and Markdown or bundle format <!-- tests: shl_io_010_202_* in apps/central-shell/tests; sprint 55; not promoted pending Joshua review -->

#### `SHL.SET`

- [ ] `SHL.SET.210.201.DSK` Appearance / accent theme preferences <!-- tests: shl_set_210_201_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.SET.210.202.DSK` Rail collapse preferences <!-- tests: shl_set_210_202_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.SET.210.301.DSK` Appearance settings include the Omarchy theme-follow toggle <!-- sprint 58; tests: shl_set_210_301_*; not promoted pending Joshua review -->
- [ ] `SHL.SET.220.101.DSK` Ed25519 identity / profile display <!-- tests: shl_set_220_101_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.SET.220.201.DSK` Reset / Wipe Local Vault button <!-- tests: shl_set_220_201_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.SET.250.301.DSK` Settings can reveal and copy the recovery phrase from the secret store <!-- tests: shl_set_250_301_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.SET.250.302.DSK` Device list shows every certified device; revoke removes it from the account space <!-- tests: shl_set_250_302_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.SET.250.303.DSK` PIN lock and unlock work on the user vault; the PIN is never written in plain text <!-- tests: shl_set_250_303_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.SET.250.305.DSK` Password lock and unlock work on the user vault (8 characters or more); the password is never written in plain text <!-- tests: shl_set_250_305_* and shl_set_410_002_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.SET.250.304.DSK` Auto-lock returns to the lock screen after the configured idle time <!-- tests: shl_set_250_304_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.SET.260.201.DSK` Network mode switches among default, self-hosted (import config) and local-only <!-- tests: shl_set_260_201_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.SET.260.202.DSK` Local-only mode asks for confirmation and then refuses non-local dials <!-- tests: shl_set_260_202_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `SHL.SET.230.301.DSK` Settings lists keys, creates one through pairing, and revokes one <!-- sprint 56; tests: shl_set_230_301_* in apps/central-shell/tests; not promoted pending Joshua review -->

### CVS — Core Workspace Canvas (Zone 4 modes)

#### `SHL.BNT`

- [ ] `SHL.BNT.010.002.DSK` Responsive bento-grid dashboard canvas & bento slot router <!-- tests: shl_bnt_010_002_* in apps/central-shell; not promoted pending Joshua review -->
- [ ] `SHL.BNT.110.203.DSK` + Add Bento toolbar <!-- tests: shl_bnt_110_203_* in apps/central-shell; not promoted pending Joshua review -->
- [ ] `SHL.BNT.110.202.DSK` Customize Dashboard Layout <!-- tests: shl_bnt_110_202_* in apps/central-shell; not promoted pending Joshua review -->
- [ ] `SHL.BNT.240.101.DSK` Home view <!-- tests: shl_bnt_240_101_* in apps/central-shell; not promoted pending Joshua review -->
- [ ] `SHL.BNT.240.102.DSK` Space Overview Dashboard view <!-- tests: shl_bnt_240_102_* in apps/central-shell; not promoted pending Joshua review -->
- [ ] `SHL.BNT.310.101.DSK` Built-in Bento: QuickCaptureCard <!-- tests: shl_bnt_310_101_* in apps/central-shell; not promoted pending Joshua review -->
- [ ] `SHL.BNT.310.102.DSK` Built-in Bento: TodayScheduleCard <!-- tests: shl_bnt_310_102_* in apps/central-shell; not promoted pending Joshua review -->
- [ ] `SHL.BNT.310.103.DSK` Built-in Bento: PinnedObjectsCard <!-- tests: shl_bnt_310_103_* in apps/central-shell; not promoted pending Joshua review -->
- [ ] `SHL.BNT.310.104.DSK` Built-in Bento: StorageHealthCard <!-- tests: shl_bnt_310_104_* in apps/central-shell; not promoted pending Joshua review -->

#### `CVS.BLK`

- [ ] `CVS.BLK.010.001.DSK` Zone 4 Object Editor scroll container <!-- tests: cvs_blk_010_001_object_editor_scroll_container in apps/central-shell/tests/cvs_blk_010_001_object_editor_scroll_container.rs; not promoted pending Joshua review -->
- [ ] `CVS.BLK.110.201.DSK` Editable object title <!-- tests: cvs_blk_110_201_editable_object_title in apps/central-shell/tests/cvs_blk_110_201_editable_object_title.rs; not promoted pending Joshua review -->
- [ ] `CVS.BLK.110.202.DSK` Object icon picker <!-- tests: cvs_blk_110_202_object_icon_picker in apps/central-shell/tests/cvs_blk_110_202_object_icon_picker.rs; not promoted pending Joshua review -->
- [ ] `CVS.BLK.110.203.DSK` Clickable Type badge mutation <!-- tests: cvs_blk_110_203_type_badge_mutation in apps/central-shell/tests/cvs_blk_110_203_type_badge_mutation.rs; not promoted pending Joshua review -->
- [ ] `CVS.BLK.110.301.DSK` Description in the object header writes the description property on the user vault <!-- sprint 57; not promoted pending Joshua review -->
- [ ] `CVS.BLK.110.302.DSK` Cover focal point and full-width are stored on the object and survive reopen <!-- sprint 57; not promoted pending Joshua review -->
- [ ] `CVS.BLK.400.301.DSK` A locked template cannot be edited until unlocked <!-- sprint 57; not promoted pending Joshua review -->
- [ ] `CVS.BLK.400.302.DSK` Switching template is refused after the first user edit on the object <!-- sprint 57; not promoted pending Joshua review -->
- [ ] `CVS.BLK.120.101.DSK` Dynamic properties header <!-- tests: cvs_blk_120_101_properties_header in apps/central-shell/tests/suite/cvs_blk_120_101_properties_header.rs; not promoted pending Joshua review -->
- [ ] `CVS.BLK.120.301.DSK` Hover tips on Up and Across header chips (#198) <!-- ui/cvs-blk.slint -->
- [ ] `CVS.BLK.120.201.DSK` Inline property value editing <!-- tests: cvs_blk_120_201_inline_property_value in apps/central-shell/tests/cvs_blk_120_201_inline_property_value.rs; not promoted pending Joshua review -->
- [ ] `CVS.BLK.120.202.DSK` + Add Property schema popover <!-- tests: cvs_blk_120_202_add_property_popover in apps/central-shell/tests/cvs_blk_120_202_add_property_popover.rs; not promoted pending Joshua review -->
- [ ] `CVS.BLK.120.401.DSK` Per-property privacy lock toggle <!-- tests: cvs_blk_120_401_property_privacy_lock in apps/central-shell/tests/cvs_blk_120_401_property_privacy_lock.rs; not promoted pending Joshua review -->
- [ ] `CVS.BLK.210.301.DSK` Enter key → split / insert block <!-- tests: cvs_blk_210_301_enter_splits_or_inserts_block in apps/central-shell/tests/cvs_blk_210_301_enter_splits_or_inserts_block.rs and crates/editor-block/tests/cvs_blk.rs; not promoted pending Joshua review -->
- [ ] `CVS.BLK.210.302.DSK` Backspace at offset 0 → merge into previous block <!-- tests: cvs_blk_210_302_backspace_merges_previous_block in apps/central-shell/tests/cvs_blk_210_302_backspace_merges_previous_block.rs, cvs_blk_210_302_backspace_merges_into_previous in crates/editor-block/tests/cvs_blk.rs, cvs_blk_210_302_merge_editor_block_intent in crates/ui-bridge; not promoted pending Joshua review -->
- [ ] `CVS.BLK.210.303.DSK` `/slash` command kind conversion (`/h1`, `/todo`, `/code`, `/embed`) <!-- tests: cvs_blk_210_303_slash_kind_conversion in crates/editor-block/tests/cvs_blk.rs; not promoted pending Joshua review -->
- [ ] `CVS.BLK.210.304.DSK` Block reorder up / down <!-- tests: cvs_blk_210_304_reorder_block_down in apps/central-shell/tests/cvs_blk_210_304_reorder_block_down.rs and cvs_blk_210_304_reorder_up_and_down in crates/editor-block/tests/cvs_blk.rs; not promoted pending Joshua review -->
- [ ] `CVS.BLK.210.305.DSK` Delete empty / selected block <!-- tests: cvs_blk_210_305_delete_selected_block in apps/central-shell/tests/cvs_blk_210_305_delete_selected_block.rs and cvs_blk_210_305_delete_empty_or_selected_block in crates/editor-block/tests/cvs_blk.rs; not promoted pending Joshua review -->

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
- [ ] `CVS.QRY.220.301.DSK` Kanban column menu: hide a group, colour a group, and restore hidden groups <!-- sprint 47; not promoted pending Joshua review -->
- [ ] `CVS.QRY.230.201.DSK` TimelineView 24-hour schedule grid <!-- prior evidence unverified (✅): n/a -->
- [ ] `CVS.QRY.240.101.DSK` GalleryView visual card grid UI <!-- prior evidence unverified (🧪): gallery tab in `shell.slint` -->
- [ ] `CVS.QRY.240.201.DSK` **Prerequisite:** add `ViewLayout::Gallery` to `db-core` + indexer/migration <!-- prior evidence unverified (📋): **strict gate before Gallery → ✅**; no code in this PR -->
- [ ] `CVS.QRY.240.102.DSK` Gallery CAS thumbnail binding (<20KB) <!-- prior evidence unverified (📋): depends on `.240.201` -->
- [ ] `CVS.QRY.240.301.DSK` Gallery cards honour size, cover property, fit or fill, and icon visibility <!-- sprint 47; not promoted pending Joshua review -->
- [ ] `CVS.QRY.250.301.DSK` List view switches between compact and regular row styles <!-- sprint 47; not promoted pending Joshua review -->
- [ ] `CVS.QRY.260.301.DSK` Calendar opens a day list built from the date object <!-- sprint 47; not promoted pending Joshua review -->
- [ ] `CVS.QRY.280.301.DSK` Dropping an object onto a view writes the properties that view filters on <!-- sprint 47; not promoted pending Joshua review -->
- [ ] `CVS.QRY.420.001.DSK` RadialClockPicker analog dial <!-- prior evidence unverified (🧪): hour/duration quick controls only; not full analog component -->

#### `CVS.SHR`

- [ ] `SHL.SHR.210.101.DSK` Privacy & sharing Table view: one row per object and grantee, search, On/Off/All, sort, paging <!-- tests: shl_shr_210_101_* in apps/central-shell/tests; issue #218 -->
- [ ] `SHL.SHR.210.102.DSK` Privacy & sharing Shared with you: objects other Spaces shared in <!-- tests: shl_shr_210_102_* in apps/central-shell/tests; issue #218 -->
- [ ] `SHL.SHR.210.103.DSK` Privacy & sharing Table Group by Space <!-- tests: shl_shr_210_103_* in apps/central-shell/tests; issue #218 -->
- [ ] `SHL.SHR.210.401.DSK` Privacy & sharing per-row switch: one object off at once, with Undo <!-- tests: shl_shr_210_401_* in apps/central-shell/tests; issue #218 -->
- [ ] `SHL.SHR.110.101.DSK` Privacy & sharing chip row: a count per kind of grantee; a chip filters the page <!-- tests: shl_shr_110_101_* in apps/central-shell/tests; issue #218 -->
- [ ] `SHL.SHR.110.102.DSK` Privacy & sharing grantee cards: tier, reach, private-properties rule and a switch per grantee <!-- tests: shl_shr_110_102_* in apps/central-shell/tests; issue #218 -->
- [ ] `SHL.SHR.250.101.DSK` Privacy & sharing grantee detail opens and closes <!-- tests: shl_shr_250_101_* in apps/central-shell/tests; issue #218 -->
- [ ] `SHL.SHR.250.401.DSK` Privacy & sharing detail switches: private properties, one per grant, Turn off everything <!-- tests: shl_shr_250_401_* in apps/central-shell/tests; issue #218 -->
- [ ] `SHL.SHR.270.101.DSK` Privacy & sharing Activity lists the access audit trail, newest first <!-- tests: shl_shr_270_101_* in apps/central-shell/tests; issue #218 -->
- [ ] `SHL.SHR.420.401.DSK` Privacy & sharing asks before a big switch-off; Cancel changes nothing <!-- tests: shl_shr_420_401_* in apps/central-shell/tests; issue #218 -->
- [ ] `SHL.SHR.910.101.DSK` Privacy & sharing empty state: Only you can see your objects. <!-- tests: shl_shr_910_101_* in apps/central-shell/tests; issue #218 -->

#### `SHL.RAL (was PNL)`

- [ ] `SHL.SET.420.001.DSK` Plugin setup modal: a plugin's setup panel in a centred modal with step header; opens from Ctrl+K <!-- tests: shl_set_420_001_* in apps/central-shell/tests; issue #263 -->
- [ ] `SHL.SET.420.201.DSK` Setup modal footer: Back, Next, Cancel, Done; typed text sent before Next <!-- tests: shl_set_420_201_* in apps/central-shell/tests; issue #263 -->

#### `CVS.SCM`

- [ ] `CVS.SCM.210.201.DSK` Custom ObjectType creation <!-- tests: cvs_scm_210_201_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `CVS.SCM.210.202.DSK` Property schema designer / type inspector <!-- tests: cvs_scm_210_202_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `CVS.SCM.220.201.DSK` Reusable Template (`system/template`) block-tree editor <!-- tests: cvs_scm_220_201_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `CVS.SCM.220.202.DSK` Apply template to new object <!-- tests: cvs_scm_220_202_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `CVS.SCM.220.301.DSK` A view can set a default template and whether the name is pre-filled or left empty <!-- sprint 57; not promoted pending Joshua review -->

### AGT — Central agent & Agent Spaces

#### `AGT.CMD`

- [ ] `AGT.CMD.010.101.MCP` MCP read tools return the same rows as the HTTP API for the same key <!-- #139; tests: agt_cmd_010_101_* in extensions/ai-hub -->
- [ ] `AGT.CMD.010.201.MCP` MCP write tools (create_task, complete_task, link_objects, append_note, create/update) write through the vault <!-- #139; tests: agt_cmd_010_201_* in extensions/ai-hub -->
- [ ] `AGT.CMD.010.401.MCP` MCP gate: per-key tier, scopes, type limits, rate limit and audit log; no key, revoked or out-of-scope keys change nothing <!-- #139; tests: agt_cmd_010_40x_* in extensions/ai-hub -->
- [ ] `AGT.CMD.010.501.MCP` MCP served on the local API listener (`POST /mcp`) and through the `central-mcp` stdio bridge <!-- #139; tests: agt_cmd_010_50x_* in extensions/ai-hub -->
- [ ] `AGT.CMD.210.201.DSK` Agents Central UI
- [ ] `AGT.CMD.210.202.DSK` Background task monitor
- [ ] `AGT.CMD.210.203.DSK` Procedural memory browser
- [ ] `AGT.CMD.310.201.DSK` Local GGUF model downloader & manager

#### `AGT.PRF`

- [ ] `AGT.PRF.110.401.DSK` Agent header: system prompt editor
- [ ] `AGT.PRF.110.402.DSK` Temperature & routing controls
- [ ] `AGT.PRF.110.403.DSK` Scoped Space memory lock
- [ ] `AGT.PRF.110.404.DSK` MCP tool grant checkboxes
- [ ] `AGT.PRF.210.501.DSK` Persistent conversation thread UI
- [ ] `AGT.PRF.210.502.DSK` Agent-to-agent query hooks

#### `AGT.CMD` · `PLG.CHT` (chat panel and voice; was `AGT.DRW`)

- [ ] `AGT.CMD.010.001.DSK` Collapsible right-hand split drawer chrome
- [ ] `AGT.CMD.210.501.DSK` Context-aware chat grounded on open ObjectDoc / View
- [x] `PLG.CHT.110.101.DSK` Focused-conversation audio badge (Central Talk)
- [x] `PLG.CHT.150.301.DSK` Central Talk voice control bar
- [x] `PLG.CHT.210.502.DSK` Central Talk voice turn loop UI

#### `AGT.RTR`

- [ ] `AGT.RTR.210.201.COR` Route between local GGUF and cloud API <!-- prior evidence unverified (🧪): `DualInferenceRouter` + trait + Gemini URL validator + MockDualBackend; **no `llama-cpp-rs` / `rig-core` deps** -->
- [ ] `AGT.RTR.210.202.COR` Agent provider layer (presets, adapters, registry) <!-- tests: agt_rtr_210_202_* in extensions/ai-hub -->
- [ ] `AGT.RTR.210.203.COR` Local runtime plugins (Ollama, llama.cpp, LM Studio) <!-- tests: agt_rtr_210_203_* in extensions/ai-hub -->
- [ ] `AGT.RTR.210.504.COR` One-shot CLI fallback for CLIs with no ACP mode (#142) <!-- tests: agt_rtr_210_504_* in plugins/ai -->

#### `SHL.CFL` (was `AGT.ARB`)

- [ ] `SHL.CFL.410.501.DSK` Interactive merge / pick-winner card for `MultiValueConflict`

### EXT — Extensions: marketplace UI

#### `EXT.MKT` (Extensions: marketplace frame and search)

- [ ] `EXT.MKT.010.001.DSK` Marketplace overlay frame <!-- prior evidence unverified (🧪): `extension_library_open` toggle only -->
- [ ] `EXT.MKT.110.101.DSK` Marketplace search field

#### `EXT.MKT.211` (Extensions: marketplace, Hubs tab)

- [ ] `EXT.MKT.211.201.DSK` Tab 1: browse & join Community Hubs

#### `EXT.MKT.212` (Extensions: marketplace, Packs tab)

- [ ] `EXT.MKT.212.201.DSK` Tab 2: preview & inject `.pack` templates

#### `MKT.TTL` (old Marketplace Tools tab, retired)

- Retired in #213; **`EXT.MKT.214` reinstated as dedicated tab (Joshua 2026-12-12)** — was folded into Plugins Tools chip

#### `EXT.MKT.217` (Extensions: marketplace, Templates tab, deferred)

- Templates tab **deferred** (Joshua 2026-12-12)

#### `EXT.MKT.213` (Extensions: marketplace, Plugins tab)

- [x] `EXT.MKT.113.101.DSK` Category chips (plugins only; no Tools chip)
- [x] `EXT.MKT.213.101.DSK` Plugin list order
- [x] `EXT.MKT.213.201.DSK` Install / uninstall plugins
- [x] `EXT.MKT.313.101.DSK` Plugin card
- [x] `EXT.MKT.913.101.DSK` Empty state

#### `EXT.MKT.214` (Extensions: marketplace, Tools tab)

- [x] `EXT.MKT.214.101.DSK` Tool list order
- [x] `EXT.MKT.214.201.DSK` Tools tab + install / uninstall tools
- [x] `EXT.MKT.314.101.DSK` Tool card
- [x] `EXT.MKT.914.101.DSK` Empty and incompatible

### TOL — Installed Tools

#### `APP.LDG`

- [ ] `APP.LDG.010.201.DSK` Ledger-Finance manifest & Space activation
- [ ] `APP.LDG.110.201.DSK` Inject Transaction / BudgetAccount / Receipt schemas
- [ ] `APP.LDG.210.201.DSK` Mount DoubleEntryLedger view
- [ ] `APP.LDG.220.201.DSK` Mount ReceiptInspector view
- [ ] `APP.LDG.310.101.DSK` NetWorth / Budget bento card
- [ ] `APP.LDG.510.501.DSK` Register `categorize_transactions` MCP tool

#### `PLG.INV`

- [ ] `PLG.INV.110.201.DSK` Inject Invoice schemas
- [ ] `PLG.INV.210.201.DSK` Mount InvoicePreview / billing board
- [ ] `PLG.INV.310.101.DSK` Unpaid Invoices bento
- [ ] `PLG.INV.350.201.DSK` `/invoice` slash-embed
- [ ] `PLG.INV.510.501.DSK` Register `generate_invoice` MCP tool

#### `PLG.TPO`

- [ ] `PLG.TPO.110.201.DSK` Inject TimeBlock schema
- [ ] `PLG.TPO.210.201.DSK` Mount auto-scheduler into TimelineView
- [ ] `PLG.TPO.310.101.DSK` Active Billable Timer bento
- [ ] `PLG.TPO.350.201.DSK` Compact timer pill in Topbar

#### `TOL.POL`

- [ ] `TOL.POL.110.201.DSK` Inject VotingTopic schemas
- [ ] `TOL.POL.210.201.DSK` Mount TopicVoting / Roadmap Board
- [ ] `TOL.POL.310.101.DSK` Top Active Polls bento card

#### `TOL.CLC`

- [ ] `TOL.CLC.310.201.DSK` Compound-interest / 1099 tax estimator bento

### PCK — Installed Packs

#### `PCK.CRM`

- [ ] `PCK.CRM.110.201.DSK` Sovereign CRM Pack schema + pipeline injection <!-- tests: pck_crm_110_201_* in crates/installed-surfaces and apps/central-shell/tests; not promoted pending Joshua review -->

#### `PCK.JRN`

- [ ] `PCK.JRN.110.201.DSK` Second-Brain Journal Pack templates <!-- tests: pck_jrn_110_201_* in crates/installed-surfaces and apps/central-shell/tests; not promoted pending Joshua review -->

### PLG — Installed Plugins & Connectors

#### `PLG.BNK`

- [ ] `PLG.BNK.010.101.DSK` Bank sync provider registry and plugin.toml entries <!-- tests: plg_bnk_010_101_* in plugins/finance (#212) -->
- [ ] `PLG.BNK.410.001.DSK` Connect a bank picker, one card per option with cost and data path <!-- tests: plg_bnk_410_001_* in plugins/finance (#212) -->
- [ ] `PLG.BNK.410.201.DSK` SimpleFIN setup: paste setup token, claim, store access URL <!-- tests: plg_bnk_410_201_* in plugins/finance (#212) -->
- [ ] `PLG.BNK.410.301.DSK` Bank setup step 2: open the provider's login in the browser and come back <!-- tests: plg_bnk_410_301_* in plugins/finance (#263) -->
- [ ] `PLG.BNK.410.401.DSK` Bank setup step 3: map each bank account to a budget account <!-- tests: plg_bnk_410_401_* in plugins/finance (#263) -->
- [ ] `PLG.BNK.420.201.DSK` Plaid with your own keys: keys, Hosted Link, token exchange <!-- tests: plg_bnk_420_201_* in plugins/finance (#212) -->
- [ ] `PLG.BNK.510.101.DSK` Connected banks list with status, last sync, Sync and Disconnect <!-- tests: plg_bnk_510_101_* in plugins/finance (#263) -->
- [ ] `PLG.BNK.510.201.DSK` Add bank reopens the bank setup modal <!-- tests: plg_bnk_510_201_* in plugins/finance (#263) -->
- [ ] `PLG.BNK.610.101.DSK` Scheduled and manual sync within provider limits <!-- tests: plg_bnk_610_101_* in plugins/finance (#212) -->
- [ ] `PLG.BNK.610.201.DSK` Banking-Sync encrypted setup & ingestion <!-- tests: plg_bnk_610_201_* in plugins/finance (#212); moved from core -->
- [ ] `PLG.BNK.610.401.DSK` Bank secrets live in the OS secret store, never in objects or sync <!-- tests: plg_bnk_610_401_* in plugins/finance (#212) -->

#### `PLG.GML`

- [ ] `PLG.GML.610.201.DSK` Gmail Wasm OAuth/IMAP ingestion <!-- tests: plg_gml_610_201_* in crates/installed-surfaces and apps/central-shell/tests; not promoted pending Joshua review -->

#### `PLG.GCL`

- [ ] `PLG.GCL.610.201.DSK` Google Calendar ↔ TimeBlock sync <!-- tests: plg_gcl_610_201_* in crates/installed-surfaces and apps/central-shell/tests; not promoted pending Joshua review -->

#### `PLG.NFC`

- [ ] `PLG.NFC.410.401.AND` NTAG424 tag tap verification <!-- tests: plg_nfc_410_401_* in crates/installed-surfaces and apps/central-shell/tests; not promoted pending Joshua review -->

#### `PLG.MED`

- [ ] `PLG.MED.610.201.DSK` Media-Automation IPC (DaVinci/OBS) <!-- tests: plg_med_610_201_* in crates/installed-surfaces and apps/central-shell/tests; not promoted pending Joshua review -->

#### `PLG.ATP`

- [ ] `PLG.ATP.610.201.DSK` Anytype MCP connector client <!-- tests: plg_atp_610_201_* in crates/installed-surfaces and apps/central-shell/tests; not promoted pending Joshua review -->

#### `AGT.RUN`

- [x] `AGT.RUN.110.201.COR` AI plugin registers Agent type pack (`system/agent`) and Agents sidebar section (#299) <!-- tests: agt_run_110_201_* in plugins/ai -->
- [ ] `AGT.RUN.510.401.COR` Agent policy gate, Agent runs with Undo, approvals and Stop all (#141) <!-- tests: agt_run_510_401_* in plugins/ai -->
- [ ] `AGT.RUN.510.501.COR` Rules added to every agent session (#141) <!-- tests: agt_run_510_501_* in plugins/ai -->
- [ ] `AGT.VCE.610.103.COR` OpenAI-compatible remote speech-to-text for Central Talk voice (#144) <!-- tests: agt_vce_610_103_* in plugins/ai -->
- [ ] `AGT.VCE.630.104.COR` OpenAI-compatible remote text-to-speech for Central Talk voice (#144) <!-- tests: agt_vce_630_104_* in plugins/ai -->
- [ ] `PLG.CHT.650.101.COR` Central Talk voice turn loop without microphone I/O (#144) <!-- tests: plg_cht_650_101_* in plugins/ai -->
- [ ] `PLG.CHT.650.102.COR` Voice barge-in cancels reply mid-turn (#144) <!-- tests: plg_cht_650_102_* in plugins/ai -->
- [ ] `AGT.RUN.660.201.COR` Child-process supervisor for CLI agents and outside MCP servers (#142) <!-- tests: agt_run_660_201_* in plugins/ai -->

### HUB — Public Community Spaces / Hubs

#### `HUB.CUS`

- [ ] `HUB.CUS.010.401.DSK` Custom User-Hosted Hub join/host flow <!-- tests: hub_cus_010_401_* in crates/installed-surfaces and apps/central-shell/tests; not promoted pending Joshua review -->

### ENG — Headless Rust Engines, QA & Ops

#### `ENG.VLT`

- [ ] `ENG.VLT.210.201.COR` Vault bootstrap — `VaultManager`, Automerge, compaction, SQLite WAL <!-- tests: eng_vlt_210_201_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.220.201.COR` Create and update an ObjectType in a Space (typed object DB write) <!-- tests: eng_vlt_220_201_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.220.202.COR` Create an object of a type in a Space (typed object DB write) <!-- tests: eng_vlt_220_202_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.220.203.COR` Set and change a typed property on an object (typed object DB write) <!-- tests: eng_vlt_220_203_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.220.101.COR` Query objects by Space, type, and property filter from the SQLite projection (only query path for UI / HTTP / MCP; `QueryCapability` owner vs UCAN scope; `None` → empty; no caller SQL) <!-- tests: eng_vlt_220_101_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.390.201.COR` Every write to an object is recorded as a change on that object's document; no write edits the SQLite row alone <!-- tests: eng_vlt_390_201_* in crates/db-core; recoded from ENG.VLT.310.201.COR (Agent type in docs/types-and-properties/types.md); not promoted pending Joshua review -->
- [ ] `ENG.VLT.390.203.COR` An append-only log keeps each change with its hash, parents, author and signature, and an object's heads can be read without loading it <!-- tests: eng_vlt_390_203_* in crates/db-core; recoded from ENG.VLT.310.202.COR (Audio type in docs/types-and-properties/types.md); not promoted pending Joshua review -->
- [ ] `ENG.VLT.390.204.COR` Property values are stored in the document with their own type, not as JSON text <!-- tests: eng_vlt_390_204_* in crates/db-core; recoded from ENG.VLT.310.203.COR (then the Book type in docs/types-and-properties/types.md); not promoted pending Joshua review -->
- [ ] `ENG.VLT.390.205.COR` Two replicas that edit one object converge after exchanging changes; a clash on one property shows as a multi-value conflict <!-- tests: eng_vlt_390_205_* in crates/db-core; recoded from ENG.VLT.310.204.COR (Bookmark type in docs/types-and-properties/types.md); not promoted pending Joshua review -->
- [ ] `ENG.VLT.390.206.COR` Saving keeps history, so a replica holding older history still merges <!-- tests: eng_vlt_390_206_* in crates/db-core; recoded from ENG.VLT.310.205.COR (Collection type in docs/types-and-properties/types.md); not promoted pending Joshua review -->
- [ ] `ENG.VLT.390.207.COR` A malformed identity key file is an error, never a fallback key <!-- tests: eng_vlt_390_207_* in crates/db-core; recoded from ENG.VLT.310.206.COR (Company type in docs/types-and-properties/types.md); not promoted pending Joshua review -->
- [ ] `ENG.VLT.310.101.COR` The query function filters, sorts and pages in SQL and returns a total count <!-- tests: eng_vlt_310_101_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.320.101.COR` The SQLite projection can be dropped and rebuilt from the change log with the same query results <!-- tests: eng_vlt_320_101_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.320.102.COR` An integrity check at open quarantines a corrupt row or a change with a bad signature and names the objects affected <!-- tests: eng_vlt_320_102_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.390.202.COR` A change and its projection rows commit in one transaction <!-- tests: eng_vlt_390_202_* in crates/db-core; recoded from ENG.VLT.320.201.COR (Added date property in docs/types-and-properties/properties.md); not promoted pending Joshua review -->
- [ ] `ENG.VLT.390.208.COR` Schema migrations are numbered, run once in order, and a vault from a newer build refuses to open with a clear message <!-- tests: eng_vlt_390_208_* in crates/db-core; recoded from ENG.VLT.320.202.COR (Album property in docs/types-and-properties/properties.md); not promoted pending Joshua review -->
- [ ] `ENG.VLT.390.209.COR` The vault is copied to a dated backup before the first migration of a launch <!-- tests: eng_vlt_390_209_* in crates/db-core; recoded from ENG.VLT.320.203.COR (Allowed types property in docs/types-and-properties/properties.md); not promoted pending Joshua review -->
- [ ] `ENG.VLT.390.210.COR` Only one process can open a vault directory at a time <!-- tests: eng_vlt_390_210_* in crates/db-core; recoded from ENG.VLT.320.204.COR (Aperture property in docs/types-and-properties/properties.md); not promoted pending Joshua review -->
- [ ] `ENG.VLT.320.401.COR` Change payloads are sealed at rest with the space read key; the projection is the only readable copy on disk <!-- tests: eng_vlt_320_401_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.320.402.COR` The vault's identity comes from the 12-word phrase, and no secret key is written to the vault folder <!-- tests: eng_vlt_320_402_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.360.201.COR` After a hard kill, every change that committed is present and integrity check passes <!-- tests: eng_vlt_360_201_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.360.202.COR` A disk-full write fails cleanly and leaves the previous state readable <!-- tests: eng_vlt_360_202_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.360.203.COR` A scheduled backup is a consistent copy with a manifest <!-- tests: eng_vlt_360_203_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.360.204.COR` Restoring a backup into an empty directory yields the same query results as the source <!-- tests: eng_vlt_360_204_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.370.201.COR` A persistent full-text index covers object titles and block body text <!-- sprint 54; tests: eng_vlt_370_201_*; not promoted pending Joshua review -->
- [ ] `ENG.VLT.370.202.COR` Search matches partial words and non-Latin text in titles and bodies <!-- sprint 54; tests: eng_vlt_370_202_*; not promoted pending Joshua review -->
- [ ] `ENG.VLT.380.201.COR` Import Markdown, HTML, TXT or CSV from a file or folder into a space <!-- tests: eng_vlt_380_201_* in crates/db-core; sprint 55; not promoted pending Joshua review -->
- [ ] `ENG.VLT.380.202.COR` Export selected objects as Markdown with links preserved as `central://` where possible <!-- tests: eng_vlt_380_202_* in crates/db-core; sprint 55; not promoted pending Joshua review -->
- [ ] `ENG.VLT.380.203.COR` A portable JSON bundle exports and re-imports a space including file bytes <!-- tests: eng_vlt_380_203_* in crates/db-core; sprint 55; not promoted pending Joshua review -->
- [ ] `ENG.VLT.380.204.COR` Export of a view exports the current result set only <!-- tests: eng_vlt_380_204_* in crates/db-core; sprint 55; not promoted pending Joshua review -->
- [ ] `ENG.VLT.380.101.COR` Bundle import refuses an unsupported manifest version with a clear error <!-- tests: eng_vlt_380_101_* in crates/db-core; sprint 55; not promoted pending Joshua review -->
- [ ] `ENG.VLT.420.401.COR` Every read or write by an API key, MCP client or member checks the object's own access, not only its Space; an API key never sees private properties <!-- tests: eng_vlt_420_401_* in crates/local-api; issue #218 -->
- [ ] `ENG.VLT.420.402.COR` Switching a share off stops it at once: the grant's UCAN is revoked, sync refuses it and the shared copy is dropped <!-- tests: eng_vlt_420_402_* in crates/db-sync; issue #218 -->
- [ ] `ENG.VLT.420.201.COR` Access ledger: one row per grant (person, Space, AI, connector, plugin, public page or Space), filled from share grants, members, API keys and publishing, with per-object exclusions <!-- tests: eng_vlt_420_201_* in crates/db-core; issue #218 -->
- [ ] `ENG.VLT.420.101.COR` Permissions query: filter every grant by kind, tier, grantee, Space, type, object, access, private, state and text, grouped or flat, owner only <!-- tests: eng_vlt_420_101_* in crates/db-core; issue #218 -->
- [ ] `ENG.VLT.420.403.COR` Every grant, switch-off, exclusion and refused attempt is written to an append-only audit trail <!-- tests: eng_vlt_420_403_* in crates/db-core; issue #218 -->

#### `ENG.SYN`

- [ ] `ENG.SYN.210.401.COR` `crates/db-sync` Ed25519, UCAN, Iroh QUIC P2P <!-- tests: eng_syn_210_401_* in crates/db-sync; not promoted pending Joshua review -->
- [ ] `ENG.SYN.250.201.COR` A change travels as an envelope whose routing part is readable with the routing key and whose content needs the read key <!-- tests: eng_syn_250_201_* in crates/db-sync; not promoted pending Joshua review -->
- [ ] `ENG.SYN.250.202.COR` Two devices compare a digest per object and exchange only the changes the other lacks <!-- tests: eng_syn_250_202_* in crates/db-sync; not promoted pending Joshua review -->
- [ ] `ENG.SYN.250.203.COR` Received changes are applied in dependency order, and an envelope with a bad signature or an unknown device is rejected <!-- tests: eng_syn_250_203_* in crates/db-sync; not promoted pending Joshua review -->
- [ ] `ENG.SYN.250.204.COR` An interrupted sync resumes without loss or duplication <!-- tests: eng_syn_250_204_* in crates/db-sync; not promoted pending Joshua review -->
- [ ] `ENG.SYN.250.205.COR` The list of spaces and their wrapped keys syncs between the account's devices <!-- tests: eng_syn_250_205_* in crates/db-sync; not promoted pending Joshua review -->
- [ ] `ENG.SYN.250.401.COR` Only devices certified by the account are accepted as replicas <!-- tests: eng_syn_250_401_* in crates/db-sync; not promoted pending Joshua review -->
- [ ] `ENG.SYN.260.201.COR` Replication runs over one Iroh stream with a versioned protocol name, on the local network without a relay <!-- tests: eng_syn_260_201_* in crates/db-sync; not promoted pending Joshua review -->
- [ ] `ENG.SYN.260.202.COR` A local change is pushed to connected peers, and a new connection starts a full comparison <!-- tests: eng_syn_260_202_* in crates/db-sync; not promoted pending Joshua review -->
- [ ] `ENG.SYN.260.101.COR` Sync status per space and per object is computed from the transport <!-- tests: eng_syn_260_101_* in crates/db-sync; not promoted pending Joshua review -->
- [ ] `ENG.SYN.270.201.COR` Blob transfer resumes after an interrupted stream without corrupting the cid <!-- tests: eng_syn_270_201_* in crates/db-sync; not promoted pending Joshua review -->
- [ ] `ENG.SYN.270.202.COR` A node or peer that lacks the read key can still store and serve sealed chunks <!-- tests: eng_syn_270_202_* in crates/db-sync; node path deferred until sprint 46; not promoted pending Joshua review -->
- [ ] `ENG.SYN.270.101.COR` Opening a remote file object blocks until enough chunks arrive or fails with a clear error <!-- tests: eng_syn_270_101_* in crates/db-sync; not promoted pending Joshua review -->
- [ ] `ENG.SYN.280.201.COR` A new empty device with the phrase and node config restores all spaces and file bytes <!-- tests: eng_syn_280_201_* in crates/db-sync; not promoted pending Joshua review -->
- [ ] `ENG.SYN.280.202.COR` Restore is resumable if the process dies halfway through the first sync <!-- tests: eng_syn_280_202_* in crates/db-sync; not promoted pending Joshua review -->

#### `ENG.CAS`

- [ ] `ENG.CAS.210.201.COR` `crates/storage-cas` BLAKE3, thumbnailer, lazy fetch <!-- tests: eng_cas_210_201_* in crates/storage-cas; not promoted pending Joshua review -->
- [ ] `ENG.CAS.220.301.COR` File bytes on disk are sealed chunks; a reader without the space read key cannot open them <!-- tests: eng_cas_220_301_* in crates/storage-cas; not promoted pending Joshua review -->
- [ ] `ENG.CAS.220.302.COR` Identical plaintext still produces one cid, and a second put does not duplicate chunks <!-- tests: eng_cas_220_302_* in crates/storage-cas; not promoted pending Joshua review -->
- [ ] `ENG.CAS.220.303.COR` A byte range of a sealed file opens without loading the whole object <!-- tests: eng_cas_220_303_* in crates/storage-cas; not promoted pending Joshua review -->
- [ ] `ENG.CAS.230.201.COR` Missing file bytes are fetched from a peer or the sync node over `central/blob/1` <!-- tests: eng_cas_230_201_* in crates/storage-cas; not promoted pending Joshua review -->
- [ ] `ENG.CAS.230.202.COR` An offline-access limit controls automatic download; pinned files always download <!-- tests: eng_cas_230_202_* in crates/storage-cas; not promoted pending Joshua review -->
- [ ] `ENG.CAS.230.203.COR` Storage use per space counts sealed bytes and updates when a purged file's chunks are removed <!-- tests: eng_cas_230_203_* in crates/storage-cas; not promoted pending Joshua review -->

#### `AGT.VEC`

- [ ] `AGT.VEC.210.101.COR` `plugins/ai/src/memory` i8 quantized SIMD search <!-- tests: agt_vec_210_101_* in central-plugin-ai; not promoted pending Joshua review -->

#### `ENG.EXH`

- [ ] `ENG.EXH.010.402.COR` Plugin host object reads through plugin grantee capability <!-- tests: eng_exh_010_402_* in crates/plugin-sdk; issue #218 -->
- [ ] `ENG.EXH.210.201.COR` `crates/ext-runtime` Wasmtime + IPC supervisor <!-- tests: eng_exh_210_201_* in crates/ext-runtime; not promoted pending Joshua review -->

#### `ENG.SRV`

- [ ] `ENG.SRV.010.201.SVR` Headless Docker / NAS Server Node — Axum relay, CAS, intake, NTAG424 verify <!-- tests: eng_srv_010_201_* in apps/server-node; not promoted pending Joshua review -->
- [ ] `ENG.SRV.030.201.SVR` The node keeps envelopes and heads on disk and serves the same data after a restart <!-- tests: eng_srv_030_201_* in apps/server-node; not promoted pending Joshua review -->
- [ ] `ENG.SRV.030.202.SVR` The node answers the replication protocol as a peer without holding a read key <!-- tests: eng_srv_030_202_* in apps/server-node; not promoted pending Joshua review -->
- [ ] `ENG.SRV.030.203.SVR` The node stores sealed file chunks and serves a byte range of one <!-- tests: eng_srv_030_203_* in apps/server-node; not promoted pending Joshua review -->
- [ ] `ENG.SRV.030.401.SVR` Only a device certified by an enrolled account can push or pull, proven by a signed challenge <!-- tests: eng_srv_030_401_* in apps/server-node; not promoted pending Joshua review -->
- [ ] `ENG.SRV.030.402.SVR` Nothing the node stores contains readable object content <!-- tests: eng_srv_030_402_* in apps/server-node; not promoted pending Joshua review -->
- [ ] `ENG.SRV.040.201.SVR` The node is configured by one file with environment overrides and keeps everything in one data directory <!-- tests: eng_srv_040_201_* in apps/server-node; not promoted pending Joshua review -->
- [ ] `ENG.SRV.040.202.SVR` Each account has a storage quota, and a write over the quota is refused with a clear error <!-- tests: eng_srv_040_202_* in apps/server-node; not promoted pending Joshua review -->
- [ ] `ENG.SRV.040.203.SVR` The node can export a consistent copy of its data for backup and start from that copy <!-- tests: eng_srv_040_203_* in apps/server-node; not promoted pending Joshua review -->
- [ ] `ENG.SRV.040.204.SVR` A compose file runs the node as one service with one volume and no external database <!-- tests: eng_srv_040_204_* in apps/server-node; not promoted pending Joshua review -->
- [ ] `ENG.SRV.040.205.SVR` The node prints a client config file with its address and public key <!-- tests: eng_srv_040_205_* in apps/server-node; not promoted pending Joshua review -->
- [ ] `ENG.SRV.040.101.SVR` A health route reports the version, uptime and store size <!-- tests: eng_srv_040_101_* in apps/server-node; not promoted pending Joshua review -->
- [ ] `ENG.SRV.050.201.SVR` The local API listens on loopback only and refuses non-loopback binds <!-- sprint 56; tests: eng_srv_050_201_* in crates/local-api; not promoted pending Joshua review -->
- [ ] `ENG.SRV.050.202.SVR` Pairing with a 4-digit challenge issues a scoped API key <!-- sprint 56; tests: eng_srv_050_202_* in crates/local-api; not promoted pending Joshua review -->
- [ ] `ENG.SRV.050.203.SVR` Every route uses the vault query API with the key's capability <!-- sprint 56; tests: eng_srv_050_203_* in crates/local-api; not promoted pending Joshua review -->
- [ ] `ENG.SRV.050.204.SVR` A key limited to one space cannot read another <!-- sprint 56; tests: eng_srv_050_204_* in crates/local-api; not promoted pending Joshua review -->
- [ ] `ENG.SRV.050.205.SVR` The local API port is a setting (default 47231, 1024 to 65535); a port in use is an error, and plugins add routes to the same listener <!-- #139; tests: eng_srv_050_205_* in crates/local-api -->
- [ ] `ENG.SRV.050.101.SVR` Raw API key material is not stored; only a hash and a display prefix <!-- sprint 56; tests: eng_srv_050_101_* in crates/local-api; not promoted pending Joshua review -->

#### `DEV.TST`

- [ ] `DEV.TST.010.101.BLD` Slint UI smoke harness & `@N-####` runner <!-- tests: dev_tst_010_101_* in apps/central-shell/tests/shell_ui_smoke.rs; not promoted pending Joshua review -->
- [ ] `DEV.TST.020.201.BLD` Shell UI tests link into at most eight binaries <!-- tests: dev_tst_020_201_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `DEV.TST.020.202.BLD` Engine tests run without building the shell <!-- tests: dev_tst_020_202_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `DEV.TST.020.101.BLD` Proof-surface report lists IDs on proof, session, or demo controls <!-- tests: dev_tst_020_101_* in apps/central-shell/tests; not promoted pending Joshua review -->
- [ ] `DEV.TST.030.201.BLD` The proof-surface report lists zero product IDs still hosted only on proof, session or demo surfaces <!-- sprint 59; tests: dev_tst_030_201_*; not promoted pending Joshua review -->
- [ ] `DEV.TST.030.202.BLD` No shell code opens a vault under a sprintNN subdirectory <!-- sprint 59; tests: dev_tst_030_202_*; not promoted pending Joshua review -->
- [ ] `DEV.TST.030.101.BLD` Every MVP roadmap ID has exactly one passing test whose name contains the ID <!-- sprint 59; tests: dev_tst_030_101_*; not promoted pending Joshua review -->
- [ ] `DEV.TST.040.101.BLD` Voice STAGING manual checklist / QA doc (CNTRL-T-016) <!-- docs: docs/testing/voice-staging-manual-checklist.md; not promoted pending Joshua review -->
- [ ] `DEV.TST.050.101.BLD` Release smoke test per OS: `docs/testing/release-smoke.md` plus `scripts/release.sh verify` <!-- tests: dev_tst_050_101_* in crates/db-core/tests; not promoted pending Joshua review -->

#### `DEV.OPS`

- [ ] `DEV.OPS.010.101.BLD` Dewey YAML validator & features↔roadmap sync gate <!-- tests: dev_ops_010_101_* in crates/db-core/tests; not promoted pending Joshua review -->
- [ ] `DEV.OPS.020.201.BLD` Pinned toolchain file selects the Rust release and local checks use it <!-- tests: dev_ops_020_201_* in crates/db-core/tests; not promoted pending Joshua review -->
- [ ] `DEV.OPS.020.202.BLD` Checks and releases run locally on Deandra and Cara; GitHub Actions is deprecated and workflows start only by hand (workflow_dispatch) <!-- tests: dev_ops_020_202_* in crates/db-core/tests; not promoted pending Joshua review -->
- [ ] `DEV.OPS.020.203.BLD` Release job builds a stripped x86_64 Linux binary with a checksum <!-- tests: dev_ops_020_203_* in crates/db-core/tests; not promoted pending Joshua review -->
- [ ] `DEV.OPS.020.204.BLD` Omarchy workflow tests and packages Central in an Arch Linux container, apart from the Windows job, and drafts the Arch release <!-- tests: dev_ops_020_204_* in crates/db-core/tests; not promoted pending Joshua review -->
- [ ] `DEV.OPS.020.101.BLD` Licence audit fails the build on a dependency licence outside the allow list <!-- tests: dev_ops_020_101_* in crates/db-core/tests; not promoted pending Joshua review -->
- [ ] `DEV.OPS.020.102.BLD` Every roadmap ID has exactly one test whose name contains the ID in snake case <!-- tests: dev_ops_020_102_* in crates/db-core/tests; not promoted pending Joshua review -->
- [ ] `DEV.OPS.040.201.BLD` Crash and disk-full scenarios are automated tests in local checks <!-- tests: dev_ops_040_201_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `DEV.OPS.040.101.BLD` Backup and restore round-trip is automated and prints object counts <!-- tests: dev_ops_040_101_* in crates/db-core; not promoted pending Joshua review -->
- [ ] `DEV.OPS.050.201.BLD` A vault fixture from the previous tagged release opens in this build <!-- sprint 58; tests: dev_ops_050_201_*; not promoted pending Joshua review -->
- [ ] `DEV.OPS.050.202.BLD` Performance budgets for 10k objects, 10k-row paging and 2k-block typing are measured as tests <!-- sprint 58; tests: dev_ops_050_202_*; not promoted pending Joshua review -->
- [ ] `DEV.OPS.050.101.BLD` The install doc names Omarchy, pacman/yay, XDG paths and the cloud-sync warning <!-- sprint 58; tests: dev_ops_050_101_*; not promoted pending Joshua review -->
- [ ] `DEV.OPS.100.101.BLD` `scripts/release.sh` builds the Windows release files locally (native or cross-compiled) into the same draft as Linux <!-- tests: dev_ops_100_101_* in crates/db-core/tests; not promoted pending Joshua review -->
- [ ] `DEV.OPS.100.102.BLD` Windows per-user NSIS installer (`packaging/windows/central.nsi`) with Start menu entry and vault-preserving uninstall <!-- tests: dev_ops_100_102_* in crates/db-core/tests; not promoted pending Joshua review -->
- [ ] `DEV.OPS.100.201.BLD` `scripts/release.sh promote` turns a smoke-tested batch into the production draft byte for byte <!-- tests: dev_ops_100_201_* in crates/db-core/tests; not promoted pending Joshua review -->
- [ ] `DEV.OPS.090.101.BLD` Gate: non-owner surfaces read objects only through the access check, and nothing edits the access audit trail <!-- tests: dev_ops_090_101_* in crates/db-core; issue #218 -->


## Alpha release: built-in types and properties

Status: **planned, required for alpha.** The catalog is the source of truth: [`docs/types-and-properties/types.md`](types-and-properties/types.md) and [`docs/types-and-properties/properties.md`](types-and-properties/properties.md). Each row below is one Alpha entry there. *Required* rows are locked (can't be deleted, renamed or have their format changed); *default* rows ship in a new Space and can be deleted, renamed and edited. Entries marked Later or With pack in the catalog are added to this roadmap when they are scheduled.

An entry is done when a Space created by the alpha build has it, with the right lock, and a Rust test proves it. The new Space seed (`ENG.VLT.250.203.COR`) is what installs them; its current list differs from the catalog and should be brought in line.

#### Engine rule

- [x] `ENG.VLT.300.201.COR` System types and properties refuse delete, rename and format changes; User ones (including the pre-installed ones with the hidden default flag) accept all three

#### Required types

- [x] `ENG.VLT.310.102.COR` Collection type
- [x] `ENG.VLT.310.105.COR` File type
- [x] `ENG.VLT.310.106.COR` Image type
- [x] `ENG.VLT.310.221.COR` Page type 🗄 (retired in #196; Note is the sole base text type)
- [x] `ENG.VLT.310.110.COR` Property type
- [x] `ENG.VLT.310.226.COR` Property option type
- [x] `ENG.VLT.310.111.COR` Query type
- [ ] `ENG.VLT.310.109.COR` Profile type: one type for any actor, folding in Person and Human, with Account, merge and the Contacts view (catalog code in `docs/catalog/types.md`) <!-- tests: eng_vlt_310_109 in crates/db-core; not promoted pending Joshua review -->
- [ ] `ENG.VLT.310.112.COR` Space type
- [x] `ENG.VLT.310.233.COR` Space member type
- [x] `ENG.VLT.310.114.COR` Template type
- [x] `ENG.VLT.310.115.COR` Type type (the definition every type is made from)
- [x] `ENG.VLT.310.117.COR` View type

#### Default types

- [x] `ENG.VLT.310.107.COR` Note type
- [x] `ENG.VLT.310.203.COR` Project type
- [x] `ENG.VLT.310.113.COR` Task type
- [ ] `ENG.VLT.310.246.COR` Book type
- [ ] `ENG.VLT.310.247.COR` Item type
- [ ] `ENG.VLT.310.248.COR` Movie type
- [ ] `ENG.VLT.310.249.COR` Recipe type

#### Required properties

- [ ] `ENG.VLT.320.115.COR` Kind property: Human or Bot, on Profile <!-- tests: eng_vlt_310_109 in crates/db-core -->
- [ ] `ENG.VLT.320.133.COR` Account property: read-only signed-in identity on a Profile <!-- tests: eng_vlt_310_109 in crates/db-core -->
- [x] `ENG.VLT.320.203.COR` Allowed types property
- [x] `ENG.VLT.320.208.COR` Backlinks property
- [x] `ENG.VLT.320.210.COR` Collection items property
- [x] `ENG.VLT.320.214.COR` Created by property
- [x] `ENG.VLT.320.215.COR` Created date property
- [x] `ENG.VLT.320.216.COR` Default layout property
- [ ] `ENG.VLT.320.217.COR` Default template property: stored on the type object; new objects of the type start from it <!-- #205; tests: eng_vlt_320_217_default_template_property in crates/db-core/tests/eng_vlt_320_217.rs -->
- [x] `ENG.VLT.320.220.COR` Description property <!-- #198; tests: eng_vlt_320_220_description_switch_per_type in crates/db-core/tests/eng_vlt_320_note_header.rs -->
- [x] `ENG.VLT.320.221.COR` Done property
- [x] `ENG.VLT.320.225.COR` Favorite property
- [x] `ENG.VLT.320.226.COR` Featured properties property <!-- #198; tests: eng_vlt_320_226_note_header_features_up_x_library in crates/db-core/tests/eng_vlt_320_note_header.rs -->
- [x] `ENG.VLT.320.227.COR` File extension property
- [x] `ENG.VLT.320.229.COR` Format property
- [x] `ENG.VLT.320.232.COR` Height property
- [x] `ENG.VLT.320.233.COR` Hidden property
- [x] `ENG.VLT.320.234.COR` Icon property
- [x] `ENG.VLT.320.235.COR` In bin property
- [x] `ENG.VLT.320.239.COR` Key property
- [x] `ENG.VLT.320.240.COR` Last modified by property
- [x] `ENG.VLT.320.241.COR` Last modified date property
- [x] `ENG.VLT.320.242.COR` Last opened date property
- [x] `ENG.VLT.320.244.COR` Layout property
- [x] `ENG.VLT.320.246.COR` Links property
- [x] `ENG.VLT.320.248.COR` Maximum values property
- [x] `ENG.VLT.320.249.COR` Member identity property
- [x] `ENG.VLT.320.251.COR` MIME type property
- [x] `ENG.VLT.320.254.COR` Name property
- [x] `ENG.VLT.320.255.COR` Option color property
- [x] `ENG.VLT.320.259.COR` Plural name property
- [x] `ENG.VLT.320.262.COR` Query source property
- [x] `ENG.VLT.320.265.COR` Size property
- [x] `ENG.VLT.320.266.COR` Snippet property
- [x] `ENG.VLT.320.268.COR` Space property
- [x] `ENG.VLT.320.274.COR` Target type property
- [x] `ENG.VLT.320.279.COR` Type property
- [x] `ENG.VLT.320.280.COR` Type properties property <!-- #198; tests: eng_vlt_320_280_type_property_moves_survive_restart in crates/db-core/tests/eng_vlt_320_note_header.rs -->
- [x] `ENG.VLT.320.282.COR` View definition property
- [x] `ENG.VLT.320.283.COR` Width property
- [x] `ENG.VLT.320.231.COR` Header alignment property: left, centered or right, stored on the type (#204)
- [x] `ENG.VLT.320.287.COR` Full width property, stored on the type (#204)
- [x] `ENG.VLT.320.288.COR` Properties view property: line or list, stored on the type (#204)
- [ ] `ENG.VLT.320.289.COR` Shared with property <!-- tests: eng_vlt_320_289_* in crates/db-core; computed, never stored; issue #218 -->

#### Default properties

- [x] `ENG.VLT.320.206.COR` Assignee property
- [x] `ENG.VLT.320.222.COR` Due date property
- [x] `ENG.VLT.320.245.COR` Linked projects property
- [x] `ENG.VLT.320.260.COR` Priority property
- [x] `ENG.VLT.320.270.COR` Status property
- [x] `ENG.VLT.320.273.COR` Tag property
- [x] `ENG.VLT.320.275.COR` Tasks property

## Future sprints — harvested behavior

Status: **planned**. These rows are future sprints. Sprint 1 engine rows above are unchanged. The locked draft still lists the original 142 IDs; this section adds to the roadmap only.

Suggested sprint numbers continue after the current sprint plan (Sprints 0–14). They are an order for later work, not an edit to `docs/sprint-plan.md`.

Each row is reimplemented on Central’s stack: Rust, Slint, the typed object database, the SQLite query index, Automerge, and UCAN. Space seeds use Central names only.

A second pass added suggested sprints 21–25 after the protocol and helper repositories were re-read. Sharing in that pass stays on UCAN. Installable packs stay on Central’s marketplace.

The object menu calls existing rows where the behavior is already listed: change type (`CVS.BLK.110.203`), move to the bin (`SHL.RAL.240.001`), share (`SHL.TOP.140.401`), in-Space favorites (`SHL.RAL.210.003`), and add a property (`CVS.BLK.120.202`). `CVS.SCM.210.202` stays the type-inspector shell. `CVS.SCM.220.201` and `CVS.SCM.220.202` stay the template editor and apply action.

### Suggested sprint 15 — Object chrome

- [ ] `CVS.BLK.140.001.DSK` Open an object in the layout its type recommends: document, note, task, profile, bookmark, query, collection, or media
- [x] `SHL.RAL.340.001.DSK` Properties panel in the editing type sidebar <!-- #206; tests: shl_crl_340_* in apps/central-shell/tests/suite/shl_crl_340.rs -->
- [x] `SHL.RAL.340.101.DSK` Header section in the Properties panel
- [x] `SHL.RAL.340.102.DSK` Properties panel section
- [x] `SHL.RAL.340.103.DSK` Hidden section
- [x] `SHL.RAL.340.104.DSK` Found in objects section
- [x] `SHL.RAL.340.201.DSK` Add or remove a property on the type
- [x] `SHL.RAL.340.301.DSK` Drag a property between sections
- [ ] `CVS.BLK.410.001.DSK` Top-right object menu; omit an action the object is not allowed to perform
- [ ] `CVS.BLK.410.202.DSK` Menu: open this object with a different layout
- [ ] `CVS.BLK.410.203.DSK` Menu: duplicate the object, copying property values and the body; file bytes and saved views remain on the source
- [ ] `CVS.BLK.410.204.DSK` Menu: copy a stable link to the object
- [ ] `CVS.BLK.410.205.DSK` Menu: save this object as a template of its type
- [ ] `SHL.SHR.410.401.DSK` Menu: publish a read-only snapshot of the object, or take that snapshot down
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

- [ ] `SHL.RAL.350.101.DSK` Space sidebar switches between a bento board and a compact link list
- [ ] `SHL.RAL.350.201.DSK` Sidebar bentos open a single link, a tree, a short list, a compact list, or a type’s default view
- [ ] `SHL.DOK.230.201.DSK` Account-wide favorites tree with folders, synced across the owner’s devices, separate from a Space pin list
- [ ] `SHL.RAL.210.209.DSK` Space conversation entry on the Space sidebar
- [ ] `CVS.BLK.260.201.DSK` Conversation layout with messages, authors, and mark-as-read
- [ ] `ENG.VLT.250.201.COR` Journal collection: one page per calendar day; when two devices create the same day, the lowest id is the page shown
- [ ] `ENG.VLT.250.202.COR` Wiki tree on ordinary pages: parent, order, and a folder flag 🗄 (retired in #196; hierarchy is Up #198)
- [ ] `CVS.SCM.250.201.DSK` Optional type bundles install when the user asks, and a second device adopts the same definitions

### Suggested sprint 20 — Seeds, files, members, history, and keys

- [ ] `ENG.VLT.250.203.COR` New Space seed library: seeds every Space (including Personal Vault) from `catalog.rs` with the 14 Alpha type objects matching `docs/types-and-properties/types.md` (Collection, File, Image, Query, Page; hidden Type, Property, Property option, Space member, Template, View; User defaults Note, Project, Task), plus system properties
- [ ] `CVS.BLK.240.201.DSK` File, image, audio, video, and PDF objects, shown as a link or an embed
- [ ] `CVS.BLK.240.202.DSK` Bookmark object that fetches a title, description, and preview image
- [ ] `ENG.MBR.220.201.COR` Space members list, invite, and leave, expressed as UCAN capabilities
- [ ] `ENG.VLT.260.201.COR` Store a readable change history per object so the history panel can restore forward
- [ ] `ENG.VLT.260.202.COR` Export a Space to a portable folder and import that folder into another vault
- [ ] `ENG.SYN.210.402.COR` A sync relay stores ciphertext only, and the owner can point a Space at another relay without rewriting objects
- [ ] `SHL.SET.230.201.DSK` Local API keys scoped to chosen Spaces and to read or read-write
- [ ] `SHL.SET.230.203.DSK` Settings > API keys shows each key's agent name, AI tier and permission toggles, and the port field <!-- #139; tests: shl_set_230_203_* in apps/central-shell/tests -->
- [ ] `ENG.SRV.020.201.SVR` Optional push relay for conversation notices; the relay stores ciphertext only

### Suggested sprint 21 — Editor marks, structure, and object chrome

- [ ] `CVS.BLK.210.311.DSK` Undo and redo on the open object
- [ ] `CVS.BLK.210.312.DSK` Indent and outdent a block, including items in a list
- [ ] `CVS.BLK.210.313.DSK` Inline marks for bold, italic, strike, underline, code, and link, plus alignment and text or background color
- [ ] `CVS.BLK.210.314.DSK` Drag a block, including into a column or beside another block
- [ ] `CVS.BLK.210.315.DSK` Duplicate the selected block
- [ ] `CVS.BLK.210.316.DSK` Paste structured text and keep headings, lists, and links
- [ ] `CVS.BLK.210.317.DSK` Choose the language on a code block
- [ ] `CVS.BLK.210.318.DSK` A third-level heading, and a heading that collapses the blocks under it
- [ ] `CVS.BLK.170.101.DSK` Find and replace inside the open object
- [ ] `CVS.BLK.170.301.DSK` On-device spellcheck with a personal word list; shipped dictionaries are MIT or BSD
- [ ] `CVS.BLK.230.204.DSK` An equation, diagram, or chart the shell renders on the device
- [ ] `CVS.BLK.240.203.DSK` A bookmark or file preview shows empty, working, ready, or failed, and a failed preview can be retried
- [ ] `CVS.BLK.110.205.DSK` A description slot under the title, one per object
- [ ] `CVS.BLK.110.207.DSK` A cover can be a solid color or a gradient as well as an image
- [ ] `CVS.BLK.140.002.DSK` A completed task strikes its title
- [ ] `CVS.BLK.140.003.DSK` A note is title-first like Anytype's Page: title, description and properties, then the body; a new note opens with the caret in the title
- [ ] `CVS.BLK.140.004.DSK` A profile draws a contact card with the name, image, and featured properties
- [ ] `CVS.BLK.140.005.DSK` A task can sit in inbox, anytime, or someday, and can carry a planned day and a deadline
- [ ] `CVS.BLK.160.102.DSK` Show the difference between two revisions; the history view includes synced fields
- [ ] `CVS.BLK.410.207.DSK` Copy a link that opens a specific block
- [ ] `CVS.BLK.410.208.DSK` Export the open object as Markdown
- [ ] `CVS.BLK.400.202.DSK` Discard a new object the user leaves before editing
- [ ] `CVS.BLK.130.102.DSK` Stamps and the template record are read-only in the properties sidebar
- [ ] `CVS.BLK.130.201.DSK` File the object under more collections, or remove a filing, while the type stays the same

### Suggested sprint 22 — Views, filters, and the property library

- [ ] `CVS.QRY.110.204.DSK` Filter builder with and/or groups, comparisons, text match, empty checks, and relative dates such as yesterday, today, this week, and a number of days ago
- [ ] `CVS.QRY.110.205.DSK` Group a date property by day, week, month, or year
- [ ] `CVS.QRY.210.203.DSK` Table columns can be shown or hidden, resized, wrapped, and given a date display
- [ ] `CVS.QRY.210.204.DSK` Set one property on several selected rows
- [ ] `CVS.QRY.210.105.DSK` A view column can summarize count, empty, sum, average, median, minimum, and maximum
- [ ] `CVS.QRY.220.203.DSK` On a board, hide a group, color a group, and order cards by hand inside a group
- [ ] `CVS.QRY.240.103.DSK` Gallery cards choose a size, a cover property, fit or fill, and whether the icon shows
- [ ] `CVS.QRY.250.205.DSK` A saved view stays editable when a property it names is gone, and that rule is marked; a view group keeps at least one view
- [ ] `CVS.QRY.250.103.DSK` A list row can be a single line, or a title with the description under it
- [ ] `CVS.QRY.010.202.DSK` A row created inside a view uses that view’s default type and template
- [ ] `CVS.QRY.410.101.DSK` Open a row beside the list and keep the list on screen
- [ ] `CVS.QRY.250.203.DSK` Drag objects into a collection and reorder the members
- [ ] `CVS.QRY.250.204.DSK` Edit the types and properties a query watches
- [ ] `CVS.QRY.260.102.DSK` Open a calendar day and list the objects dated that day
- [ ] `CVS.BLK.220.202.DSK` A page can hold several named view groups, each with its own ordered views
- [ ] `CVS.SCM.220.204.DSK` A collection remembers its own default template for rows created inside it
- [ ] `CVS.SCM.230.203.DSK` Open a select option as its own object
- [ ] `CVS.SCM.230.204.DSK` A property can carry a default value and a maximum number of values
- [ ] `CVS.SCM.230.205.DSK` A member property stores Space identities, and a person who has left stays until someone changes the value
- [ ] `CVS.SCM.230.206.DSK` Property formats for short text, long text, and markdown
- [ ] `CVS.SCM.230.207.DSK` An object-link picker can require chosen types and an extra saved condition
- [ ] `CVS.SCM.230.208.DSK` A number can be drawn as a bar against a maximum
- [ ] `ENG.VLT.230.207.COR` When a multi-value property is set back to one value, the stored extras remain and the row shows the first value with a count
- [ ] `ENG.VLT.240.202.COR` A type can declare a record list that one query reads across every object of that type

### Suggested sprint 23 — Search, links, and Space chrome

- [ ] `SHL.TOP.120.102.DSK` Search leads with title matches, then a snippet that opens the matching block or message
- [ ] `SHL.TOP.120.103.DSK` Search across every Space the owner can read, and narrow the results to one author
- [ ] `SHL.ENT.410.201.DSK` A link can open a Space, an object, a block, a file, or a member
- [ ] `SHL.TOP.140.102.DSK` Sync detail for a Space: unknown, offline, syncing, synced, or error, with counts for the relay, the local network, and direct peers
- [ ] `CVS.BLK.140.101.DSK` The open object shows its own sync state and the time it last synced
- [ ] `SHL.TOP.140.202.DSK` Sync the open Space now
- [ ] `SHL.TOP.160.101.DSK` Long-running work, including import and export, shows progress and can be cancelled
- [ ] `SHL.TOP.170.101.DSK` While the app is open, a new mention or reaction raises a notice, and the notice clears when any of the owner’s devices reads it
- [ ] `SHL.RAL.020.201.DSK` Edit the Space name, icon, and description
- [ ] `SHL.RAL.210.210.DSK` Choose the Space home: a bento board, the link graph, or one object
- [ ] `SHL.RAL.350.202.DSK` A new type appears as a sidebar bento that can be removed or hidden while the type remains, and a list bento shows a capped number of rows
- [ ] `SHL.RAL.350.203.DSK` Drag sidebar entries to reorder them
- [ ] `SHL.RAL.350.102.DSK` Manage left-side-rail sections: reorder, hide, and restore <!-- tests: shl_ral_350_102_* in apps/central-shell -->
- [ ] `SHL.RAL.350.207.DSK` Edit bentos control on the left side rail <!-- tests: shl_ral_350_207_* in apps/central-shell -->
- [ ] `SHL.RAL.020.001.DSK` Create a folder in the wiki tree 🗄 (retired in #196; hierarchy is Up #198)
- [ ] `SHL.SPC.260.301.DSK` Drag a wiki page to a new parent or a new position among its siblings 🗄 (retired in #196; hierarchy is Up #198)
- [ ] `SHL.RAL.210.208.DSK` Open today’s journal page, creating that day’s page when it is missing
- [ ] `SHL.RAL.240.204.DSK` Restore or purge several bin items in one action
- [ ] `SHL.DOK.410.202.DSK` Delete a Space after the user types its name
- [ ] `ENG.VLT.250.204.COR` Each Space has one conversation, created with the Space, and that conversation stays for the life of the Space
- [ ] `CVS.SCM.410.203.DSK` A type can add a second document or a record list, and the editor shows each as its own surface

### Suggested sprint 24 — Files, scopes, history, and import

- [ ] `CVS.BLK.240.101.DSK` A file list for the open object
- [ ] `CVS.BLK.240.204.DSK` Attach a file by drag or paste while offline; each file shows stored, sending, or storage-limited, and a limited file can be retried
- [ ] `ENG.CAS.220.201.COR` Pin a file so its bytes stay on the device, or drop the local bytes once a backup exists, and reclaim cache that is safe to drop
- [ ] `ENG.CAS.220.101.COR` Serve a thumbnail or the full bytes, and honor a playback range so a scrub fetches the requested span
- [ ] `ENG.CAS.220.202.COR` A backup receipt marks a large file stored; until that receipt exists, another device can still fetch the bytes from a peer that holds them
- [ ] `SHL.BNT.310.105.DSK` A file-backup bento counts files that are stored, sending, or storage-limited <!-- tests: shl_bnt_310_105_* in apps/central-shell; not promoted pending Joshua review -->
- [ ] `ENG.VLT.230.205.COR` A property’s scope is fixed when it is created: everyone in the Space, the owner’s devices, or this device only
- [ ] `ENG.VLT.230.206.COR` Values remain stored after a type change or after a collection is removed, and they show again when that schema returns
- [ ] `ENG.VLT.230.208.COR` A property can be left out of search
- [ ] `ENG.VLT.260.203.COR` Import Markdown, HTML, plain text, CSV, or a folder of notes, and keep a report of the rows that failed
- [ ] `ENG.VLT.260.404.COR` A private read frontier for the account, shared across the owner’s devices and kept off other members’ views; the owner’s own edits start read, and work an agent writes on the owner’s behalf starts unread
- [ ] `CVS.QRY.270.201.DSK` Graph search and type filter dim non-matching nodes without removing edges among matches <!-- sprint 47 rebind of prior export-graph row; not promoted pending Joshua review -->

### Suggested sprint 25 — Account, devices, conversation, and agents

- [ ] `SHL.SET.220.202.DSK` Show the recovery phrase for confirmation, and restore that vault on another device from the phrase
- [ ] `SHL.SET.220.203.DSK` Switch which vault account this machine opens
- [ ] `ENG.MBR.220.101.COR` A member card shows the name, a short identity, the description, and an avatar, so two people who share a name stay distinct
- [ ] `SHL.SET.240.101.DSK` A device list shows name, system, app version, and which device runs scheduled work; presence comes from the live connection
- [ ] `SHL.SET.240.201.DSK` Rename this device, or remove another device; a removed device key stays removed, and the device in use refuses to remove itself
- [ ] `SHL.SET.250.201.DSK` This device can advertise to other members of a Space, or stay quiet, while the owner’s other devices still sync
- [ ] `SHL.SET.260.101.DSK` A help panel for shortcuts and commands
- [ ] `ENG.SYN.220.401.COR` The owner’s devices find each other on the local network and over the direct path, including while the relay is unreachable
- [ ] `CVS.BLK.260.101.DSK` An unread divider and a jump to the first unread message, including a message that arrives between ones already read; reading moves only forward
- [ ] `CVS.BLK.260.202.DSK` Reactions on a message, with an unread reaction badge for the author of that message
- [ ] `CVS.BLK.260.203.DSK` Reply to a message, edit or delete your own message, and show an edited marker from the change itself
- [ ] `CVS.BLK.260.204.DSK` A mentions filter treats a reply as a mention, and can jump to the first unread mention
- [ ] `CVS.BLK.260.205.DSK` Attach a file or an object link to a message, and open the conversation’s files and links back at that message
- [ ] `CVS.BLK.260.102.DSK` Search inside one conversation, one Space, or every Space, jump to the message, and open a conversation from a few letters of its name
- [ ] `CVS.BLK.260.206.DSK` An action line in a conversation reads as something the author did
- [ ] `CVS.BLK.260.401.DSK` A Space notice level, with a per-conversation override of all, mentions, or mute; the choice stays on the owner’s devices
- [ ] `CVS.BLK.260.402.DSK` From a group conversation, send a note that only one other member can read, shown under the original message for those two; the two-person Space uses a UCAN grant
- [ ] `CVS.BLK.260.403.DSK` Words this device watches; another person’s message that contains one badges the conversation, and the list stays on this device
- [ ] `CVS.BLK.270.101.DSK` A meeting records when it happened, how long it ran, and who took part, and it opens three surfaces: notes, a separate summary, and a transcript of turns the writer can revise
- [ ] `SHL.SHR.230.201.DSK` An incoming two-person conversation can be accepted or declined, and a decline sticks; membership is a UCAN grant
- [ ] `AGT.CMD.210.204.DSK` Choose which of the owner’s devices runs scheduled agent work
- [ ] `AGT.CMD.210.205.DSK` Open an agent run’s effect trace and undo it (#141)
- [ ] `AGT.CMD.210.206.DSK` Background memory extracts facts, rolls them up, and lets them decay, then later conversations receive that memory
- [ ] `AGT.CMD.220.201.DSK` Schedules and event triggers are objects in the vault
- [ ] `AGT.CMD.220.202.DSK` Agent programs live in the vault, and editing one applies while the app stays open
- [ ] `AGT.PRF.110.405.DSK` Credentials stay on the host and are kept out of the prompt and the effect trace

## More to come

New IDs are added here first (📋), then promoted to Features after tests pass.

## Public site harvest

Status: **planned**. These rows come from public pages on `anytype.io` and `community.anytype.io`: the home page, pricing, FAQ, and the community news, release-note, feature-request, and bug categories. Earlier sections of this file are unchanged.

Each row is a Central behavior on Rust, Slint with Central's own components, the typed object database, SQLite, and Automerge. Sharing stays UCAN. Marketplace, pack, tool, plugin, and hub rows stay in the sections above.

Suggested sprint numbers start at 26 so they follow sprints 15–25 on the object-behavior harvest without editing that work. A behavior already listed in this file, or already proposed in that harvest, is not repeated here.

### Suggested sprint 26 — Writing

- [ ] `CVS.BLK.210.101.DSK` Word count for the open object
- [ ] `CVS.BLK.210.307.DSK` Drag blocks onto another object in the sidebar to move them there
- [ ] `CVS.BLK.210.308.DSK` Select, copy, cut, or quote text that spans blocks; pasted text stays text and keeps its line breaks
- [ ] `CVS.BLK.210.309.DSK` Block-select mode, separate from typing, so several blocks can be moved or styled together
- [ ] `CVS.BLK.210.319.DSK` Any block can be collapsed
- [ ] `CVS.BLK.210.320.DSK` Code blocks and inline code show the characters as typed, including markdown punctuation
- [ ] `CVS.BLK.170.102.DSK` Find on the page matches text inside collapsed toggles and opens those toggles
- [ ] `CVS.BLK.230.205.DSK` Columns wrap and unwrap two sibling blocks without losing their children
- [ ] `CVS.BLK.230.206.DSK` Pasting a link offers mention, bookmark, plain URL or plain text; the last choice is remembered
- [ ] `CVS.BLK.230.207.DSK` A date mention inserts a mark that opens the date object
- [ ] `CVS.BLK.230.208.DSK` Select several table cells to copy, clear, or color them; move between cells with the keyboard
- [ ] `CVS.BLK.230.209.DSK` A link card can show the description, the type, or a short content preview
- [ ] `CVS.BLK.230.101.DSK` Inline math also renders inside the table of contents and inside link titles
- [ ] `CVS.BLK.230.401.DSK` Opening a web address warns when the address looks unsafe
- [ ] `CVS.BLK.010.101.DSK` A table-of-contents rail beside the page, including jumps into collapsed sections
- [ ] `CVS.BLK.220.301.DSK` Table of contents rail jumps into collapsed sections
- [ ] `CVS.BLK.220.203.DSK` An inline query keeps the source name and rules in sync, while its views are a local copy
- [ ] `CVS.BLK.240.301.DSK` Inserting a local file creates a file object and an embed or link block on the page
- [ ] `CVS.BLK.240.302.DSK` A file already in the space can be inserted without duplicating bytes
- [ ] `CVS.BLK.240.303.DSK` Bookmark preview can be kept or skipped before the block is saved
- [ ] `CVS.BLK.240.304.DSK` Failed media or bookmark previews retry without losing the block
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
- [ ] `SHL.ENT.050.201.DSK` Mount the vault as a folder of objects on the desktop
- [ ] `SHL.ENT.050.202.AND` Expose the vault to the Android document picker, and attach a photo or video the user picks

### Suggested sprint 28 — Views and the property library

- [ ] `CVS.QRY.010.203.DSK` A new view starts as a copy of the current view's filters, sorts, and columns
- [ ] `CVS.QRY.110.206.DSK` Search inside the open view matches titles and body text
- [ ] `CVS.QRY.210.205.DSK` On a multi-value property, a batch edit can add or remove one value and leave the other values on each row as they are
- [ ] `CVS.QRY.220.204.DSK` Kanban cards can show the object cover
- [ ] `CVS.QRY.240.104.DSK` Play audio or video from a gallery card without opening the object
- [ ] `CVS.QRY.250.206.DSK` List rows show chosen properties beside or before the name, and those properties edit in place
- [ ] `CVS.QRY.260.202.DSK` Drag a card on the calendar to change its date property
- [ ] `CVS.QRY.260.203.DSK` Create an object on a chosen calendar day
- [ ] `CVS.QRY.270.202.DSK` An object with no links draws as an unlinked node <!-- sprint 47; not promoted pending Joshua review -->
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
- [x] `CVS.SCM.210.110.DSK` Space settings > Types & Properties > Object types lists User types first, then System types with a lock (epic #122)
- [x] `CVS.SCM.230.110.DSK` Space settings > Types & Properties > Properties lists User properties first, then System properties with a lock (epic #122)
- [x] `CVS.SCM.210.204.DSK` Edit-type sidebar saves layout (Basic, Profile, Action), header position (left, center, right), properties view (line, list) and width; System types refuse changes (epic #122)
- [x] `CVS.SCM.210.120.DSK` Layout preview canvas beside the edit-type sidebar follows layout, header position and properties view (epic #122)
- [x] `SHL.SET.070.016.DSK` Space settings window opened from the button beside the space name (`SHL.RAL.120.201.DSK`), with nav rows `SHL.SET.080.101.DSK` (epic #122)
- [ ] `CVS.BLK.150.201.DSK` Link two objects from the menu or the graph without inserting a block
- [ ] `SHL.TOP.120.201.DSK` Save the current search as a new or existing collection

### Suggested sprint 29 — Navigation, session, and chat

- [ ] `SHL.ENT.010.004.WEB` Browser shell for the same vault
- [ ] `SHL.ENT.040.201.DSK` After relaunch, restore the last space, open objects, scroll position, and an optional home that opens the last object
- [ ] `SHL.ENT.040.202.DSK` Object tabs: open, pin, reorder, middle-click, and drag a tab out into a new window; tabs return on relaunch
- [ ] `SHL.ENT.040.203.DSK` Show two objects side by side
- [ ] `SHL.ENT.060.001.MOB` Tablet layout and landscape, including sidebar bentos
- [ ] `SHL.DOK.210.202.DSK` Pin spaces to the top of the Dock and switch the first nine with a shortcut
- [ ] `SHL.DOK.240.101.DSK` Notification inbox, a dock badge, and alerts while the window is in the background
- [ ] `SHL.DOK.250.101.DSK` Vault contact book of profiles reachable across spaces
- [ ] `SHL.DOK.410.203.DSK` First launch opens a sandbox space that stays separate from spaces the user creates
- [ ] `SHL.RAL.210.102.DSK` The user can show empty sections, including the bin and types that have no objects yet
- [ ] `SHL.RAL.210.008.DSK` Per-member favorites that other members do not see, kept apart from shared pins
- [ ] `SHL.RAL.240.101.DSK` A cleanup list beside the bin suggests objects to review; dismissing a suggestion leaves the object in place
- [ ] `SHL.RAL.350.204.DSK` Turn the open object, or a drop onto the sidebar, into a bento
- [ ] `SHL.RAL.350.205.DSK` A bento can use a calendar, board, or gallery layout
- [ ] `SHL.RAL.350.206.DSK` A tree bento can hide icons
- [ ] `CVS.QRY.210.101.DSK` All-objects browser in the main canvas, with unlinked objects called out <!-- was SHL.SPC.260.101.DSK; #449, CNTRL-F-138 -->
- [ ] `SHL.RAL.210.006.DSK` Recently opened stays on this device; recently edited can include the whole space or only the current member
- [ ] `SHL.RAL.020.101.DSK` Optional three-pane layout that keeps a tree visible while editing
- [ ] `CVS.BLK.260.207.DSK` Pin a chat message, forward it, write a code block in the composer, and download one attachment or all of them
- [ ] `CVS.BLK.290.201.DSK` Discussion on an object, with replies, reactions, and attachments, kept apart from the space conversation

### Suggested sprint 30 — Settings and search

- [ ] `SHL.SET.210.203.DSK` Editor font, text size, and justification
- [ ] `SHL.SET.210.204.DSK` A switch that leaves typed characters as typed, with symbol substitution off
- [ ] `SHL.SET.210.205.DSK` Optional auto-hide of the sidebar when the pointer leaves it
- [ ] `SHL.SET.210.206.DSK` Date format, and which weekday starts the week
- [ ] `SHL.SET.220.204.DSK` Edit the display name and picture in settings; the profile object updates with them
- [ ] `SHL.SET.240.102.DSK` Storage used per space, with a warning as the budget fills
- [x] ~~`SHL.SET.240.202.DSK`~~ Retired (#1209): vault location is built into the app's data folder; existing custom-folder vaults copy-and-verify into it automatically on startup.
- [ ] `SHL.SET.240.203.DSK` Local-only switch asks for confirmation and explains that other devices meet on the local network
- [ ] `SHL.SET.250.202.DSK` Numeric app PIN kept in the OS key store and required again after reboot
- [ ] `SHL.SET.270.201.DSK` In-app notice that a new version is available, including a download before the vault is unlocked
- [ ] `SHL.SET.800.301.DSK` Custom shortcuts, with a prompt when two actions claim the same keys; system shortcuts stay fixed
- [ ] `SHL.SET.500.801.DSK` Reduce motion, follow the OS text scale, and a higher-contrast option
- [ ] `SHL.SET.800.801.DSK` Interface language, including right-to-left layout
- [ ] `SHL.TOP.120.105.DSK` Search matches a partial word and non-Latin text in the body, in properties, in tags, and inside collapsed toggles; results can be filtered by type or property, and search can open a settings screen
- [ ] `SHL.SET.230.202.DSK` A local key can perform the same object, view, chat, and bento actions the shell can in the spaces it is granted

### Suggested sprint 31 — Sharing expressed as UCAN

- [ ] `ENG.MBR.220.202.COR` The holder of a space root capability can hand that root to another member
- [ ] `ENG.MBR.230.202.COR` Removing a member offers an export of that space, then drops their access even if the space was open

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
- [ ] `AGT.PRF.210.503.DSK` In spaces the user invites it to, the assistant can create objects and apply bulk property edits; the user chooses a local model or a remote one

## After alpha: marketplace type and property packs

Status: **planned, after alpha.** The core release stays as light as possible. Anything a person might not need is classed `pack` in [`docs/types-and-properties/types.md`](types-and-properties/types.md) and [`docs/types-and-properties/properties.md`](types-and-properties/properties.md), with a suggested pack, and arrives through the marketplace instead of the default install. This section adds only the install behavior; the marketplace itself stays in the `MKT` rows above.

- [ ] `EXT.MKT.212.202.DSK` Quick-add pack: install a bundle of types and properties for a use case in one step, reusing any the Space already has instead of adding duplicates <!-- issue #138; tests: ext_mkt_212_202_* in crates/installed-surfaces and apps/central-shell; first pack: packs/pack-media-library; not promoted pending Powerline review -->
- [ ] `EXT.MKT.212.203.DSK` A tool lists the type and property packs it depends on, and installing the tool offers to install them first <!-- issue #217; tests: ext_mkt_212_203_* in crates/installed-surfaces and apps/central-shell; plugins name packs in plugin.toml [requires] packs; first pack: packs/pack-freelance-ops; first plugin dependency waits on plugins/tempo (CNTRL-F-049); not promoted pending Powerline review -->
