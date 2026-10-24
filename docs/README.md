# Central documentation (adapted from Grounded Rules)

This tree ingests governance patterns from
[`SubTerraCo/grounded-rules`](https://github.com/SubTerraCo/grounded-rules)
(read-only clone tip `66c5081`, 2026-10-01) and adapts them for
**Central** — the pure-Rust local-first monorepo at
[`PoweredUpLabs/Central`](https://github.com/PoweredUpLabs/Central)
(forge path; product name is Central only).

| Folder / file | Purpose |
|---------------|---------|
| [`roadmap.md`](roadmap.md) | **Living product roadmap** (Shell, sidebars, editor, extensions) |
| [`rules/`](rules/) | Agent mandate and design-language notes for this repo |
| [`taxonomy/`](taxonomy/) | Dewey address scheme, APP / platform / area codes, pack catalog |
| [`taxonomy/dewey-draft.md`](taxonomy/dewey-draft.md) | **DRAFT v4** Dewey 3-letter system (not law yet) |
| [`taxonomy/v4-*.yaml`](taxonomy/) | **DRAFT v4** machine registries (platforms, layers, modules, SSS, FFF, remap) |
| [`versioning/`](versioning/) | Date + batch release stamps |
| [`templates/`](templates/) | Feature registry, incidents, roadmap *template*, `/NF` skill stub |
| [`testing/`](testing/) | Workspace vs crate-local test ownership |
| [`design-process/`](design-process/) | Round 1 / Round 2 design gates |
| [`source/`](source/) | Attribution and ingest provenance |

**Product architecture** remains at the repo root: [`ARCHITECTURE.md`](../ARCHITECTURE.md).
**Product roadmap** for planned UI/surfaces: [`roadmap.md`](roadmap.md)
(`docs/templates/roadmap.md` is only a release-batch template, not the product list).
Do not treat this `docs/` tree as a second architecture source of truth.

**Agent Store specs** (Figma contracts, Anytype UI notes, Gemini MCP diagnostics)
live under the Project Agent Store, not in this repo. Cross-link only when useful;
do not duplicate the store here.

Ingest conflict / skip / needs-decision list (Project Agent Store, not in git):

`/cursor/stores/bc-bc8f80a3-a1e8-4eab-8054-75e72e55ceef/docs/grounded-rules-ingest-report.md`
