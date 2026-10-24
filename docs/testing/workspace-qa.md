# Workspace QA ownership (Central-adapted)

> Adapted from `SubTerraCo/grounded-rules` `tests/README.md` and constitution §12.
> Primary verification in Central is **`cargo test`**, not Playwright/Node.

## Scope split

| Layer | Owner | Covers |
|-------|-------|--------|
| Crate / app unit & integration tests | Owning crate or `apps/*` | One package’s contracts (`db-core`, `ui-bridge`, `central-shell`, …) |
| **Workspace contracts** | Repo-level docs + CI | Cross-crate invariants (vault bootstrap, UCAN redaction, pack manifest shape, Dewey catalog parity) |
| Optional UI smoke | Future harness | Slint / Win11 shell smoke — **not** required to import GR’s Playwright kit |

## What we keep from Grounded Rules

- Product-local e2e must not be the only place that checks **catalog / pack / SDK-like surface parity**.
- Marketplace / Extension Library journeys assert install against an **empty vault** where practical.
- Shared Spaces must not read Private vault facts unless a **ShareGrant / UCAN** path is explicit.

## What we do not port

- `pnpm test:workspace` / Playwright projects as the Grounded Rules primary gate.
- Twin-SDK API identity tests for `@subterra/app-sdk` / `@subterra/integration-sdk`.
- Node reusable workflow `ci-node.yml` as Central’s build gate (Central already has Cargo + optional Win11 shell workflow).

Tag-contract ideas from `playwright-kit/TAG_CONTRACT.md` (`@N-####`, ROADMAP-driven grep)
may be reused later for a Slint or CDP harness; they are **not** checked in as Node tooling.
