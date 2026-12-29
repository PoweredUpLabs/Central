# Current focus — read this before you start

> Handoff for any agent or person joining Central work. Last updated
> 2026-12-12 (UTC). Update this file when the focus changes, and
> add what you did to [`CHANGELOG.md`](../../CHANGELOG.md).
>
> Statements marked **(chat)** come from Powerline's decisions in the project
> chat on 2026-12-03 and are not yet written anywhere else in this repo.
> Statements marked **(unconfirmed)** could not be checked on GitHub when this
> was written.

## 1. Goal alignment

Top priority, in this order:

1. **The Slint UI** in `apps/central-shell/ui`: the editor, properties panel,
   shell controls and their Dewey codes.
2. **The Figma design docs**: the working Figma file and the coming team
   library, which the Slint UI is built from.
3. **The user-interface changes** that follow from both: own component
   library and icons, Anytype-like look, Dewey v4 codes everywhere.

The aim right now is a staging test build Powerline can install and look at
(next stamp: `v26.12.03b2`).

**Build on this work. Do not overwrite it.** Before you change a file, check
whether one of the open PRs below already changes it, and branch from that
work or wait for it to merge.

## 2. Where things were left

**2026-12-26:** CNTRL-T-067 (#768, Grokbot, draft PR #769): Dewey **3.0.0** — **`SHL.CRL`** module (`SHL.CXR`/`SHL.RSB` code pass), `docs/types-and-properties/`, Bundle 1 Buttons + audit docs. Further audit codes still **(proposed)** until promoted.

**2026-12-12:** CNTRL-T-040 (#368, Grokbot, branch `grok/cntrl-t-040-central-agent-rename`): user-facing rename of the built-in AI agent from Pepper to Central agent / Central Agent, and global command surface labels to **Agent CC**, in shell and AI plugin UI, docs (`dewey.md` / `dewey-proposed.md` **0.2.1** PATCH per Powerline), Design notes, and comments. Code identifiers left unchanged for Powerline (#368).

**2026-12-12:** CNTRL-F-081 (#351, Grokbot, PR #357): shared `VaultKeyField` with word-bar blur preview, eye reveal and copy on vault key entry, display and Settings verification.

**2026-12-12:** CNTRL-F-080 (#350, Grokbot): vault key stored in the OS credential manager (merged on `staging`).

**2026-12-12:** CNTRL-F-019 (#145, Grokbot) Part A (`grok/issue-145-scheduled-runs`): Schedule and Trigger
types, scheduler loop in `plugins/ai/src/agent/schedule.rs`, Agent CC Schedules and device picker UI.
**2026-12-12:** CNTRL-F-019 (#145, Grokbot) Part B (`grok/issue-145-scheduled-runs-partb`): `POST /v1/agent/ask`
on `apps/server-node`, `central-node agent ask`, phone grantee in the AI plugin. Desktop Iroh
listener connects when Central opens an agent-ask stream to the node (no new desktop HTTP port).

**2026-12-12:** CNTRL-F-017 (#143, Grokbot, `grok/issue-143-hub-dashboard`) lands Agent Hub delegation:
`delegate` MCP tool, hub dispatcher, Agent CC cards and Slint tests in `plugins/ai/`.

**2026-12-12:** CNTRL-F-015 (#141) part 2 (Grokbot, `grok/issue-141-part2-screens`) lands the
Agent Hub safety Slint screens on `plugins/ai/ui/agt/` (approval card, Waiting on you, Stop all,
run trace, Tool grants picker). Part 1 (policy, runs, Undo) merged as PR #325.

**2026-12-11:** F-028 phase 4 (#298 / CNTRL-F-055) adds MCP `EffectClass` on plugin tools and
exposes registry tools on the AI plugin MCP server. Phase 3 (#297 / CNTRL-F-054) moved
`agent-pepper` and `memory-vector` into `plugins/ai`. Unblocks Agent Hub (#141) and type
relocation (#299).

### Earlier snapshot (2026-12-03)

**Later on 2026-12-03:** #72, #76, #77, #78, #79, #80, #81 and #82 are merged into
`staging`, and the architecture doc is now [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).
The table below shows the state before those merges; its follow-ups still stand.

### Open pull requests — do not redo or revert

| PR | Branch | Base | State | What it holds |
|----|--------|------|-------|---------------|
| [#72](https://github.com/PoweredUpLabs/Central/pull/72) | `claude/slint-properties-panel-9fxf84` | `main` | Open, ready for review | ObjectInspector (properties panel), BlockView, editor primitives, EditorLayoutPreview; Dewey codes on new and older shell controls; `tests/support/dewey_select.rs`; proposed codes in `docs/taxonomy/dewey-proposed.md`. Being brought up to date with `staging` **(unconfirmed)**. |
| [#76](https://github.com/PoweredUpLabs/Central/pull/76) | `claude/project-thread-w5hdly` | `staging` | Draft | SemVer for public releases (§1b of `docs/versioning/versioning.md`); `design-tokens.slint` header points at the Dewey v4 Figma file. |
| [#77](https://github.com/PoweredUpLabs/Central/pull/77) | `claude/project-thread-7opxyb` | `staging` | Merged 2026-12-03 | Material Design removed from code and docs; `docs/rules/design-system.md`; work-tracking rule in `docs/rules/agent-mandate.md`. |
| Link fix (no number yet) | on Deandra | `staging` | Landed as `docs/ARCHITECTURE.md` | The architecture doc lives at `docs/ARCHITECTURE.md`. Design-process guides live in `Design/design-process/`. |

Merged into `staging` on 2026-12-03: #73 (ignore `releases/`), #74 (draft
GitHub Releases, `scripts/release.sh`, `docs/releases.md`), #75
(design-process guides). See [`CHANGELOG.md`](../../CHANGELOG.md).

### Known follow-ups (left on purpose by those PRs)

- #72: rail width closed (`CNTRL-B-004` / #127 /
  [#188](https://github.com/PoweredUpLabs/Central/pull/188)). Code, docs and
  tests are 200 / 64 / 0 for the channel sidebar and 200 / 0 for widgets.
  Figma Staging page token is owner-only. The nine proposed Dewey codes need
  Powerline's approval before the controls change.
- #76: `scripts/release.sh` can't cut `vX.Y.Z` yet; the update notice ignores
  pre-release ordering; PKGBUILDs need `epoch=1`.
- #77: the Slint `material-dark` build style is gone (`CNTRL-T-004` switched
  `apps/central-shell/build.rs` to `fluent-dark`). Shell `ui/icons` use Material
  Symbols Outlined (`CNTRL-F-085`); Lucide originals are archived under
  `ui/icons/archived-lucide/`. Figma export (`CNTRL-T-005`) may still replace
  individual glyphs later.
- `Design/design-process/README.md` still describes page 2 of the Figma file as
  empty and doesn't list page 4 or the team library. Fix it after #72 and #77
  merge.

### Builds

- `v26.12.03b1` and `v26.12.02b3` are draft GitHub Releases (Linux only), not
  published. `v26.12.03b2` comes after #72 and #76 merge.
- GitHub Actions is blocked by a billing problem, so PR checks don't start.
  **Local checks on Deandra stand in for Actions** (`cargo test`, clippy, fmt),
  with results posted on each PR **(chat)**. `staging` does not require
  GitHub's checks to merge. The Windows build needs Actions and is on hold.

## 3. Figma — do not overwrite

| File | Status | Notes |
|------|--------|-------|
| **Central — Screens & Workflows (Dewey v4)** <https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu> | Working file, source for Slint | Page 1 Production, page 2 Dev / Staging, page 3 Components, page 4 "Merged from older files". |
| **Central — Team Library** | Being built **(chat)** | Shared components, colours (mostly black, grey and white), text styles (header, subheader, title, body), icons, collapsible toggle headings. Not published yet. |
| Central — v4 Dewey Wireframes | Retired | Powerline is deleting it **(chat)**. Do not use. |
| Central — Anytype / Sovereign OS Design System | Retired | Powerline is deleting it **(chat)**. Replaced by `CentralTokens`. |

Screens on the working file that new work must keep:

- **Vault login and setup** (Dev / Staging): `SHL.SET.010` Vault welcome,
  `020` Your vault key, `030` Make it yours, `040` Setting up your vault,
  `050` Open a vault with its key, `060` Unlock with PIN (all `.DSK`).
- **Settings window** `SHL.SET.070.001`–`SHL.SET.070.010` (`.DSK`): Security,
  Identity, Appearance, Editor, Language & region, Vault & storage, Devices,
  API keys, Shortcuts & help, Updates.
- **Set a PIN dialog** `SHL.SET.410.001.DSK`.
- **Page 4 "Merged from older files"**: 12 Anytype-style menus, three
  `Central/shadow-*` effect styles, and the screens
  `CVS.QRY.110.204.DSK`, `CVS.BLK.240.303.DSK`, `SHL.RAL.350.201.DSK`.

These `SHL.SET` codes are in Figma only. They still need rows in
`docs/taxonomy/` once #72 is merged; don't reuse them for anything else. Some
sample data on the Settings screens (device names, API key names, storage
sizes) is made up.

## 4. Decisions to follow

| Decision | Source |
|----------|--------|
| Shell icons: Material **Symbols** Outlined (glyphs only), not Material 3 / MUI / Material Web. Lucide archived under `ui/icons/archived-lucide/` (revoked 2026-12-12). Central still builds its own Slint components and Figma library. | CNTRL-F-085 / PR #374, [`docs/rules/design-system.md`](../rules/design-system.md) |
| The GUI looks like Anytype (dark, quiet, object-first). | `Design/design-process/README.md` |
| Every component, page, feature, Slint control and Figma layer carries its Dewey v4 code, so breakages can be found by code. Nobody invents a code; uncoded items are marked `UNCODED · …` and go to `Design/design-process/findings.md`. | **(chat)**, `Design/design-process/README.md`, `Design/design-process/labeling.md` |
| Source-of-truth order: GitHub docs, then Figma, then Slint. | `Design/design-process/README.md` |
| Vault key: 12 words, used once to sign a device in to a vault, which then stays signed in. It must be stored offline (text file or password manager). If lost, the vault can't be recovered by anyone. | **(chat)**, Figma screens `SHL.SET.020`, `050` |
| The app lock (PIN or password) is optional and off by default. Vault entry offers it (Add login security) and Settings can turn it on. When on, Central opens locked; the vault key is the way back from a forgotten one. | **(chat)**, Figma `SHL.SET.060`, `070.001`, `410.001` |
| Chat, sites, members, multiplayer and the Windows build are off the MVP but stay on the roadmap. | **(chat)** |
| Work items go on Powerline's "Central Development Feature Map / Roadmap" board in their Anytype main workspace, using the **New task** template and the **Central** tag. | **(chat)**; the template and tag rule is in #77's `agent-mandate.md` change |
| Public releases use SemVer from `0.1.0`; batch builds are nightly pre-releases. | #76 |
| Local checks on Deandra replace GitHub Actions while billing is blocked. | **(chat)** |

## 5. Where each source of truth lives

| Concern | Where |
|---------|-------|
| Product architecture | [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md) |
| Agent rules | [`docs/rules/agent-mandate.md`](../rules/agent-mandate.md) |
| Design system rule | [`docs/rules/design-system.md`](../rules/design-system.md) |
| Dewey v4 registry | [`docs/taxonomy/dewey.md`](../taxonomy/dewey.md) and `docs/taxonomy/v4-*.yaml` |
| Roadmap and sprint plan | [`docs/roadmap.md`](../roadmap.md), [`docs/sprint-plan.md`](../sprint-plan.md) |
| Design process (Figma ↔ Dewey ↔ Slint) | [`Design/design-process/`](../../Design/design-process/) |
| Versioning and releases | [`docs/versioning/versioning.md`](../versioning/versioning.md), [`docs/releases.md`](../releases.md) |
| UI kit versions | [`docs/versioning/ui-kit-changelog.md`](../versioning/ui-kit-changelog.md) |
| Slint UI and tokens | `apps/central-shell/ui/`, `design-tokens.slint` (`CentralTokens`) |
| Change history | [`CHANGELOG.md`](../../CHANGELOG.md) |
| Figma | Section 3 above |
| Task board | Anytype, section 4 above (not in this repo) |

## 6. Before you start

1. Read this file, [`CHANGELOG.md`](../../CHANGELOG.md) and the open PRs.
2. Branch from `staging` (or from an open PR's branch if your work depends on
   it). Don't force-push or rebase someone else's branch.
3. Keep Dewey codes on everything you add; follow the design gates.
4. When you finish, add an entry under `[Unreleased]` in `CHANGELOG.md` with
   your PR, and update sections 2 and 3 here if you changed what's in flight.
