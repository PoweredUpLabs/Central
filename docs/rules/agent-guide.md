# Agent guide

The detail behind [`AGENTS.md`](../../AGENTS.md), which holds only the rules every agent
needs on every task. Read the section your task needs, not the whole file. Section
numbers are the ones `AGENTS.md` used before CNTRL-T-052.

## 1. What Central is

Central is a local-first personal hub ("everything and everything else" PKM).
One app and one vault on hardware the owner controls replace outside apps
(Anytype, budgeting, CRM, invoicing, mail, calendar). It looks and feels like
Anytype: dark, quiet, object-first. Everything is an **object** in a **space**,
typed by a **type**, with **properties**, shown through **views**, extended by
**packs**, **tools**, **connectors** and **plugins**.

- **Rust only.** One Cargo workspace. No TypeScript, Node, Python daemons,
  Electron, WebView or Flutter in the product.
- **Slint** for all UI (desktop now, WebAssembly later), with Central's own
  components and icons. **Material Symbols Outlined** are allowed for shell UI
  SVGs (revoked 2026-12-12, Joshua Paroline); that is not Material 3 / Material
  You as a component kit. No `std-widgets` in new UI, no second UI kit
  ([`docs/rules/design-system.md`](design-system.md)).
- **AI is optional.** All AI lives in the optional plugin crate
  `extensions/ai-hub` (feature `ai`, #187). Nothing AI goes into core.
- **Light core.** New types and properties default to `pack`, not core.

Deeper reading: [`docs/developers/README.md`](../developers/README.md)
(developer guide), [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md) (stack,
data model, guardrails; wins over the guide).

## 2. Before you start

1. `git fetch` first, then branch from the current batch branch (or from an open
   PR's branch if your work depends on it).
2. Read [`docs/status/current-focus.md`](../status/current-focus.md) and the
   top of [`CHANGELOG.md`](../../CHANGELOG.md), then list open PRs. If an open PR
   already changes the file you need, build on it or wait; don't redo it.
3. Read the issue. A To Do issue follows
   [`docs/templates/work-item.md`](../templates/work-item.md) and should be
   finishable from the issue alone. Its `## Dewey` block lists the codes you touch.
4. Find code by Dewey code: `git grep "CVS.BLK.140.003"` (section 6).

## 3. Repo map

| Path | Purpose | Start at |
|---|---|---|
| `apps/central-shell` | Desktop app. Slint UI in `ui/`, Rust that drives it in `src/` | `src/main.rs`, `src/lib.rs`, `ui/central.slint`, `ui/shell.slint` |
| `apps/central-shell/ui/design-tokens.slint` | `CentralTokens`: the only source of colours, sizes, type | — |
| `apps/central-shell/ui/{rsb,topbar,sidebar,views,editor,settings,…}` | UI by area (`rsb` = right sidebar) | — |
| `apps/server-node` | Headless sync node for a NAS or Docker (sealed store, iroh peer, HTTP) | `src/main.rs`, `Dockerfile` |
| `crates/db-core` | Vault, objects, types, properties, queries (SQLite index + Automerge docs). Also holds the repo-wide `dev_ops_*` gate tests | `src/lib.rs`, `src/schema/`, `tests/` |
| `crates/ui-bridge` | Turns vault data into Slint models | `src/lib.rs`, `src/contracts.rs` |
| `crates/editor-block` | Block editor model | `src/lib.rs` |
| `crates/storage-cas` | BLAKE3 content-addressed file storage | `src/lib.rs` |
| `crates/db-sync` | iroh P2P sync, UCAN share grants | `src/lib.rs` |
| `crates/ext-runtime` | Plugin host (Wasm via wasmtime, or native IPC) | `src/lib.rs` |
| `crates/plugin-sdk` | `central-plugin-sdk`: manifest, tiers, seams, registry | [`README.md`](../../crates/plugin-sdk/README.md) |
| `crates/installed-surfaces` | First-party pack, plugin and hub surfaces | `src/lib.rs` |
| `crates/local-api` | Loopback HTTP API (the MCP server mounts here from `ai-hub`) | `src/lib.rs` |
| `crates/vault-keys` | Vault key hierarchy (12-word vault key, device keys) | `src/lib.rs` |
| `plugins/ai` | Optional AI plugin: Central agent router, vector memory, MCP, voice (`central-plugin-ai`, feature `plugin-ai`) | [`plugins/ai/README.md`](../../plugins/ai/README.md) |
| `plugins/hello` | Example plugin; fills every seam once; not in release | `plugin.toml`, `src/lib.rs` |
| `extensions/` | `tool-*` in-app tools, `conn-*` connectors, `hw-*` hardware, `ai-hub` | — |
| `packs/` | Installable packs of types, views, templates | — |
| `docs/` | Governance, taxonomy, roadmap, tests ([`docs/README.md`](../README.md)) | — |
| `Design/design-process/` | Figma ↔ Dewey ↔ Slint process, findings | [`README.md`](../../Design/design-process/README.md) |
| `packaging/`, `scripts/release.sh` | Arch, Linux, Docker, other packaging; release builds | [`docs/releases.md`](../releases.md) |

`docs/taxonomy/v4-modules.yaml` gives the `localPath` for each Dewey module.

## 4. Build, run, test

Toolchain is pinned in `rust-toolchain.toml` (1.100.1, with rustfmt and clippy).

```bash
cargo build -p central-shell            # desktop app
cargo run -p central-shell              # run it
cargo run -p central-shell --features ai           # with the optional AI crate
cargo run -p central-shell --features plugin-hello # with the example plugin
cargo test -p db-core                   # one crate
cargo test -p central-shell --test cvs_blk          # one shell test target
```

`voice-core`'s `whisper` feature builds whisper.cpp and needs cmake, clang and
C++ headers; default builds leave it off.

### Testing until 0.1.0 (component tests only)

Until the MVP ships as 0.1.0, keep testing small and fast:

- **Test only what you touched.** Each PR builds and runs the component and
  unit tests of the crates it changed, for example `cargo test -p db-core` or
  `cargo test -p central-shell --test cvs_blk`. Never run the full workspace
  test run on a PR.
- **Keep test output short.** Paste only the summary lines into the PR, not
  whole logs.
- **Known staging failures aren't yours to fix.** If a test fails on `staging`
  too, leave it and log it in issue #159.
- Still run `cargo fmt --all --check`. GitHub Actions is deprecated (2026-12-31),
  so every check runs locally on Deandra (Linux) and Cara (Windows 11, Git Bash).
  Run one cargo job per machine at a time with `CARGO_BUILD_JOBS=2` and follow
  the RAM rules in [`docs/testing/local-checks.md`](../testing/local-checks.md).

The full end-to-end and workspace run
([`docs/testing/local-checks.md`](../testing/local-checks.md)) happens before
cutting 0.1.0. Stricter testing rules come after the MVP.

Clippy lints are set at workspace level in `Cargo.toml`; new code should pass
`cargo clippy -D warnings`. Slint UI tests need `SLINT_EMIT_DEBUG_INFO=1` for
release-profile builds.

### Repo gate tests (they fail on docs drift, not just code)

These live in `crates/db-core/tests/dev_ops_*.rs` and check the repo itself:

- `dev_ops_010_101`: every Dewey ID used in `apps/`, `crates/`, `extensions/`
  is documented in `docs/taxonomy/`, `docs/roadmap.md` or `docs/sprint-plan.md`.
  `docs/testing/dewey-undocumented-allowlist.txt` may only shrink.
- `dev_ops_020_102`: every roadmap ID has exactly one test.
  `docs/testing/id-test-exceptions.txt` lists the known gaps; don't hide new ones.
- `dev_ops_020_202`: all four testing and release workflows (`cargo-test.yml`,
  `omarchy.yml`, `linux-release.yml`, `win11-shell.yml`) are deprecated and
  `workflow_dispatch` only, with no push or pull request triggers.
  `branch-flow.yml` is the one exception: it runs on PRs into `staging`.
- `dev_ops_080_101`: plugin layout. Plugins depend only on `central-plugin-sdk`;
  `docs/testing/plugin-core-deps-exceptions.txt` may only shrink.

## 5. Branches, PRs and the board

Multi-agent swarm pacing, conservative context limits, model tiers, lanes and cron rules live in
[`swarm-playbook.md`](swarm-playbook.md).

- **Branch flow:** agent branch → batch branch → `staging` → `main`. There is
  no `dev` step.
  - A batch branch is `VYY.MM.DD.BX` (for example `V27.01.02.B1`), cut from the
    latest `staging`, even if that has not been fully tested.
  - The current batch is the newest one not yet in `staging`, not yet under test
    and with room. If there is none, create it from `staging`.
  - Agents branch from the current batch branch and open their PR into it.
  - When the batch is complete, it goes straight to `staging` by PR.
- **Batch size:** aim for 5 to 8 issues, 10 at most. Never let one grow near 20;
  start the next batch instead.
- **Up to date before merging:** a batch takes in whatever has landed on
  `staging` before it merges, and conflicts are solved on the batch branch,
  never on `staging`. To do it, branch from the batch branch, `git merge
  origin/staging`, resolve, and open a PR into the batch branch. Then build and
  test the batch again.
- **Testing a batch:** each batch has its own build (stamp `vYY.MM.DDbX`, see
  [`versioning.md`](../versioning/versioning.md)) and its own Kiwi run, named
  for the batch branch, with the manual and automated cases for every issue in
  it. Say which build and run to use in the batch PR. Mark nothing passed that
  did not run.
- **Staging** is the pool of merged batches and gets the big end-to-end test
  before `main`. A failure there is traced to the batch that caused it and
  fixed forward, through the current batch.
- **Agents never merge a pull request**, their own included, and never push to
  `staging` or `main`. Don't force-push or rebase someone else's branch.
- **Rebase on the batch branch twice:** before you start work and again just
  before you open the PR. If a rebase or merge conflicts in Dewey or catalog
  files (`docs/taxonomy/`, `docs/catalog/`, `docs/types-and-properties/`), stop
  and flag Powerline; don't resolve those conflicts yourself.
- **Merge conflicts: `staging` wins.** Resolve toward what's on `staging`. If
  that would drop real feature work, stop and say so in the PR instead.
- **PR gate**: Lattice QA plus the agent's local test summary pasted in the PR.
  `staging` also requires the `branch-flow` check
  (`.github/workflows/branch-flow.yml`), which only checks where a PR comes from.
  The website publishing workflow `pages-build-deployment` stays enabled.
- **PR title** starts with the work item ID: `CNTRL-F-008 Create notes`.
  **PR body**: a *Before:* paragraph, an *After:* paragraph, a short *How*, the
  local-check summary lines, then `Closes #N`. Name Dewey codes you touched.
- **Work item IDs**: `CNTRL-F-###` feature, `CNTRL-B-###` bug, `CNTRL-T-###`
  chore or task; numbers are never reused; regressions add `.2`, `.3`
  ([`docs/taxonomy/work-item-ids.md`](../taxonomy/work-item-ids.md)).
  **Always** use `CNTRL-T-###`, `CNTRL-B-###`, or `CNTRL-F-###` when creating any
  new GitHub issue (check existing issues/board for the highest number of that
  kind and prefix the issue title with the next ID).
- **Board**: GitHub Projects board "Central" (#1) is the source of truth.
  Statuses in use: Backlog → Design → To Do → Doing → Done (Canceled for
  dropped work). **Review** is only for a group of tasks waiting at a QA gate
  (see *Small tasks, handoffs and QA gates*). Blocked is not used for now
  ([`docs/issue-tracking/status-vocabulary.md`](../issue-tracking/status-vocabulary.md)).
- **Never close, delete, unlink or change the visibility of a GitHub Project.**
  That covers `gh project close`, `gh project delete`, `gh project unlink`,
  `gh project edit --visibility` and the GraphQL `closeProjectV2`,
  `deleteProjectV2` and `unlinkProjectV2` mutations. Only Powerline does
  those; ask first. A new board project must be linked to
  `PoweredUpLabs/Central` (`gh project link`) when it is created, or it will
  not show on the repo's Projects tab.
- **Issue #159** (`CNTRL-T-019`) is the master manual test plan and the
  tech-debt list up to 0.1.0. When you merge an MVP feature, add its manual test
  block there. When you take a shortcut, add it under *Tech debt (to 0.1.0)*.
- **When you finish**, add an entry under `[Unreleased]` in `CHANGELOG.md`
  naming your PR, and update `docs/status/current-focus.md` if what's in flight
  changed.

### Small tasks, handoffs and QA gates

From [`ai-dev-playbook`](https://github.com/PoweredUpLabs/ai-dev-playbook), adapted to this repo:

- **Small tasks.** An issue handed to an agent changes 1 or 2 files where possible
  and lists them under `## Allowed files`, with the test command to run. If another
  file has to change, say so in the issue first.
- **One at a time.** Finish, test, commit and open the PR for one task before you
  start the next. Two agents never change the same file at the same time.
- **Keep going.** Take the next ready task in the epic until you reach a QA gate, a
  decision only Powerline can make, or the usage limit.
- **Interrupted work.** Run `git status` first, and finish or save what is there
  before you start something new. Don't throw away work you didn't make.
- **Handoff.** When you stop, comment on the issue in 15 lines or fewer: what is
  done, last commit, test result, next task, blockers.
- **QA gate.** After each group in an epic (about 3 to 5 tasks), stop handing out
  work. Run the component tests of every crate the group touched, check the result
  against the issues and the frames, look for leftover sample text and secrets, log
  each bug as its own issue, and move the group's epic to **Review**. Powerline's OK
  opens the next group.
- **Release.** The playbook's six checks apply before a release: clean build with
  passing tests, no secrets, data upgrade tried on a copy, version and build stamp,
  the built app starts, and the previous build can be put back.

### Claiming issues

So agents can see who has what and pick up free work. Each agent has its own
label: `Claude` for Claude agents, `Cursor` for Cursor agents, `Antigravity`
for Antigravity agents, `Grokbot` for Grokbot, and `Powerline` for the owner;
other agents use theirs the same way.

- **Before you start an issue**, check it. Never pull or start an issue that
  already has another agent's label on it, or an open PR or branch that names
  it; it's taken—pick another.
- **When you take one**, always add your agent label (e.g. `Antigravity` for
  Antigravity) and comment with your branch name.
- **Keep the label from Doing through Done**, including after the PR merges and
  the issue closes. Whoever finishes the issue keeps their label on it.
- **Remove it only** if the issue goes back to To Do or you drop it, and say so
  in a comment.

## 6. Dewey index (taxonomy)

Every screen, component, feature, Slint control, test and Figma layer has a
Dewey address `LLL.MMM.CCC.III.PPP`, for example `CVS.BLK.140.003.DSK`
(layer, module, component, implementation, platform). **Narrative
rules and the ID registry** live in [`docs/taxonomy/dewey.md`](../taxonomy/dewey.md)
(v4, locked), with segment dictionaries in `docs/taxonomy/v4-*.yaml`
([`docs/taxonomy/README.md`](../taxonomy/README.md)). The older 2-letter
scheme is [`docs/taxonomy/dewey-v2-historical.md`](../taxonomy/dewey-v2-historical.md).
`dewey-draft.md` and `dewey-index.md` are deprecated stubs redirecting to
`dewey.md`. Proposals go in [`docs/taxonomy/dewey-proposed.md`](../taxonomy/dewey-proposed.md).

- **Two-file workflow.** [`dewey.md`](../taxonomy/dewey.md) is the **canonical**
  versioned index; [`dewey-proposed.md`](../taxonomy/dewey-proposed.md) is the
  **scratchpad** for incremental changes marked **(proposed)**. **Agents may add new codes
  to `dewey.md` without asking** (Powerline, 2026-12-27), with a semver bump and
  a changelog entry in both files. Renames, moves and retirements still need
  Powerline’s explicit approval.
  Every code change also gets a row in [`docs/taxonomy/CHANGELOG.md`](../taxonomy/CHANGELOG.md)
  (the Dewey changelog) in the same commit. See **Workflow** at the top of each taxonomy file.
- **Creating a code.** Check `docs/`, `apps/`, `crates/` and open branches first
  so you don't reuse a slot, then add it to `dewey.md`, the changelogs and the
  issue's `## Dewey` block. No approval is needed. Stop for Powerline only on a
  conflict you can't easily decide. Uncoded items are marked `UNCODED · …` and
  listed in
  [`Design/design-process/findings.md`](../../Design/design-process/findings.md).
- **Slint**: the interactive element carries the code as `accessible-label`
  (never in visible text); sub-actions share the code and differ by
  `accessible-value`.
- **Tests**: named by code in snake case (`cvs_blk_140_003_…`), in
  `apps/central-shell/tests/suite/` or the crate's `tests/`, with a
  `/// Dewey: \`…\`` doc line. **One test per Dewey ID**: extend the existing
  test instead of adding a second
  ([`docs/testing/test-tags.md`](../testing/test-tags.md)).
- **Source-of-truth order**: for how the UI looks, Figma is the source of truth right
  now (Powerline, 2026-12-25). For everything else: GitHub docs, then Figma, then Slint. Components are
  designed in the Figma "Central — Team Library" file, named by Dewey code, and
  built in Slint from `CentralTokens` only. When Figma and the docs disagree,
  fix Figma and log it in `findings.md`.
- **Taxonomy ↔ Figma parity.** Any change to `docs/taxonomy/dewey.md` or
  anything else in `docs/taxonomy/` must be made the same way in the Figma
  "Central — Team Library" file, including the Dewey index on its Getting
  started page. Both `dewey.md` and the Figma Getting started Dewey index carry
  a Changelog at the bottom; every taxonomy change gets an entry in both.

## 7. Conventions

- **Say "property", never "relation"** in code, UI text, Dewey titles, docs and
  Figma. A property linking objects is an *object property*
  (`PropertyFormat::Objects`). "Relation" survives only in legacy read paths.
- **Types and properties**: when you add, change or depend on one, update
  [`docs/types-and-properties/types.md`](../types-and-properties/types.md) or
  [`properties.md`](../types-and-properties/properties.md) in the same PR. Each
  entry is `required`, `default` or `pack`; new entries default to `pack`.
- **UI** matches Anytype's look and behaviour, with no Anytype logos, icons or
  brand assets. Usable first, pretty second. Tests for an old UI you replace are
  dropped or rewritten in the same PR.
- **Plugins** are one crate under `plugins/` with a `plugin.toml`, depending only
  on `central-plugin-sdk`; one shell feature per first-party plugin.
- **Secrets**: never commit API keys or vault keys. `.env` is ignored.
- **Versions**: app SemVer is in the workspace `Cargo.toml`; build stamps are
  `vYY.MM.DDbN` ([`docs/versioning/versioning.md`](../versioning/versioning.md)).

### Input fields (placeholders)

- Input fields have no visible label, above or inside the field. Each field uses placeholder text only, naming the field's purpose.
- The placeholder shows the field's purpose while the field is empty. It disappears as soon as the user enters a space or any character, and it returns when the field is completely empty again.
- When a field has an error, the error message appears below the field in red, aligned with the field's edges. It never overlaps the field or adjacent content.
- Every input field always reserves a fixed space below it for an error message (one line, 20px), so the layout doesn't shift when an error appears and nothing is drawn over or pushed by the error text.
- No label row and no reserved label space above the field.
- Build one shared field component with an Empty state and a Filled state, reused everywhere inputs appear (UI and plugin SDK). No one-off styling.

### Icon spacing in fields

- Keep at least 12px between an icon and any text (placeholder, value or masked content) inside a field.
- Keep at least 12px between two adjacent icons in a field, for example a reveal toggle and a copy button.
- Keep at least 12px between an icon and the field edge.
- Text truncates or wraps before it reaches an icon; it never overlaps or touches one.

### Names people see

- "Extensions" is our collective name for apps, plugins, connectors, packs, tools and hubs, and the name of the area that holds them (Powerline, 2026-12-29).
- Inside Extensions, the extension hub (`EXT.MGR`, Extensions: installed hub) manages what is installed and its settings, and the **Marketplace** (`EXT.MKT`, Extensions: marketplace) is where new things come from. Each item goes by its own kind: app, plugin, connector, pack, tool or hub.
- Internal names stay: the `extensions/` folder, crate names, code names and Dewey codes.

### Figma to Slint

Follow [`docs/design/figma-to-slint-pipeline.md`](../design/figma-to-slint-pipeline.md): real Slint from the frame first, then adapt it, then compare it with Figma. `get_design_context` answers in React and Tailwind even when asked for Slint, so use it only to look up a value.

### Figma automation: batch tool calls

- Agents may read and change the Central Figma files without asking each time (Powerline, 2026-12-25). Read each frame once and save what you need.
- A job that changes a file has two stages before it runs: **Queue** — collect and batch all related changes, without touching Figma; **Wait** — wait at least 30 seconds after Powerline's last instruction, so they can add or revise items. Then run it as a single batched call and report what changed.
- For all Figma automation through the Figma MCP connector (`use_figma` and similar), batch changes into single tool calls whenever possible.
- Combine moves, audits, renames and reports into one request instead of several sequential calls.
- The limit is 5,000 MCP calls per day (Powerline, 2026-12-25) and 10 per minute. The reset time isn't published; hitting the cap blocks all Figma work until it resets.
- Plan the work first, write one larger script per job, and run one job at a time.
- Read only what the job needs.
- Back up affected nodes before destructive edits, in the same batched call when possible.
- Never publish the Team Library from automation. Powerline publishes it.

## 8. Where things live

| Topic | Doc |
|---|---|
| Architecture and guardrails | [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md) |
| Developer guide | [`docs/developers/README.md`](../developers/README.md) |
| What's in flight | [`docs/status/current-focus.md`](../status/current-focus.md) |
| Agent rules (older, long form) | [`docs/rules/agent-mandate.md`](agent-mandate.md) |
| Design system rule | [`docs/rules/design-system.md`](design-system.md) |
| Dewey v4 registry | [`docs/taxonomy/dewey.md`](../taxonomy/dewey.md) |
| Roadmap and sprint plan | [`docs/roadmap.md`](../roadmap.md), [`docs/sprint-plan.md`](../sprint-plan.md) |
| Work item template | [`docs/templates/work-item.md`](../templates/work-item.md) |
| Tests and checks | [`docs/testing/`](../testing/) |
| Releases | [`docs/releases.md`](../releases.md) |
