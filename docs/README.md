# Central documentation (adapted from Grounded Rules)

This tree ingests governance patterns from
[`SubTerraCo/grounded-rules`](https://github.com/SubTerraCo/grounded-rules)
(read-only clone tip `66c5081`, 2026-10-01) and adapts them for
**Central** — the pure-Rust local-first monorepo at
[`PoweredUpLabs/Central`](https://github.com/PoweredUpLabs/Central)
(forge path; product name is Central only).

> **Agents and new contributors: start with [`status/current-focus.md`](status/current-focus.md)**
> (what's in flight and what not to overwrite) and the root [`CHANGELOG.md`](../CHANGELOG.md).

| Folder / file | Purpose |
|---------------|---------|
| [`status/current-focus.md`](status/current-focus.md) | **Handoff:** current goal, open PRs, Figma files and decisions to build on |
| [`roadmap.md`](roadmap.md) | **Living product roadmap** (all Dewey v4 IDs start 📋) |
| [`types-and-properties/`](types-and-properties/) | **Types & Properties** catalog (paths unchanged): [`types.md`](types-and-properties/types.md) and [`properties.md`](types-and-properties/properties.md), each entry classed required, default or pack, with its Dewey code and target release |
| [`getting-started.md`](getting-started.md) | **User-facing guide** for people using Central (types vs properties rule of thumb; more sections to come, #226) |
| [`features.md`](features.md) | Implemented inventory (empty until **passing Rust test + review**) |
| [`sprint-plan.md`](sprint-plan.md) | Sprint 0 harness → feature sprints by dependency |
| [`rules/`](rules/) | Agent mandate and design-language notes for this repo |
| [`rules/swarm-playbook.md`](rules/swarm-playbook.md) | Multi-agent swarm pacing, model tiers, lanes and conservative context (from ai-dev-playbook) |
| [`design/figma-to-slint-pipeline.md`](design/figma-to-slint-pipeline.md) | **Figma → Slint three-stage pipeline** for coding agents (MCP is not Slint source) |
| [`taxonomy/`](taxonomy/) | **Dewey taxonomy SoT** — index narrative, `v4-*.yaml` registries, work-item ID rules |
| [`taxonomy/README.md`](taxonomy/README.md) | Taxonomy folder map (Dewey index vs YAML vs legacy) |
| [`taxonomy/dewey.md`](taxonomy/dewey.md) | **Dewey index** — LOCKED v4 grammar + ID registry (statuses 📋 until tested) |
| [`taxonomy/work-item-ids.md`](taxonomy/work-item-ids.md) | Board IDs for work items (`CNTRL-F` / `CNTRL-B` / `CNTRL-T`), Dewey field, regression suffix |
| [`issue-tracking/cntrl-prefix-and-board.md`](issue-tracking/cntrl-prefix-and-board.md) | GitHub `CNTRL-` rename script, Projects v2 board, `gh` auth (`project` scope), `CT-` tracker keys |
| [`taxonomy/v4-*.yaml`](taxonomy/) | **v4** machine registries (platforms, layers, modules, CCC/III matrices via `v4-sss-*` / `v4-fff`, remap) |
| [`versioning/`](versioning/) | Batch stamps + UI kit semver (Dewey IDs stay unversioned) |
| [`releases.md`](releases.md) | Where builds live (GitHub Releases) and how to cut, install and test one |
| [`templates/`](templates/) | Feature registry, incidents, roadmap *template*, `/NF` skill stub |
| [`testing/`](testing/) | Rust-native QA, Slint tags, workspace vs crate ownership |
| [`../Design/design-process/`](../Design/design-process/) | Round 1 / Round 2 design gates |
| [`source/`](source/) | Attribution and ingest provenance |

**Product architecture** lives at [`docs/ARCHITECTURE.md`](ARCHITECTURE.md).
**Product roadmap** for planned UI/surfaces: [`roadmap.md`](roadmap.md)
(`docs/templates/roadmap.md` is only a release-batch template, not the product list).
Do not treat this `docs/` tree as a second architecture source of truth.

**Agent Store specs** (Figma contracts, Anytype UI notes, Gemini MCP diagnostics)
live under the Project Agent Store, not in this repo. Cross-link only when useful;
do not duplicate the store here.

Ingest conflict / skip / needs-decision list (Project Agent Store, not in git):

`/cursor/stores/bc-bc8f80a3-a1e8-4eab-8054-75e72e55ceef/docs/grounded-rules-ingest-report.md`
