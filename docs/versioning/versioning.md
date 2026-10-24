# Versioning (date + batch)

> Adapted from upstream grounded-rules versioning constitution.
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
| `main` | Production default for Central (forge: `PoweredUpLabs/Central`) |

### Locked (C3)

Default branch is **`main`**. Upstream grounded-rules historically used `master`;
that lock is **not** applied here.

## Fleet dashboard (N2 = B)

Upstream Grounded Rules used Node (`pnpm versions:fleet`) for a sibling-repo
version dump. That tool is **not** ported here.

**Locked:** later, add a small **Rust or shell** script that prints crate /
pack / extension versions into [`fleet.md`](fleet.md) (create the file when the
script lands). No Node / pnpm. The script is **not** implemented yet — this
section is the placeholder until then.
