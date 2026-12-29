# Current focus — read this before you start

> Handoff for any agent or person joining Central work. Last updated
> 2026-12-28 (America/Denver), against `staging` at `41d57f3` (#1039). Update
> this file when the focus changes, and add what you did to
> [`CHANGELOG.md`](../../CHANGELOG.md). Issue handoff comments are newer than
> this file and win when they disagree.

## 1. Goal

Clear the MVP and GUI project boards: finish the Slint UI in
`apps/central-shell/ui` to match Figma, and encrypt the vault at rest. Testing
follows on `staging` (manual test blocks are in #159).

Merge rules for this push are in [`AGENTS.md`](../../AGENTS.md).

## 2. In flight

### Recently merged into `staging`

- Left and right side rails: #1030, #1032.
- Vault encryption: new vaults (#1026), existing vaults migrate on open
  (#1029), files and change payloads sealed with AES-256-GCM (#1031).
- Lock on reopen (#1018) and the Vault Entry paths (#1016).
- Two `central-shell` repo checks fixed (#1039).

### Open pull requests — do not redo

| PR | What it holds | State |
|----|---------------|-------|
| [#1033](https://github.com/PoweredUpLabs/Central/pull/1033) | Sign out dialog (`CNTRL-F-304`) | Open |
| [#1034](https://github.com/PoweredUpLabs/Central/pull/1034) | Left rail Pinned block, Saved views hidden (`CNTRL-F-067`) | Open |
| [#1036](https://github.com/PoweredUpLabs/Central/pull/1036) | Favorites section heading code (`SHL.RAL.210.012`) | Open |
| [#1037](https://github.com/PoweredUpLabs/Central/pull/1037), [#1038](https://github.com/PoweredUpLabs/Central/pull/1038) | Vault encryption: JSON side files, thumbnails, temp files, backups (`CNTRL-B-027`) | Open |
| [#1035](https://github.com/PoweredUpLabs/Central/pull/1035) | ACP adapter, outside MCP client, tool loop (Rust core of #328, `CNTRL-F-016`) | Open, waiting on Powerline |
| [#326](https://github.com/PoweredUpLabs/Central/pull/326) | Plugin widget seam, wake timers, notices, default install (`CNTRL-F-060`) | Parked; brought up to date with `staging` 2026-12-28, waiting on Powerline |
| [#328](https://github.com/PoweredUpLabs/Central/pull/328) | Core moved to #1035. Still only here: Outside tools card, grant storage on the Agent, outside-servers setting | Parked |
| [#289](https://github.com/PoweredUpLabs/Central/pull/289) | Copy of CI workflows onto `main` | Parked; no longer needed since `staging` became the default branch |
| [#260](https://github.com/PoweredUpLabs/Central/pull/260) | Older Actions rework and shell test fixes | Parked draft, conflicts widely |

"Parked" means a comment on the PR holds it until the GUI design pass and
component rebuild. Don't merge or close those without Powerline.

### Next, by handoff

| Area | Next | Handoff on |
|------|------|------------|
| Shell / UI | Rest of the left rail (header buttons and menus, default types, space menu, Manage sections), new-object and context menus, then central menu, start menu, property format change, type header | #857 |
| Vault encryption | Seal thumbnails, JSON side files, import temp files and backups; re-seal old data; rework key storage | #1022 |
| App lock | Check an open popup can't stay above the idle auto-lock; "Forget key on this device" has no UI | #553 |
| Vault Entry | Default Getting Started note (#1003); click through the Friends and Community paths | #377 |
| Settings | After the Team Library is published: point screens at library masters, add `080.007` to `dewey.md` | #1028 |

### Waiting on Powerline

- Publish the Figma Team Library; the Settings pass is paused until then (#1028).
- Approve the settings page contents, keep or delete the archived screens, and
  pick the sidebar for Object types and Properties (#1028).
- Vault entry background: Figma `#121214` or the app's `#18181B` (#857 log).
- The parked PRs above.

## 3. Checks and known failures

- GitHub Actions is turned off for the repository, so the workflows in
  `.github/workflows/` don't run. Run checks locally and paste the summary
  lines into the PR.
- `cargo test -p central-shell --test shl --test smoke` on `00b8b9c`, run in a
  sandbox with no display: `smoke` is clean after #1039. In `shl`, four rail
  tests fail (`shl_ral_020_001_widgets_sidebar_anytype_layout`,
  `shl_ral_dashboard_openers`, `shl_ral_240_001_bin_page`,
  `shl_ral_320_204_full_width`). `shl_ent_080_203` and `shl_ent_090_202` also
  failed, on a socket permission and a missing clipboard, so re-run those two
  outside a sandbox. The other test targets were not run; issue comments count
  about 37 failures across `central-shell`.
- Also failing on `staging`: `cargo test -p central-plugin-ai` targets `agt`
  (the harness panics when run with no test name) and `agt_run_110_201`.
- Logged in #159: `shl_set_240_202_unsafe_folders_are_refused` (`db-core`, on
  Linux) and `eng_srv_040_205_client_config_round_trip` (`server-node`).

## 4. Where each source of truth lives

| Concern | Where |
|---------|-------|
| Agent rules | [`AGENTS.md`](../../AGENTS.md), [`docs/rules/agent-guide.md`](../rules/agent-guide.md) |
| Product architecture | [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md) |
| Design system | [`docs/rules/design-system.md`](../rules/design-system.md) |
| Figma to Slint | [`docs/design/figma-to-slint-pipeline.md`](../design/figma-to-slint-pipeline.md) |
| Dewey registry | [`docs/taxonomy/dewey.md`](../taxonomy/dewey.md) |
| Slint UI and tokens | `apps/central-shell/ui/`, `design-tokens.slint` (`CentralTokens`) |
| Versioning and releases | [`docs/versioning/versioning.md`](../versioning/versioning.md), [`docs/releases.md`](../releases.md) |
| Task board | GitHub Projects "Central"; issue labels show who has what |
| Change history | [`CHANGELOG.md`](../../CHANGELOG.md) |
