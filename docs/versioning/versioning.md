# Versioning (date + batch)

> Adapted from `SubTerraCo/grounded-rules` `CI_OPS_CONSTITUTION.md` §4.
> Format is shared; each repo stamps independently.

## Stamp format

| Layer | Format | Example |
|-------|--------|---------|
| Release | `vYY.MM.DD` | `v26.10.24` |
| Batch | `vYY.MM.DDbX` | `v26.10.24b1` |
| Cargo / crate display (optional) | `YY.M.D-bX` | `26.10.24-b1` |

Rules:

- New calendar day → batch resets to `b1`.
- One `/NF` · `/NB` · `/RD` implementation session → one batch.
- Do not rebuild the same `vYY.MM.DDbX` without an explicit force override.

## Branches (Central)

| Branch | Role |
|--------|------|
| `cursor/*` (or date stamp branches) | Active feature / batch work |
| `cursor/central-dev-cloud` | Current continuing-dev branch |
| `main` | Production default for `PoweredUpLabs/Central` |

### Needs decision

Grounded Rules locks **`master`** as the production branch for every SubTerraCo
repo. Central’s GitHub default is **`main`**. This doc documents the **current
Central fact** (`main`) and does **not** silently rename the default branch.
See the ingest report.

## Fleet dashboard

Grounded Rules aggregates sibling checkouts into `Docs/VERSIONS.md` via
`pnpm versions:fleet`. That Node tool is **not** ported here. When a Central
fleet view is needed, prefer a small Rust or `gh`/`git` script later — do not
add pnpm to this monorepo for that alone.
