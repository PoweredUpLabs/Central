# Central sprint plan (Dewey v4)

> **Promotion rule:** Roadmap → Features only after a **passing Rust test + review**.
> Codes: [`docs/taxonomy/dewey-draft.md`](taxonomy/dewey-draft.md) (LOCKED).
> Testing: [`docs/testing/workspace-qa.md`](testing/workspace-qa.md) · [`docs/testing/test-tags.md`](testing/test-tags.md).
> Store canvas: `/cursor/stores/bc-bc8f80a3-a1e8-4eab-8054-75e72e55ceef/docs/sprint-plan.md`.

Each sprint: write the Rust test(s) for the listed Dewey IDs → verify or build the code → promote on green CI + PR review.  
Figma (parallel): **one page per module** (`LLL.MMM` / feature IDs end in `.PPP`), **one frame per feature ID**.  
Do **not** add `@dewey` source annotations until the sprint that introduces them (after harness conventions land).

**Harness decision (Joshua):** Rust-native — Slint `i-slint-backend-testing` (`ElementHandle` by `accessible-label`) for UI, plus `cargo test` unit/integration for engines. **Playwright is deferred** to a later Wasm-only sprint.

---

## Sprint 0 — Rust test harness & CI gate

| | |
|---|---|
| **Goal** | Make every later sprint testable in CI without a display |
| **Scope** | `central-shell` lib export, Slint testing backend, one example shell UI test, test-tag ↔ v4 ID convention, workspace `cargo test` CI workflow |
| **IDs** | Harness only (no promotions). Example tags `SHL.SET.220.101.DSK` for the smoke control |
| **Figma** | n/a (infra) |
| **Exit** | `cargo test` green in CI; example `ElementHandle` test finds shell control by Dewey `accessible-label`; docs describe tag convention |

## Sprint 1 — ENG engines (typed object DB first, then other engines)

| | |
|---|---|
| **Goal** | Prove the typed object database in `db-core` as the single query surface, then remaining ENG crates |
| **Scope** | **First:** vault typed-object contracts (ObjectType / object / property / query + UCAN `QueryCapability`). **Then:** bootstrap VLT + CAS, SYN, VEC, XRT, SRV, QAH, OPS — **cargo unit/integration only**. UI / HTTP / MCP must call `VaultManager::query_objects` with a capability (not SQLite/Automerge/SQL directly). |
| **IDs (order)** | 1. `ENG.VLT.220.201.COR` Create/update ObjectType · 2. `ENG.VLT.220.202.COR` Create object · 3. `ENG.VLT.220.203.COR` Set/change typed property · 4. `ENG.VLT.220.101.COR` Query by Space/type/property filter · then `ENG.VLT.210.201.COR` bootstrap and remaining `*.ENG.*` |
| **Figma** | Engine modules as contract diagrams only if needed |
| **Exit** | Four typed-DB contracts have passing Rust tests (Joshua reviews before Features promotion); then other ENG IDs |

## Sprint 2 — SHL host & settings

| | |
|---|---|
| **Goal** | Window host, tokens, adaptive chrome, settings surfaces |
| **Scope** | `SHL.HST`, `SHL.SET` + `accessible-label` on each tested control |
| **IDs** | `SHL.HST.*`, `SHL.SET.*` |
| **Figma** | Pages `SHL.HST`, `SHL.SET` |
| **Exit** | Passing Slint/`cargo` tests + review for each ID |

## Sprint 3 — SHL channels rail

| | |
|---|---|
| **Goal** | Zone 1 channels, pins, spaces list, new space |
| **Scope** | `SHL.CHN` |
| **IDs** | `SHL.CHN.*` |
| **Figma** | Page `SHL.CHN` |
| **Exit** | Passing tests + review for each ID |

## Sprint 4 — SHL space sidebar

| | |
|---|---|
| **Goal** | Zone 2 space rail: agents, types, favorites, bin |
| **Scope** | `SHL.SPC` |
| **IDs** | `SHL.SPC.*` |
| **Figma** | Page `SHL.SPC` |
| **Exit** | Passing tests + review for each ID |

## Sprint 5 — SHL topbar

| | |
|---|---|
| **Goal** | Zone 3 topbar: breadcrumbs, search, +New, sync, share, Co-Pilot toggle |
| **Scope** | `SHL.TOP` |
| **IDs** | `SHL.TOP.*` |
| **Figma** | Page `SHL.TOP` |
| **Exit** | Passing tests + review for each ID |

## Sprint 6 — CVS dashboards

