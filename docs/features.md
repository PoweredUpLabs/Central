# Central features (implemented)

> **Source of finished work.** A Dewey v4 ID appears here only after a **passing Rust test + review**.
> Codes: [`docs/taxonomy/dewey-draft.md`](taxonomy/dewey-draft.md) (LOCKED).
> Unfinished work: [`docs/roadmap.md`](roadmap.md).
> Tags: [`docs/testing/test-tags.md`](testing/test-tags.md).

## Promotion rule

Move an ID from `docs/roadmap.md` → this file when:

1. A dedicated **Rust** test for that Dewey ID **passes** in CI (`cargo test` — Slint `ElementHandle` and/or crate unit/integration), and
2. The implementing PR has been **reviewed**.

On promotion: check off / remove the roadmap row, add the ID here under its layer/module with ✅ and a link to the test (path or CI job).

Optional: list `kit_components` (UI kit slugs) the feature uses — see [`versioning/versioning.md`](versioning/versioning.md). Do not invent a version on the Dewey ID.

Do **not** list scaffolds, manual-only checks, Playwright-only checks, or prior unaudited greps as features.

## Implemented

_None yet — statuses were reset. Sprint plan drives the first promotions._

### SHL — Shell Frame

_(empty)_

### CVS — Core Canvas

_(empty)_

### AGT — Agents

_(empty)_

### MKT — Marketplace

_(empty)_

### TOL / PCK / PLG / HUB — Extensions

_(empty)_

### ENG — Engines & Ops

_(empty)_
