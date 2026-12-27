# Taxonomy (Dewey addressing)

Product features, UI surfaces, tests, and Figma library rows are addressed with **Dewey v4** grammar `LLL.MMM.CCC.III.PPP[-NNN]`. This folder is the **source of truth** for how those addresses are defined and registered.

**Two files:** [`dewey.md`](dewey.md) is the index. [`dewey-proposed.md`](dewey-proposed.md) is the inbox for changes that need a decision, and is empty right after a version closes. Current version: **5.0.0** for both.

## Dewey documents

| File | Role |
| --- | --- |
| [`dewey.md`](dewey.md) | **Canonical SoT** — locked grammar (§3), full ID registry (§4), Figma mirror spec (§8), decisions log. Human-readable taxonomy narrative. |
| [`CHANGELOG.md`](CHANGELOG.md) | **Dewey changelog** — every code added, renamed, moved, retired or dropped, by date. Updated with every Dewey change. |
| [`dewey-proposed.md`](dewey-proposed.md) | **Inbox** for renames, moves, retirements and clashes that need Powerline, plus the record of older decisions. |
| [`dewey-draft.md`](dewey-draft.md) | **Deprecated** redirect stub (former draft filename). |
| [`dewey-index.md`](dewey-index.md) | **Deprecated** redirect stub (former index filename; removable after #308). |
| [`dewey-v2-historical.md`](dewey-v2-historical.md) | Superseded **v2** two-letter scheme (`APP.PP.AA.SSS.FFF`) for history only. |

### Proposal inbox policy

1. **New codes need no approval** (Powerline, 2026-12-27). Check for a clash, then add the code to `dewey.md` and to `CHANGELOG.md` in the same commit. Stop for Powerline only on a clash you can't easily decide.
2. **Renaming, moving or retiring a code** still needs Powerline. Add a row to the inbox in `dewey-proposed.md`, and move it to `dewey.md` after the yes. Update `v4-*.yaml` when a layer or module changes.
3. Promote to **Features / Roadmap** only on **passing Rust test + review** (see `dewey.md` promotion rule).

Prefix **legend segment names:** **layer (LLL)**, **module (MMM)**, **component (CCC)**, **implementation (III)**, **platform (PPP)** — see `dewey.md` §8.1. System layers include **`APP`** (applications on the dock; CNTRL-T-041, #370) alongside `SHL`, `CVS`, `AGT`, `MKT`, `TOL`, `PCK`, `PLG`, `HUB`, `ENG` and `DEV` (developer tools, not shipped).

**Taxonomy ↔ Figma parity** is **active** per [`AGENTS.md`](../../AGENTS.md) §6: repo `dewey.md` and the Figma Team Library Dewey index stay aligned when codes change; the PREFIX LEGEND mirrors segment names as of **2026-12-12** ([#360](https://github.com/PoweredUpLabs/Central/issues/360)). [#306](https://github.com/PoweredUpLabs/Central/issues/306) is closed.

## Machine registries (`v4-*.yaml`)

YAML files hold segment dictionaries and remap tables. **`segment:` keys** (`LLL`, `MMM`, `SSS`, `FFF`, `PPP`) are **locked** with the grammar — do not rename without an explicit owner flag. Narrative labels **CCC** and **III** correspond to the locked keys **`SSS`** (component) and **`FFF`** (implementation). Header comments cite **`dewey.md`** as narrative SoT.

| File | Contents |
| --- | --- |
| [`v4-layers.yaml`](v4-layers.yaml) | System layers (`segment: LLL`) |
| [`v4-modules.yaml`](v4-modules.yaml) | Modules per layer (`segment: MMM`) |
| [`v4-sss-core.yaml`](v4-sss-core.yaml) | Core UI component hundreds — **CCC** (`segment: SSS`) |
| [`v4-sss-mount.yaml`](v4-sss-mount.yaml) | Installed-module mount hundreds — **CCC** (`segment: SSS`) |
| [`v4-fff.yaml`](v4-fff.yaml) | Implementation matrix — **III** (`segment: FFF`) |
| [`v4-platforms.yaml`](v4-platforms.yaml) | Trailing platforms (`segment: PPP`) |
| [`v4-remap-from-v2.yaml`](v4-remap-from-v2.yaml) | v2 and prior v4 → current grammar |

## Work items and legacy catalogs

| File | Role |
| --- | --- |
| [`work-item-ids.md`](work-item-ids.md) | Board IDs (`CNTRL-F/B/T`) vs Dewey product addresses |
| [`catalog.manifest.yaml`](catalog.manifest.yaml) | Pack catalog manifest (legacy APP scheme noted in header) |
| [`app-registry.yaml`](app-registry.yaml) | Superseded APP registry |
| [`area-codes.yaml`](area-codes.yaml) / [`platform-codes.yaml`](platform-codes.yaml) | v2 segment seeds |

## Related docs (outside this folder)

- [`../roadmap.md`](../roadmap.md), [`../features.md`](../features.md), [`../sprint-plan.md`](../sprint-plan.md) — generated / living lists keyed by Dewey IDs in `dewey.md`
- [`../../AGENTS.md`](../../AGENTS.md) §6 — agent rules for proposing and using codes
- Store working canvas (when used): `docs/dewey-codes-draft.md` in the Project store mirrors repo `dewey.md`