| | |
|---|---|
| **Goal** | Global Command Center + Space Overview bento |
| **Scope** | `CVS.DSH` |
| **IDs** | `CVS.DSH.*` |
| **Figma** | Page `CVS.DSH` |
| **Exit** | Passing tests + review for each ID |

## Sprint 7 — CVS schema & sharing

| | |
|---|---|
| **Goal** | Type/schema editing + ShareGrant / UCAN share UI |
| **Scope** | `CVS.SCM`, `CVS.SHR` |
| **IDs** | `CVS.SCM.*`, `CVS.SHR.*` |
| **Figma** | Pages `CVS.SCM`, `CVS.SHR` |
| **Exit** | Passing tests + review for each ID |

## Sprint 8 — CVS block editor

| | |
|---|---|
| **Goal** | Object page / block tree editor |
| **Scope** | `CVS.BLK` (+ `editor-block` crate tests) |
| **IDs** | `CVS.BLK.*` |
| **Figma** | Page `CVS.BLK` |
| **Exit** | Passing tests + review for each ID |

## Sprint 9 — CVS query views

| | |
|---|---|
| **Goal** | Table, Kanban, Timeline, Gallery, filters |
| **Scope** | `CVS.QRY` |
| **IDs** | `CVS.QRY.*` |
| **Figma** | Page `CVS.QRY` |
| **Exit** | Passing tests + review for each ID |

## Sprint 10 — AGT agents

| | |
|---|---|
| **Goal** | Pepper HQ, space agents, Co-Pilot drawer, routing |
| **Scope** | `AGT.*` (+ `agent-pepper` crate tests) |
| **IDs** | `AGT.CMD.*`, `AGT.OBJ.*`, `AGT.DRW.*`, `AGT.RTR.*`, `AGT.ARB.*` |
| **Figma** | Pages per `DSK.AGT.*` module |
| **Exit** | Passing tests + review for each ID |

## Sprint 11 — MKT marketplace shell

| | |
|---|---|
| **Goal** | Extension library / store chrome and marketplace tabs |
| **Scope** | `MKT.*` |
| **IDs** | `MKT.STR.*`, `MKT.THB.*`, `MKT.TPK.*`, `MKT.TTL.*`, `MKT.TPL.*` |
| **Figma** | Pages per `DSK.MKT.*` module |
| **Exit** | Passing tests + review for each ID |

## Sprint 12 — TOL ledger & billbot

| | |
|---|---|
| **Goal** | Finance tools |
| **Scope** | `TOL.LDG`, `TOL.BIL` |
| **IDs** | `TOL.LDG.*`, `TOL.BIL.*` |
| **Figma** | Pages `*.TOL.LDG`, `*.TOL.BIL` |
| **Exit** | Passing tests + review for each ID |

## Sprint 13 — TOL time, voting, calendar

| | |
|---|---|
| **Goal** | Remaining first-party tools |
| **Scope** | `TOL.TIM`, `TOL.VOT`, `TOL.CAL` |
| **IDs** | `TOL.TIM.*`, `TOL.VOT.*`, `TOL.CAL.*` |
| **Figma** | Pages per module |
| **Exit** | Passing tests + review for each ID |

## Sprint 14 — Packs, plugins, hubs

| | |
|---|---|
| **Goal** | Pack install surfaces, connector plugins, custom hubs |
| **Scope** | `PCK.*`, `PLG.*`, `HUB.*` |
| **IDs** | All remaining pack/plugin/hub IDs |
| **Figma** | Pages per module |
| **Exit** | Passing tests + review for each ID; roadmap empty of unfinished PCK/PLG/HUB work |

## Later — Wasm Playwright smoke (deferred)

| | |
|---|---|
| **Goal** | Browser smoke for the **WebAssembly** shell build only |
| **Scope** | Playwright (or equivalent) against Wasm artifact — **not** a gate for native Slint/desktop |
| **IDs** | Cross-cutting Wasm packaging IDs as they appear; does not replace Rust UI tests |
| **Exit** | Optional Wasm CI job; native promotion rule remains **passing Rust test + review** |

---

## Sprint checklist (every feature sprint)

1. Add/confirm `accessible-label` = full Dewey v4 ID on the Slint control (UI) **or** a `#[test]` named/linked to the ID (engines).
2. Write the failing/characterizing Rust test.
3. Implement or fix until green.
4. PR review → move ID from [`docs/roadmap.md`](roadmap.md) to [`docs/features.md`](features.md) with ✅ + test path.
