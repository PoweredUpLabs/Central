# Workspace QA ownership (Central-adapted)

> Adapted from upstream grounded-rules workspace QA notes.
> Primary verification in Central is **`cargo test`**, not Playwright/Node.

## Scope split

| Layer | Owner | Covers |
|-------|-------|--------|
| Crate / app unit & integration tests | Owning crate or `apps/*` | One package’s contracts (`db-core`, `ui-bridge`, `central-shell`, …) |
| **Workspace contracts** | Repo-level docs + CI | Cross-crate invariants (vault bootstrap, UCAN redaction, pack manifest shape, Dewey catalog parity) |
| Optional UI smoke | Future harness | Slint / CDP smoke with `@N-####` (or equivalent) tags (N3 = B) — **not** Playwright/Node |

## What we keep from Grounded Rules

- Product-local e2e must not be the only place that checks **catalog / pack / SDK-like surface parity**.
- Marketplace / Extension Library journeys assert install against an **empty vault** where practical.
- Shared Spaces must not read Private vault facts unless a **ShareGrant / UCAN** path is explicit.
- **Sharing (N4 = A):** no fixed pack/Type allowlist for cross-space or public share — ShareGrant + property visibility only.

## What we do not port

- `pnpm test:workspace` / Playwright projects as the Grounded Rules primary gate.
- Twin-SDK API identity tests from the upstream Node SDK era.
- Node reusable workflow `ci-node.yml` as Central’s build gate (Central already has Cargo + optional Win11 shell workflow).
- Tauri desktop release pipeline (N6 = A) — Central ships Slint (`central-shell` / Win11 gnu exe).

**N3 = B:** Put `@N-####` (or equivalent) UI feature tags on the living roadmap and wire a future Slint/CDP harness to grep them. See [`docs/roadmap.md`](../roadmap.md) §7. Do not check in Playwright/Node tooling for this.
