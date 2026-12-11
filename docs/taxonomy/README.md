# Taxonomy (Dewey addressing)

Product features, UI surfaces, tests, and Figma library rows are addressed with **Dewey v4** grammar `LLL.MMM.SSS.FFF.PPP[-III]`. This folder is the **source of truth** for how those addresses are defined and registered.

## Dewey index (narrative SoT)

| File | Role |
| --- | --- |
| [`dewey-index.md`](dewey-index.md) | **Canonical Dewey index** — locked grammar (§3), full ID registry (§4), Figma mirror spec (§8), decisions log. Human-readable taxonomy narrative. |
| [`dewey-draft.md`](dewey-draft.md) | **Redirect stub** — former filename; use `dewey-index.md`. |
| [`dewey-proposed.md`](dewey-proposed.md) | Proposed codes awaiting owner approval before promotion into the index. |
| [`dewey.md`](dewey.md) | Superseded **v2** two-letter scheme (history only). |

Prefix **legend mnemonics** in the repo (target, t350u/t351u): **layer (L)**, **module (M)**, **component (CCC)**, **implementation (III)**, **platform (P)** — see `dewey-index.md` §8.1. Figma PREFIX LEGEND sync is **on hold** until Joshua unblocks ([#306](https://github.com/PoweredUpLabs/Central/issues/306)); on-file legend still uses LLL/MMM/SSS/FFF/PPP labels.

## Machine registries (`v4-*.yaml`)

YAML files hold segment dictionaries and remap tables. **`segment:` keys** (`LLL`, `MMM`, `SSS`, `FFF`, `PPP`) are **locked** with the grammar — do not rename without an explicit owner flag.

| File | Contents |
| --- | --- |
| [`v4-layers.yaml`](v4-layers.yaml) | System layers (`segment: LLL`) |
| [`v4-modules.yaml`](v4-modules.yaml) | Modules per layer (`segment: MMM`) |
| [`v4-sss-core.yaml`](v4-sss-core.yaml) | Core UI component hundreds (`segment: SSS`) |
| [`v4-sss-mount.yaml`](v4-sss-mount.yaml) | Installed-module mount hundreds (`segment: SSS`) |
| [`v4-fff.yaml`](v4-fff.yaml) | Implementation matrix (`segment: FFF`) |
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

- [`../roadmap.md`](../roadmap.md), [`../features.md`](../features.md), [`../sprint-plan.md`](../sprint-plan.md) — generated / living lists keyed by Dewey IDs in the index
- [`../../AGENTS.md`](../../AGENTS.md) §6 — agent rules for proposing and using codes
- Store working canvas (when used): `docs/dewey-codes-draft.md` in the Project store mirrors repo `dewey-index.md`