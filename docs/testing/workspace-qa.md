# Workspace QA ownership (Central)

> Primary verification is **Rust-native**: `cargo test` for engines and
> Slint `i-slint-backend-testing` (`ElementHandle` by `accessible-label`) for UI.
> Promotion rule: **passing Rust test + review** → move ID from roadmap to Features.
> Tag convention: [`test-tags.md`](test-tags.md). Sprint order: [`../sprint-plan.md`](../sprint-plan.md).

## Staging promotion (local-first)

Agent branches merge into a **batch branch** cut from `staging`. The batch gets its own build and its own Kiwi run (manual and automated cases), takes in the latest `staging`, and goes straight to **`staging`** by PR. `staging` gets the end-to-end test before `main`. No direct pushes. Details: [`../rules/agent-guide.md`](../rules/agent-guide.md) §5.

**Build branch naming:** use that day’s app batch stamp from [`../versioning/versioning.md`](../versioning/versioning.md): **`VYY.MM.DD.BX`** (uppercase `V` and `B`), e.g. `V26.12.08.B1`. Same calendar day, increment `B` for another build branch.

**Local verify before `staging`:** `cargo fmt` / `cargo clippy` on touched crates, scoped or full `cargo test` as appropriate, then release build for affected apps (see [`.github/workflows/cargo-test.yml`](../../.github/workflows/cargo-test.yml) for Slint native deps). Do not wait on GitHub Actions as a gate.

Manual review checklists: [`manual-review-seven-tasks.md`](manual-review-seven-tasks.md). Branch hygiene: [`branch-cleanup-plan.md`](branch-cleanup-plan.md).

## Scope split

| Layer | Owner | Covers |
|-------|-------|--------|
| Crate unit & integration tests | Owning crate under `crates/*`, `apps/*`, `extensions/*` | Engine/contracts (`db-core`, `ui-bridge`, …) |
| Slint UI tests | `apps/central-shell` (`tests/`, lib exports) | Shell controls via `accessible-label` = Dewey v4 ID |
| **Workspace contracts** | Repo docs + local checks | Cross-crate invariants; Dewey catalog parity |
| Wasm browser smoke | **Deferred** later sprint | Playwright (or equivalent) against Wasm build only |

## Harness (Sprint 0)

- Dev-dep: `i-slint-backend-testing = "=1.18.1"` (must match workspace Slint).
- Init: `init_no_event_loop()` for unit-style UI tests; `init_integration_test_with_system_time()` when an event loop is required (one such init per integration-test process).
- Example: `apps/central-shell/tests/shell_ui_smoke.rs` opens settings via `CentralShell::open-settings`. Sprint 2 host/settings IDs are tagged in `apps/central-shell/tests/shl_ent_*.rs` and `shl_set_*.rs`.
- Vault reads: `VaultManager::query_objects(..., capability)` (`ENG.VLT.220.101.COR`) — shell uses owner; HTTP/MCP pass verified UCAN → `QueryCapability::Ucan`; `None` returns empty. No caller SQL.
- Local checks: [`local-checks.md`](local-checks.md).

## What we keep from Grounded Rules

- Product-local e2e must not be the only place that checks **catalog / pack / SDK-like surface parity**.
- Marketplace journeys assert install against an **empty vault** where practical.
- Shared Spaces must not read Private vault facts unless a **ShareGrant / UCAN** path is explicit.
- **Sharing (N4 = A):** no fixed pack/Type allowlist — ShareGrant + property visibility only.

## What we do not port (now)

- Playwright / Node as the primary native or desktop gate.
- `pnpm test:workspace` Grounded Rules projects.
- Twin-SDK API identity tests from the upstream Node SDK era.
- Node reusable workflow `ci-node.yml` as Central’s build gate.
- Tauri desktop release pipeline (N6 = A) — Central ships native Slint (`central-shell`).

## Accessible labels still needed

Most shell controls are not yet tagged. Feature sprints add `accessible-label` (Dewey ID) on each control under test. Until tagged, UI IDs stay 📋 on the roadmap.
