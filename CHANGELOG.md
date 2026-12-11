# Changelog

All notable changes to Central are recorded here, newest first. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

- Build stamps (`vYY.MM.DDbX`) and the public SemVer line are defined in
  [`docs/versioning/versioning.md`](docs/versioning/versioning.md).
- UI kit component versions have their own log:
  [`docs/versioning/ui-kit-changelog.md`](docs/versioning/ui-kit-changelog.md).
- **Agents:** read [`docs/status/current-focus.md`](docs/status/current-focus.md)
  before starting work. It says what is in flight and what not to overwrite.

Every entry names its pull request or branch. "Open" means not merged into
`staging` when the entry was written; check the PR for its current state.

## [Unreleased]

### Added

- **Note as sole base text type (no Page type) and New object row menu**
  (`CNTRL-F-034` / #196, branch `antigrav/cntrl-f-034-note-base-type`, open):
  removed the Page type from `catalog.rs` and `SYSTEM_TYPE_KEYS`; Note (`note`)
  is a User default type with Basic layout and the Space default fallback;
  `resolve_type_from_key` maps `page`, `note`, and `page / note` to
  `ObjectType::Note`; `reconcile_schema_tiers` idempotently renames legacy
  "Page / Note" to "Note" / "Notes", moves any `ObjectType::Page` objects to
  `ObjectType::Note`, and bins any `"page"` type object; `bin_type_object`
  refuses the Space default type with `VaultError::DefaultTypeInUse`; retired
  the Sprint 23 wiki UI panels (`SHL.SPC.260.201`/`301`); and added the New
  object menu row "⋯" menu (`SHL.SPC.420.101.DSK`) with **Set as default**
  (`SHL.SPC.420.201.DSK`) and **Open type** (`SHL.SPC.420.202.DSK`).
- **System properties and unified catalog seeding** (`CNTRL-F-031` / #193, branch
  `antigrav/cntrl-f-031-system-properties`): added all 47 Alpha property seeds
  to `crates/db-core/src/catalog.rs` matching `docs/content-model/properties.md`,
  deleted the three legacy property seed lists (`SYSTEM_PROPERTY_SPECS`,
  `central_system_properties` / `CENTRAL_SYSTEM_PROPERTY_NAMES`,
  `seed_default_space_properties`), derived `is_system_property_key` from the
  catalog, added `hidden` flag filtering for 17 internal plumbing System
  properties, added System property rename and legacy alias merging
  (`created`/`modified`/`modified_by`/`last_opened`) in `reconcile_schema_tiers`,
  recoded colliding Sprint 35 engine rows `ENG.VLT.320.202`–`204` →
  `390.208`–`210`, and added 41 catalog tests in `eng_vlt_320_catalog.rs`.
- **System types and unified new-Space seed** (`CNTRL-F-030` / #192, branch
  `antigrav/cntrl-f-030-system-types`): added canonical `crates/db-core/src/catalog.rs`
  for the 14 Alpha type objects matching `docs/content-model/types.md`, unified
  `seed_fresh_vault` and `create_space` on `install_central_seed_library`, added
  `ensure_type_object` for on-demand pack/later types (Agent, Invoice,
  Transaction), stored `hidden` flag on meta System types (filtered from New
  object, sidebar, and Space settings), recoded colliding Sprint 35 engine rows
  `ENG.VLT.310.202`–`206` → `390.203`–`207`, and added 12 catalog tests in
  `eng_vlt_310_catalog.rs`.
- **Agent provider layer MVP** (`CNTRL-F-014` / #140): unified `AgentProvider` /
  `ProviderRegistry` in `extensions/ai-hub/src/agent/` with cloud presets
  (OpenAI, Anthropic, Gemini, xAI, OpenRouter, Together, Fireworks, Groq,
  Mistral, Cohere, Perplexity, DeepSeek, Azure OpenAI, Hugging Face), local
  runtimes (Ollama, llama.cpp, LM Studio), and a plugin SDK runtime seam.
- **A note's header: Description switch and Up, X, Library** (`CNTRL-F-035` /
  #198, branch `claude/issue-198-27eee5`, open). The editing type sidebar has a
  Description Show / Hide switch (`SHL.RSB.320.205.DSK`, proposed); hiding keeps
  each object's text. Notes get Up, X and Library properties in their header
  (`ENG.VLT.320.284`–`286.COR`, proposed), seeded in new spaces and added once to
  existing vaults, and the featured row shows the type's Header properties after
  the type (`CVS.BLK.120.103.DSK`, proposed). Their class (default, pack, or Up as
  Parent from #196) waits on the owner.

### Fixed

- **Channel rail width docs match code** (`CNTRL-B-004` / #127,
  [#188](https://github.com/PoweredUpLabs/Central/pull/188)). Token mapping
  and current-focus now say 200 / 64 / 0 for the channel sidebar and 200 / 0
  for widgets, matching `design-tokens.slint`.

### Changed

- **Slint `material-dark` build style removed** (`CNTRL-T-004`).
  `apps/central-shell/build.rs` now uses `fluent-dark`, because
  `ui/sprint-21-editor.slint` imports `Palette` from `std-widgets` and an unset
  style would follow the OS light/dark theme. Follows #77, which left that leftover on purpose
  (branch `cursor/cntrl-t-004-remove-material-dark-cf2b`,
  issue [#124](https://github.com/PoweredUpLabs/Central/issues/124)).
- **App version is now `0.0.2`** (Powerline's choice). The Cargo workspace,
  `central --version`, the status bar and Settings show `0.0.2`; release names
  keep the date stamp, so build `v26.12.03b3` carries `0.0.2`.
- **Versioning doc defines both numbers** (`docs/versioning/versioning.md` §0):
  the date stamp (`vYY.MM.DDbN`) is the release tag and file name; SemVer
  (`0.0.2`) is the app's own version shown inside the app.

### In review (open pull requests, top priority, do not redo)

- **Properties panel, block views and editor primitives in Slint, with Dewey
  codes** ([#72](https://github.com/PoweredUpLabs/Central/pull/72), branch
  `claude/slint-properties-panel-9fxf84`, opened against `main`). Adds
  `ui/inspector.slint` (ObjectInspector, 320px, Properties /
  History tabs; the Relations tab was folded into Properties later), `ui/blocks.slint` (BlockView: paragraph, heading, to-do, code,
  callout, hover gutter), `ui/primitives.slint` and `ui/editor-layout.slint`
  (EditorLayoutPreview), exported from `central.slint` but not yet mounted in
  the shell. New tokens `layout-inspector-width`,
  `layout-editor-content-width`, `color-accent-primary-soft`. Puts Dewey v4
  codes in `accessible-label` on the new controls and on the older shell
  controls that had plain labels, told apart by `accessible-value`. Adds the test helper
  `tests/support/dewey_select.rs` and proposes codes for nine uncoded controls
  in `docs/taxonomy/dewey-proposed.md`. At the time of writing it was being
  brought up to date with `staging` (not yet confirmed on GitHub).
- **SemVer for public releases** ([#76](https://github.com/PoweredUpLabs/Central/pull/76),
  draft, branch `claude/project-thread-w5hdly`). New §1b in
  `docs/versioning/versioning.md`: public releases use `MAJOR.MINOR.PATCH`
  from `0.1.0`; each batch stamp maps to a pre-release such as
  `0.1.0-nightly.20261203.1`; candidates use `-rc.N`. The
  `design-tokens.slint` header now points at the Figma file "Central — Screens
  & Workflows (Dewey v4)" and its `CentralTokens` collection. Lists three
  follow-ups (release script, update-notice ordering, PKGBUILD `epoch=1`).
- **Material Design removed** ([#77](https://github.com/PoweredUpLabs/Central/pull/77),
  merged 2026-12-03, branch `claude/project-thread-7opxyb`). About 45 mentions
  in 33 files reworded or renamed: `docs/rules/material-design.md` becomes
  `docs/rules/design-system.md`; `MATERIAL_DARK_*` / `material_dark()` become
  `CENTRAL_DARK_*` / `central_dark()`; `material-dark-*` tokens become
  `central-dark-*`; two tests renamed. Adds a work-tracking rule to
  `docs/rules/agent-mandate.md` (New task template plus the Central tag).
  The leftover Slint `material-dark` build style is removed in `CNTRL-T-004`.
  Still left on purpose: the 17 placeholder Material Symbols icons
  (`CNTRL-T-005`), and two Material comments that #72 adds.
- **`architecture.md` moved into `docs/`.** The architecture doc is
  [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md). Design-process guides are in
  `Design/design-process/`.

### Added

- `scripts/release.sh` and a manual-only *Central release (draft)* workflow
  that put every versioned build in a draft GitHub Release with the full set
  of files (pacman package, tarball, binary, `SHA256SUMS`, Windows exe from
  Actions). `docs/releases.md` explains where releases live and how to cut,
  install and test one
  ([#74](https://github.com/PoweredUpLabs/Central/pull/74), merged).
- Design-process guides, now in `Design/design-process/`: rewritten design gates,
  plus `labeling.md`, `screen-inventory.md`, `token-mapping.md`, `findings.md`
  and a README that names the Figma file and the source-of-truth order
  ([#75](https://github.com/PoweredUpLabs/Central/pull/75), merged).
- This changelog and the agent handoff note
  [`docs/status/current-focus.md`](docs/status/current-focus.md).

### Changed

- **Properties supersede relations.** Code, UI text, Dewey titles, docs and the
  agent rules now say "property" only. `PropertyValue::Relation` /
  `PropertyKind::Relation` become `Object`, the UI type "relation" becomes
  "object", the inspector's Relations tab is folded into Properties, and the
  `relations` index table becomes `property_links` (migration 5901; older
  builds will refuse an upgraded vault). Older vaults still load: serde
  aliases and legacy tokens read the old names
  (branch `claude/project-thread-zebedj`).
- The Linux release workflow no longer runs on pushed tags and no longer
  publishes on its own; publishing a draft creates its tag
  ([#74](https://github.com/PoweredUpLabs/Central/pull/74), merged).
- `.gitignore` ignores local `releases/` build output
  ([#73](https://github.com/PoweredUpLabs/Central/pull/73), merged).

### Builds

- `v26.12.03b1`: draft GitHub Release built on Deandra from `staging` at
  `6159768` (after #73, #74, #75). Linux files only; not published.
- `v26.12.02b3`: draft re-uploaded with the missing tarball. Not published.
- `v26.12.03b2` is planned once #72 and #76 are merged.

### Design files (outside this repo)

Figma work from the same day. Listed here so code agents know it exists; the
details are in [`docs/status/current-focus.md`](docs/status/current-focus.md).

- "Central — Screens & Workflows (Dewey v4)" is the working file. Its
  Dev / Staging page now holds the vault login and setup screens
  `SHL.SET.010`–`SHL.SET.060` (`.DSK`), the Settings window pages
  `SHL.SET.070.001`–`070.010` and the Set a PIN dialog `SHL.SET.410.001`.
  Page 4, "Merged from older files", holds 12 Anytype-style menus, three
  shadow styles and three MVP screens carried over from older files.
- The two older files, "Central — v4 Dewey Wireframes" and "Central — Anytype
  / Sovereign OS Design System", are retired; Powerline is deleting them.
- A "Central — Team Library" Figma file (components, colours, text styles,
  icons) is being built.
- The new `SHL.SET` codes still need rows in `docs/taxonomy/` after the
  `staging` merge.
